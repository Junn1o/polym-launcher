use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sqlx::SqlitePool;
use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::db;
use crate::error::{ApiError, ApiResult};
use crate::secrets::Redacted;

pub const VERIFY_CONCURRENCY: usize = 4;
pub const PERMIT_WAIT: Duration = Duration::from_secs(10);
pub const KEY_BYTES: usize = 32;
pub const KEY_LEN: usize = 43;

fn argon2() -> Argon2<'static> {
    // Research R6: argon2id, m=19 MiB, t=2, p=1.
    let params = Params::new(19 * 1024, 2, 1, None).expect("valid argon2 params");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
}

fn hash_blocking(key: &str) -> Result<String, argon2::password_hash::Error> {
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|_| argon2::password_hash::Error::Crypto)?;
    let salt = SaltString::encode_b64(&salt)?;
    Ok(argon2().hash_password(key.as_bytes(), &salt)?.to_string())
}

fn verify_blocking(key: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => argon2().verify_password(key.as_bytes(), &parsed).is_ok(),
        Err(_) => false,
    }
}

// Verified against when no row matches, so unknown emails cost the same as wrong keys.
static DUMMY_HASH: LazyLock<String> =
    LazyLock::new(|| hash_blocking("polym-dummy-recovery-key").expect("dummy hash"));

/// Computes the dummy hash ahead of the first request; call from a blocking thread.
pub fn warm_up() {
    LazyLock::force(&DUMMY_HASH);
}

pub fn generate_key() -> Redacted {
    let mut bytes = [0u8; KEY_BYTES];
    getrandom::fill(&mut bytes).expect("OS RNG");
    let key = URL_SAFE_NO_PAD.encode(bytes);
    zeroize::Zeroize::zeroize(&mut bytes);
    Redacted::new(key)
}

pub fn valid_key_format(key: &str) -> bool {
    key.len() == KEY_LEN && URL_SAFE_NO_PAD.decode(key).is_ok_and(|b| b.len() == KEY_BYTES)
}

/// Returns the canonical lowercase form of a hyphenated UUID v4.
pub fn parse_device_id(s: &str) -> Option<String> {
    if s.len() != 36 {
        return None;
    }
    let id = uuid::Uuid::try_parse(s).ok()?;
    (id.get_version_num() == 4).then(|| id.hyphenated().to_string())
}

pub struct Recovery {
    sem: Arc<Semaphore>,
    wait: Duration,
    in_flight: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
}

struct Slot {
    _permit: OwnedSemaphorePermit,
    in_flight: Arc<AtomicUsize>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.in_flight.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Recovery {
    pub fn new(concurrency: usize, wait: Duration) -> Self {
        Self {
            sem: Arc::new(Semaphore::new(concurrency)),
            wait,
            in_flight: Arc::default(),
            peak: Arc::default(),
        }
    }

    /// Waits for one of the argon2 slots; gives up with 503 after the configured wait.
    pub async fn acquire(&self) -> ApiResult<OwnedSemaphorePermit> {
        match tokio::time::timeout(self.wait, self.sem.clone().acquire_owned()).await {
            Ok(Ok(permit)) => Ok(permit),
            _ => {
                tracing::warn!("hết lượt kiểm tra recovery key sau {:?}", self.wait);
                Err(ApiError::busy())
            }
        }
    }

    async fn run<T: Send + 'static>(&self, f: impl FnOnce() -> T + Send + 'static) -> ApiResult<T> {
        let permit = self.acquire().await?;
        let now = self.in_flight.fetch_add(1, Ordering::SeqCst) + 1;
        self.peak.fetch_max(now, Ordering::SeqCst);
        let slot = Slot { _permit: permit, in_flight: self.in_flight.clone() };
        tokio::task::spawn_blocking(move || {
            let out = f();
            drop(slot);
            out
        })
        .await
        .map_err(|_| ApiError::internal())
    }

    /// Highest number of argon2 operations seen running at once.
    pub fn peak_concurrency(&self) -> usize {
        self.peak.load(Ordering::SeqCst)
    }

    pub async fn hash_key(&self, key: &str) -> ApiResult<String> {
        let key = Redacted::new(key);
        self.run(move || hash_blocking(key.expose())).await?.map_err(|e| {
            tracing::error!(error = %e, "không băm được recovery key");
            ApiError::internal()
        })
    }

