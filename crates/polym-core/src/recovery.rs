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
    // NetBird user id; names the user's mailbox folder. Empty in settings saved before 006.
    #[serde(default)]
    pub user_id: String,
    // This machine's name in the network (`peer_name` of `/me`). Empty in settings saved before 007.
    #[serde(default)]
    pub peer_name: String,
}

impl AccountInfo {
    pub fn new(email: &str, name: &str, idp: Idp, role: &str) -> Self {
        let can_reset = idp == Idp::Local && !is_admin_role(role);
        Self {
            email: email.into(),
            name: name.into(),
            idp,
            role: role.into(),
            can_reset,
            user_id: String::new(),
            peer_name: String::new(),
        }
    }

    pub fn with_user_id(mut self, id: &str) -> Self {
        self.user_id = id.into();
        self
    }

    pub fn with_peer_name(mut self, name: &str) -> Self {
        self.peer_name = name.into();
        self
    }

    pub fn is_admin(&self) -> bool {
        is_admin_role(&self.role)
    }
}

fn is_admin_role(role: &str) -> bool {
    matches!(role, "owner" | "admin")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ResetMode {
    Online,
    Key,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BlockedReason {
    Google,
    Admin,
}

impl BlockedReason {
    pub fn of(account: &AccountInfo) -> Option<Self> {
        if account.idp != Idp::Local {
            Some(Self::Google)
        } else if account.is_admin() {
            Some(Self::Admin)
        } else {
            None
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ResetOptions {
    pub mode: ResetMode,
    pub accounts: Vec<String>,
    pub blocked_reason: Option<BlockedReason>,
}

// Device id, recovery keys and the last account seen: everything the launcher keeps per OS user.
pub trait MachineStore: Send + Sync {
    fn device_id(&self) -> String;
    fn entries(&self) -> Result<RecoveryEntries, LauncherError>;
    fn save_entries(&self, entries: &RecoveryEntries) -> Result<(), LauncherError>;
    fn last_account(&self) -> Option<AccountInfo>;
    fn set_last_account(&self, account: &AccountInfo);
}
