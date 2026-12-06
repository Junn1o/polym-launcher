use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

pub static MIGRATOR: sqlx::migrate::Migrator = sqlx::migrate!("./migrations");

const AUDIT_RETENTION_DAYS: i64 = 180;

pub fn now_rfc3339() -> String {
    format_rfc3339(OffsetDateTime::now_utc())
}

pub fn format_rfc3339(t: OffsetDateTime) -> String {
    t.to_offset(time::UtcOffset::UTC).replace_nanosecond(0).unwrap_or(t).format(&Rfc3339).unwrap_or_default()
}

pub async fn open(path: &Path) -> anyhow::Result<SqlitePool> {
    let opts = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new().max_connections(4).connect_with(opts).await?;
    MIGRATOR.run(&pool).await?;
    purge_audit(&pool).await?;
    Ok(pool)
}

pub async fn open_memory() -> anyhow::Result<SqlitePool> {
    let opts = SqliteConnectOptions::from_str("sqlite::memory:")?;
    let pool = SqlitePoolOptions::new().max_connections(1).connect_with(opts).await?;
    MIGRATOR.run(&pool).await?;
    Ok(pool)
}

pub async fn purge_audit(pool: &SqlitePool) -> sqlx::Result<u64> {
    let cutoff = format_rfc3339(OffsetDateTime::now_utc() - time::Duration::days(AUDIT_RETENTION_DAYS));
    let r = sqlx::query("DELETE FROM audit WHERE at < ?").bind(cutoff).execute(pool).await?;
    Ok(r.rows_affected())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn purge_removes_only_old_rows() {
        let pool = open_memory().await.unwrap();
        let old = format_rfc3339(OffsetDateTime::now_utc() - time::Duration::days(181));
        for at in [old, now_rfc3339()] {
            sqlx::query("INSERT INTO audit (at, action, result) VALUES (?, 'approve', 'ok')")
                .bind(at)
                .execute(&pool)
                .await
                .unwrap();
        }
        assert_eq!(purge_audit(&pool).await.unwrap(), 1);
    }
}
