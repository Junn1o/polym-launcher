use std::sync::Arc;

use keyring_core::{Entry, Error};
use polym_core::error::LauncherError;
use polym_core::recovery::{AccountInfo, MachineStore, RecoveryEntries};

use crate::settings::Settings;

pub const TARGET: &str = "Polym/recovery";
const USER: &str = "Polym";

// Recovery keys live in the OS credential store; the device id and last account in settings.json.
pub struct OsStore {
    pub settings: Arc<Settings>,
}

impl MachineStore for OsStore {
    fn device_id(&self) -> String {
        self.settings.device_id()
    }

    fn entries(&self) -> Result<RecoveryEntries, LauncherError> {
        match read(TARGET) {
            Ok(v) => Ok(RecoveryEntries::from_json(v.as_deref().unwrap_or_default())),
            Err(e) => {
                tracing::warn!(error = %e, "không đọc được kho bí mật của hệ điều hành");
                Err(LauncherError::NoRecoveryKey)
            }
        }
    }

    fn save_entries(&self, entries: &RecoveryEntries) -> Result<(), LauncherError> {
        let result = if entries.is_empty() { delete(TARGET) } else { write(TARGET, &entries.to_json()) };
        result.map_err(|e| {
            tracing::warn!(error = %e, "không ghi được kho bí mật của hệ điều hành");
            LauncherError::NoRecoveryKey
        })
    }

    fn last_account(&self) -> Option<AccountInfo> {
        self.settings.last_account()
    }

    fn set_last_account(&self, account: &AccountInfo) {
        if let Err(e) = self.settings.set_last_account(account) {
            tracing::warn!(error = %e, "không ghi được thông tin tài khoản cuối");
        }
    }
}

fn entry(target: &str) -> Result<Entry, Error> {
    keyring::Entry::store_status().as_ref().map_err(|_| Error::NoDefaultStore)?;
    #[cfg(windows)]
    {
        let mods = std::collections::HashMap::from([("target", target)]);
        Entry::new_with_modifiers(target, USER, &mods)
    }
    #[cfg(not(windows))]
    {
        Entry::new(target, USER)
    }
}

pub fn read(target: &str) -> Result<Option<String>, Error> {
    match entry(target)?.get_password() {
        Ok(v) => Ok(Some(v)),
        Err(Error::NoEntry) => Ok(None),
        Err(e) => Err(e),
    }
}

pub fn write(target: &str, value: &str) -> Result<(), Error> {
    entry(target)?.set_password(value)
}

pub fn delete(target: &str) -> Result<(), Error> {
    match entry(target)?.delete_credential() {
        Ok(()) | Err(Error::NoEntry) => Ok(()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Touches the real OS credential store, so it only runs on request.
    #[test]
    #[ignore]
    fn os_store_round_trip() {
        let target = "Polym/recovery-selftest";
        delete(target).unwrap();
        assert_eq!(read(target).unwrap(), None);
        write(target, "{\"v\":1}").unwrap();
        assert_eq!(read(target).unwrap().as_deref(), Some("{\"v\":1}"));
        write(target, "{\"v\":2}").unwrap();
        assert_eq!(read(target).unwrap().as_deref(), Some("{\"v\":2}"));
        delete(target).unwrap();
        assert_eq!(read(target).unwrap(), None);
    }
}
