use std::fmt;
use std::path::{Path, PathBuf};

use zeroize::Zeroize;

pub struct Redacted(String);

impl Redacted {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl Drop for Redacted {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}

impl fmt::Debug for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl fmt::Display for Redacted {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

impl<'de> serde::Deserialize<'de> for Redacted {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(Redacted)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    #[error("thiếu file {0}")]
    Missing(PathBuf),
    #[error("file {path} có quyền {mode:o}, rộng hơn 0640")]
    TooOpen { path: PathBuf, mode: u32 },
    #[error("file {0} rỗng")]
    Empty(PathBuf),
    #[error("không đọc được {path}: {source}")]
    Io { path: PathBuf, source: std::io::Error },
}

pub fn read_secret(path: &Path) -> Result<Redacted, SecretError> {
    let meta = std::fs::metadata(path).map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => SecretError::Missing(path.to_owned()),
        _ => SecretError::Io { path: path.to_owned(), source: e },
    })?;
    check_mode(path, &meta)?;
    let mut raw =
        std::fs::read_to_string(path).map_err(|e| SecretError::Io { path: path.to_owned(), source: e })?;
    let value = Redacted::new(raw.trim_end_matches(['\r', '\n']));
    raw.zeroize();
    if value.expose().is_empty() {
        return Err(SecretError::Empty(path.to_owned()));
    }
    Ok(value)
}

#[cfg(unix)]
fn check_mode(path: &Path, meta: &std::fs::Metadata) -> Result<(), SecretError> {
    use std::os::unix::fs::PermissionsExt;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o027 != 0 {
        return Err(SecretError::TooOpen { path: path.to_owned(), mode });
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_mode(_path: &Path, _meta: &std::fs::Metadata) -> Result<(), SecretError> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn debug_and_display_hide_value() {
        let s = Redacted::new("nbp_secret");
        assert_eq!(format!("{s:?} {s}"), "*** ***");
    }

    #[test]
    fn reads_and_trims() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("pat");
        std::fs::write(&p, "abc\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o640)).unwrap();
        }
        assert_eq!(read_secret(&p).unwrap().expose(), "abc");
    }

    #[test]
    fn missing_and_empty() {
        let dir = tempfile::tempdir().unwrap();
        assert!(matches!(read_secret(&dir.path().join("x")), Err(SecretError::Missing(_))));
        let p = dir.path().join("e");
        std::fs::write(&p, "\n").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o600)).unwrap();
        }
        assert!(matches!(read_secret(&p), Err(SecretError::Empty(_))));
    }

    #[cfg(unix)]
    #[test]
    fn world_readable_rejected() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("pat");
        std::fs::write(&p, "abc").unwrap();
        std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
        assert!(matches!(read_secret(&p), Err(SecretError::TooOpen { .. })));
    }
}
