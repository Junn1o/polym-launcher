use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;

use crate::error::ApiError;
use crate::secrets::Redacted;

pub const WRAPPER_PATH: &str = "/usr/local/sbin/polym-nb-passwd";

#[async_trait]
pub trait PasswordSetter: Send + Sync {
    async fn set_password(&self, email: &str, password: &Redacted) -> Result<(), ApiError>;
}

pub struct SudoWrapper {
    path: PathBuf,
    timeout: Duration,
}

impl SudoWrapper {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into(), timeout: Duration::from_secs(30) }
    }
}

impl Default for SudoWrapper {
    fn default() -> Self {
        Self::new(WRAPPER_PATH)
    }
}

#[async_trait]
impl PasswordSetter for SudoWrapper {
    async fn set_password(&self, email: &str, password: &Redacted) -> Result<(), ApiError> {
        use std::process::Stdio;
        use tokio::io::AsyncWriteExt;

        let mut child = tokio::process::Command::new("sudo")
            .arg("-n")
            .arg(&self.path)
            .arg(email)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true)
            .spawn()
            .map_err(|e| {
                tracing::error!(error = %e, "không chạy được wrapper đổi mật khẩu");
                ApiError::upstream()
            })?;

        if let Some(mut stdin) = child.stdin.take() {
            let mut line = format!("{}\n", password.expose());
            let r = stdin.write_all(line.as_bytes()).await;
            zeroize::Zeroize::zeroize(&mut line);
            r.map_err(|_| ApiError::upstream())?;
        }

        let out = match tokio::time::timeout(self.timeout, child.wait_with_output()).await {
            Ok(Ok(out)) => out,
            Ok(Err(e)) => {
                tracing::error!(error = %e, "wrapper đổi mật khẩu lỗi");
                return Err(ApiError::upstream());
            }
            Err(_) => {
                tracing::error!("wrapper đổi mật khẩu quá 30 s");
                return Err(ApiError::upstream());
            }
        };
        if out.status.success() {
            return Ok(());
        }
        let mut stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        stderr.truncate(500);
        tracing::error!(code = out.status.code(), stderr = %stderr.trim(), "wrapper đổi mật khẩu thất bại");
        Err(ApiError::upstream())
    }
}

pub fn check_policy(_password: &str) -> Result<(), ApiError> {
    Ok(())
}

pub fn valid_email(_email: &str) -> bool {
    true
}
