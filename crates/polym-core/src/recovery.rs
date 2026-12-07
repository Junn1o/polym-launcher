use std::fmt;

use serde::{Deserialize, Serialize};

use crate::error::LauncherError;
use crate::onboard::Idp;
use crate::secret::Secret;

pub const MAX_ACCOUNTS: usize = 10;
const VERSION: u32 = 1;

// The recovery keys of every account that enrolled on this machine, kept as one OS credential.
#[derive(Default)]
pub struct RecoveryEntries {
    accounts: Vec<(String, Secret)>,
}

#[derive(Serialize, Deserialize)]
struct Wire {
    v: u32,
    accounts: Vec<WireAccount>,
}

#[derive(Serialize, Deserialize)]
struct WireAccount {
    email: String,
    key: String,
}

impl RecoveryEntries {
    pub fn from_json(s: &str) -> Self {
        match serde_json::from_str::<Wire>(s) {
            Ok(w) if w.v == VERSION => {
                let mut e = Self::default();
                for a in w.accounts {
                    e.put(&a.email, Secret::new(a.key));
                }
                e
            }
            _ => {
                if !s.is_empty() {
                    tracing::warn!("kho khoá khôi phục không đọc được, coi như rỗng");
                }
                Self::default()
            }
        }
    }

    pub fn to_json(&self) -> String {
        let w = Wire {
            v: VERSION,
            accounts: self
                .accounts
                .iter()
                .map(|(email, key)| WireAccount { email: email.clone(), key: key.expose().to_string() })
                .collect(),
        };
        serde_json::to_string(&w).expect("serialize recovery entries")
    }

    fn position(&self, email: &str) -> Option<usize> {
        self.accounts.iter().position(|(e, _)| e.eq_ignore_ascii_case(email))
    }

    pub fn get(&self, email: &str) -> Option<&Secret> {
        self.position(email).map(|i| &self.accounts[i].1)
    }

    pub fn put(&mut self, email: &str, key: Secret) {
        if let Some(i) = self.position(email) {
            self.accounts.remove(i);
        }
        if self.accounts.len() >= MAX_ACCOUNTS {
            self.accounts.remove(0);
        }
        self.accounts.push((email.to_string(), key));
    }

    pub fn remove(&mut self, email: &str) -> bool {
        self.position(email).map(|i| self.accounts.remove(i)).is_some()
    }

    pub fn emails(&self) -> Vec<String> {
        self.accounts.iter().map(|(e, _)| e.clone()).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.accounts.is_empty()
    }
}

impl fmt::Debug for RecoveryEntries {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("RecoveryEntries").field("emails", &self.emails()).finish()
    }
}

pub fn new_device_id() -> String {
    uuid::Uuid::new_v4().hyphenated().to_string()
}

pub fn is_valid_device_id(s: &str) -> bool {
    s.len() == 36
        && s == s.to_ascii_lowercase()
        && uuid::Uuid::try_parse(s).is_ok_and(|u| u.get_version_num() == 4)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountInfo {
    pub email: String,
    pub name: String,
    pub idp: Idp,
    pub role: String,
    pub can_reset: bool,
}

impl AccountInfo {
    pub fn new(email: &str, name: &str, idp: Idp, role: &str) -> Self {
        let can_reset = idp == Idp::Local && !is_admin_role(role);
        Self { email: email.into(), name: name.into(), idp, role: role.into(), can_reset }
    }

    pub fn is_admin(&self) -> bool {
        is_admin_role(&self.role)
    }
}

fn is_admin_role(role: &str) -> bool {
    matches!(role, "owner" | "admin")
}

// Device id, recovery keys and the last account seen: everything the launcher keeps per OS user.
pub trait MachineStore: Send + Sync {
    fn device_id(&self) -> String;
    fn entries(&self) -> Result<RecoveryEntries, LauncherError>;
    fn save_entries(&self, entries: &RecoveryEntries) -> Result<(), LauncherError>;
    fn last_account(&self) -> Option<AccountInfo>;
    fn set_last_account(&self, account: &AccountInfo);
}
