use std::path::PathBuf;
use std::time::Duration;

use async_trait::async_trait;

use crate::error::{ApiError, ErrorCode};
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

pub const MIN_PASSWORD: usize = 8;
pub const MAX_PASSWORD: usize = 128;
pub const MAX_EMAIL: usize = 254;

fn weak(message: &str) -> ApiError {
    ApiError::new(ErrorCode::WeakPassword, message)
}

// data-model.md, new_password rule. Control characters are refused too: the wrapper reads one line from stdin.
pub fn check_policy(password: &str) -> Result<(), ApiError> {
    let len = password.chars().count();
    if len < MIN_PASSWORD {
        return Err(weak("Mật khẩu cần ít nhất 8 ký tự"));
    }
    if len > MAX_PASSWORD {
        return Err(weak("Mật khẩu tối đa 128 ký tự"));
    }
    if password.chars().any(char::is_control) {
        return Err(weak("Mật khẩu không được chứa ký tự điều khiển hoặc xuống dòng"));
    }
    if !password.chars().any(char::is_uppercase) {
        return Err(weak("Mật khẩu cần ít nhất 1 chữ hoa"));
    }
    if !password.chars().any(|c| c.is_ascii_digit()) {
        return Err(weak("Mật khẩu cần ít nhất 1 chữ số"));
    }
    if !password.chars().any(|c| !c.is_alphanumeric()) {
        return Err(weak("Mật khẩu cần ít nhất 1 ký tự đặc biệt"));
    }
    Ok(())
}

// Same pattern as the wrapper (research R7): ^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$
pub fn valid_email(email: &str) -> bool {
    if email.len() > MAX_EMAIL {
        return false;
    }
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    let Some((host, tld)) = domain.rsplit_once('.') else {
        return false;
    };
    let local_ok =
        !local.is_empty() && local.bytes().all(|b| b.is_ascii_alphanumeric() || b"._%+-".contains(&b));
    let host_ok = !host.is_empty() && host.bytes().all(|b| b.is_ascii_alphanumeric() || b".-".contains(&b));
    let tld_ok = tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic());
    local_ok && host_ok && tld_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_pattern() {
        for ok in ["an@cty.vn", "a.b+c_d%e-f@sub.example-x.com", "A1@B.CO"] {
            assert!(valid_email(ok), "{ok}");
        }
        for bad in
            ["", "a@b", "an@cty", "an@@cty.vn", "a b@c.vn", "x;y@a.vn", "an@cty.v1", "@cty.vn", "an@.vn"]
        {
            assert!(!valid_email(bad), "{bad}");
        }
        assert!(!valid_email(&format!("{}@cty.vn", "a".repeat(250))));
    }
}
