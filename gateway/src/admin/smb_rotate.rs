// Research R8: write <file>.new, set the Samba password, then rename over the old file.
// If smbpasswd fails the .new file is removed and the old password keeps working.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::json;

use super::{AdminError, AdminResult, Report};
use crate::secrets::Redacted;

pub const PASSWORD_LEN: usize = 24;

#[async_trait]
pub trait SambaPassword: Send + Sync {
    async fn set(&self, user: &str, password: &Redacted) -> Result<(), String>;
}

pub struct Smbpasswd;

#[async_trait]
impl SambaPassword for Smbpasswd {
    async fn set(&self, user: &str, password: &Redacted) -> Result<(), String> {
        use std::process::Stdio;
        use tokio::io::AsyncWriteExt;

        let mut child = tokio::process::Command::new("smbpasswd")
            .arg("-s")
            .arg(user)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| format!("không chạy được smbpasswd: {e}"))?;
        if let Some(mut stdin) = child.stdin.take() {
            let mut input = format!("{0}\n{0}\n", password.expose());
            let r = stdin.write_all(input.as_bytes()).await;
            zeroize::Zeroize::zeroize(&mut input);
            r.map_err(|e| format!("không ghi được stdin cho smbpasswd: {e}"))?;
        }
        let out = tokio::time::timeout(Duration::from_secs(30), child.wait_with_output())
            .await
            .map_err(|_| "smbpasswd quá 30 s".to_string())?
            .map_err(|e| format!("smbpasswd lỗi: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(format!(
                "smbpasswd thoát với mã {:?}: {}",
                out.status.code(),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    }
}

pub fn random_password() -> Redacted {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    let mut out = String::with_capacity(PASSWORD_LEN);
    let mut buf = [0u8; 64];
    while out.len() < PASSWORD_LEN {
        getrandom::fill(&mut buf).expect("OS RNG");
        // 248 = 4 * 62 keeps the distribution uniform.
        out.extend(buf.iter().filter(|&&b| b < 248).map(|&b| ALPHABET[(b % 62) as usize] as char));
    }
    out.truncate(PASSWORD_LEN);
    zeroize::Zeroize::zeroize(&mut buf);
    Redacted::new(out)
}

fn new_path(file: &Path) -> PathBuf {
    PathBuf::from(format!("{}.new", file.display()))
}

fn write_new(file: &Path, new: &Path, password: &Redacted) -> std::io::Result<()> {
    let _ = std::fs::remove_file(new);
    let mut opts = std::fs::OpenOptions::new();
    opts.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opts, 0o640);
    let mut f = opts.open(new)?;
    #[cfg(unix)]
    if let Ok(meta) = std::fs::metadata(file) {
        use std::os::unix::fs::MetadataExt;
        std::os::unix::fs::fchown(&f, Some(meta.uid()), Some(meta.gid()))?;
    }
    #[cfg(not(unix))]
    let _ = file;
    f.write_all(password.expose().as_bytes())?;
    f.write_all(b"\n")?;
    f.sync_all()
}

pub async fn rotate(file: &Path, user: &str, samba: &dyn SambaPassword) -> Result<(), AdminError> {
    let password = random_password();
    let new = new_path(file);
    write_new(file, &new, &password)
        .map_err(|e| AdminError::Business(format!("không ghi được {}: {e}", new.display())))?;
    if let Err(e) = samba.set(user, &password).await {
        let _ = std::fs::remove_file(&new);
        return Err(AdminError::Upstream(format!("đổi mật khẩu Samba thất bại, giữ mật khẩu cũ: {e}")));
    }
    std::fs::rename(&new, file).map_err(|e| {
        AdminError::Business(format!(
            "Samba đã nhận mật khẩu mới nhưng không thay được {}: {e}; mật khẩu mới nằm ở {}",
            file.display(),
            new.display()
        ))
    })
}

pub async fn run(db: &sqlx::SqlitePool, file: &Path, user: &str, samba: &dyn SambaPassword) -> AdminResult {
    let result = rotate(file, user, samba).await;
    let outcome = match &result {
        Ok(()) => "ok",
        Err(AdminError::Upstream(_)) => "UPSTREAM_UNAVAILABLE",
        Err(_) => "INTERNAL",
    };
    crate::audit::record(db, crate::audit::Action::SmbRotate, None, None, outcome).await;
    result?;
    Ok(Report { text: "Đã đổi mật khẩu Samba.".into(), json: json!({ "ok": true }) })
}
