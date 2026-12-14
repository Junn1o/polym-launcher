// The machine name on Fedora (specs/007 research R9): polkit asks for the admin password, no helper needed.

use async_trait::async_trait;
use polym_core::error::LauncherError;
use polym_core::rename::{HostFailure, HostOs, Platform};

pub struct LinuxHostOs;

// pkexec: 126 = the dialog was dismissed or the user is not allowed, 127 = authentication failed or no agent.
fn from_pkexec(code: Option<i32>) -> Result<(), HostFailure> {
    match code {
        Some(0) => Ok(()),
        Some(126) => Err(LauncherError::RenameCancelled.into()),
        Some(127) => Err(LauncherError::RenameElevationBlocked.into()),
        _ => Err(LauncherError::RenameFailed.into()),
    }
}

#[async_trait]
impl HostOs for LinuxHostOs {
    fn platform(&self) -> Platform {
        Platform::Linux
    }

    fn current(&self) -> Result<String, LauncherError> {
        std::fs::read_to_string("/proc/sys/kernel/hostname")
            .map(|s| s.trim().to_string())
            .map_err(|_| LauncherError::RenameFailed)
    }

    fn pending(&self) -> Option<String> {
        None
    }

    fn domain_joined(&self) -> bool {
        false
    }

    async fn rename(&self, name: &str) -> Result<(), HostFailure> {
        let name = name.to_string();
        tokio::task::spawn_blocking(move || {
            match std::process::Command::new("pkexec").args(["hostnamectl", "set-hostname", &name]).status() {
                Ok(status) => from_pkexec(status.code()),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    Err(LauncherError::RenameElevationBlocked.into())
                }
                Err(_) => Err(LauncherError::RenameFailed.into()),
            }
        })
        .await
        .map_err(|_| HostFailure::from(LauncherError::RenameFailed))?
    }

    async fn restart(&self) -> Result<(), LauncherError> {
        Err(LauncherError::RenameFailed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkexec_exit_codes() {
        assert_eq!(from_pkexec(Some(0)), Ok(()));
        assert_eq!(from_pkexec(Some(126)).unwrap_err().error, LauncherError::RenameCancelled);
        assert_eq!(from_pkexec(Some(127)).unwrap_err().error, LauncherError::RenameElevationBlocked);
        assert_eq!(from_pkexec(Some(1)).unwrap_err().error, LauncherError::RenameFailed);
        assert_eq!(from_pkexec(None).unwrap_err().error, LauncherError::RenameFailed);
    }
}