    /// Always runs one argon2 verification, against the dummy hash when there is no stored one.
    pub async fn verify_key(&self, key: &str, hash: Option<String>) -> ApiResult<bool> {
        let key = Redacted::new(key);
        self.run(move || match hash {
            Some(h) => verify_blocking(key.expose(), &h),
            None => {
                verify_blocking(key.expose(), &DUMMY_HASH);
                false
            }
        })
        .await
    }

    pub async fn enroll(
        &self,
        pool: &SqlitePool,
        user_id: &str,
        email: &str,
        device_id: &str,
        key: &str,
    ) -> ApiResult<()> {
        let hash = self.hash_key(key).await?;
        sqlx::query(
            "INSERT INTO recovery (user_id, email, device_id, key_hash, created_at) VALUES (?, ?, ?, ?, ?)
             ON CONFLICT (user_id, device_id) DO UPDATE
             SET email = excluded.email, key_hash = excluded.key_hash, created_at = excluded.created_at",
        )
        .bind(user_id)
        .bind(email)
        .bind(device_id)
        .bind(hash)
        .bind(db::now_rfc3339())
        .execute(pool)
        .await?;
        Ok(())
    }

    /// True only when `user_id` is known and has a row for `device_id` whose hash matches `key`.
    pub async fn check(
        &self,
        pool: &SqlitePool,
        user_id: Option<&str>,
        device_id: &str,
        key: &str,
    ) -> ApiResult<bool> {
        let hash = match user_id {
            Some(uid) => find_hash(pool, uid, device_id).await?,
            None => None,
        };
        let had_row = hash.is_some();
        let ok = self.verify_key(key, hash).await?;
        Ok(had_row && ok)
    }
}

impl Default for Recovery {
    fn default() -> Self {
        Self::new(VERIFY_CONCURRENCY, PERMIT_WAIT)
    }
}

pub async fn find_hash(pool: &SqlitePool, user_id: &str, device_id: &str) -> sqlx::Result<Option<String>> {
    sqlx::query_scalar("SELECT key_hash FROM recovery WHERE user_id = ? AND device_id = ?")
        .bind(user_id)
        .bind(device_id)
        .fetch_optional(pool)
        .await
}

pub async fn revoke_by_email(pool: &SqlitePool, email: &str) -> sqlx::Result<u64> {
    let r =
        sqlx::query("DELETE FROM recovery WHERE email = ? COLLATE NOCASE").bind(email).execute(pool).await?;
    Ok(r.rows_affected())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_format() {
        let k = generate_key();
        assert_eq!(k.expose().len(), KEY_LEN);
        assert!(valid_key_format(k.expose()));
        assert!(!valid_key_format(&format!("{}=", &k.expose()[..42])));
        assert!(!valid_key_format("short"));
        assert!(!valid_key_format(&"+".repeat(43)));
    }

    #[test]
    fn device_id_must_be_uuid_v4() {
        assert_eq!(
            parse_device_id("3F0C2A4E-8B1D-4C6F-9A2E-5D7B8C9E0F12").as_deref(),
            Some("3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12")
        );
        assert!(parse_device_id("6ba7b810-9dad-11d1-80b4-00c04fd430c8").is_none());
        assert!(parse_device_id("3f0c2a4e8b1d4c6f9a2e5d7b8c9e0f12").is_none());
        assert!(parse_device_id("").is_none());
    }

    #[tokio::test]
    async fn enroll_check_and_revoke() {
        let pool = db::open_memory().await.unwrap();
        let r = Recovery::default();
        let dev = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";
        let key = generate_key();
        r.enroll(&pool, "u1", "An@Cty.vn", dev, key.expose()).await.unwrap();
        assert!(r.check(&pool, Some("u1"), dev, key.expose()).await.unwrap());
        assert!(!r.check(&pool, Some("u1"), dev, generate_key().expose()).await.unwrap());
        assert!(!r.check(&pool, None, dev, key.expose()).await.unwrap());
        assert_eq!(revoke_by_email(&pool, "an@cty.vn").await.unwrap(), 1);
        assert!(!r.check(&pool, Some("u1"), dev, key.expose()).await.unwrap());
    }
}
