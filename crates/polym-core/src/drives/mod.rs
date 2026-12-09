pub mod cleanup;
pub mod errors;
pub mod reconcile;
pub mod worker;

use std::net::Ipv4Addr;

use serde::{Deserialize, Serialize};

use crate::error::LauncherError;
use crate::secret::Secret;

pub const SMB_USER: &str = "polym";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveKind {
    Share,
    Release,
    Tool,
}

impl DriveKind {
    pub const ALL: [DriveKind; 3] = [Self::Share, Self::Release, Self::Tool];

    pub fn share(self) -> &'static str {
        match self {
            Self::Share => "polym-share",
            Self::Release => "polym-release",
            Self::Tool => "polym-tool",
        }
    }

    pub fn default_letter(self) -> char {
        match self {
            Self::Share => 'P',
            Self::Release => 'R',
            Self::Tool => 'T',
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Share => "Polym Share",
            Self::Release => "Polym Release",
            Self::Tool => "Polym Tool",
        }
    }

    pub fn unc(self, ip: Ipv4Addr) -> String {
        format!(r"\\{ip}\{}", self.share())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Letters {
    pub share: char,
    pub release: char,
    pub tool: char,
}

impl Default for Letters {
    fn default() -> Self {
        Self { share: 'P', release: 'R', tool: 'T' }
    }
}

pub fn is_valid_letter(c: char) -> bool {
    ('D'..='Z').contains(&c)
}

impl Letters {
    pub fn get(&self, kind: DriveKind) -> char {
        match kind {
            DriveKind::Share => self.share,
            DriveKind::Release => self.release,
            DriveKind::Tool => self.tool,
        }
    }

    pub fn set(&mut self, kind: DriveKind, letter: char) {
        match kind {
            DriveKind::Share => self.share = letter,
            DriveKind::Release => self.release = letter,
            DriveKind::Tool => self.tool = letter,
        }
    }

    // A letter outside D–Z, or one already used by an earlier kind, falls back to that kind's default;
    // if that still collides, all three go back to the defaults.
    pub fn sanitized(self) -> Self {
        let mut out = Letters::default();
        let mut used = Vec::new();
        for kind in DriveKind::ALL {
            let c = self.get(kind).to_ascii_uppercase();
            let c = if is_valid_letter(c) && !used.contains(&c) { c } else { kind.default_letter() };
            if used.contains(&c) {
                return Letters::default();
            }
            used.push(c);
            out.set(kind, c);
        }
        out
    }

    pub fn contains(&self, letter: char) -> bool {
        DriveKind::ALL.iter().any(|k| self.get(*k) == letter)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LetterState {
    Free,
    Local,
    Network { remote: String, available: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DriveState {
    Connected,
    Connecting,
    Waiting,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriveError {
    pub code: LauncherError,
    pub win32: Option<u32>,
}

impl DriveError {
    pub fn new(code: LauncherError) -> Self {
        Self { code, win32: None }
    }
}

impl Serialize for DriveError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("DriveError", 2)?;
        st.serialize_field("code", self.code.code())?;
        st.serialize_field("win32", &self.win32)?;
        st.end()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DriveStatus {
    pub kind: DriveKind,
    pub letter: char,
    pub state: DriveState,
    pub error: Option<DriveError>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ServerView {
    pub host: String,
    pub ip: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DrivesSnapshot {
    pub drives: Vec<DriveStatus>,
    pub server: Option<ServerView>,
    pub busy: bool,
}

impl DrivesSnapshot {
    pub fn get(&self, kind: DriveKind) -> &DriveStatus {
        self.drives.iter().find(|d| d.kind == kind).expect("every kind has a status")
    }
}

// Windows calls behind a trait so the decisions stay testable. Errors are raw Win32 codes.
pub trait DriveOs: Send + Sync {
    fn is_elevated(&self) -> bool;
    fn letter_state(&self, letter: char) -> LetterState;
    // Where a network letter points, without touching the network: a dead drive must not stall the caller.
    fn remote(&self, letter: char) -> Option<String> {
        match self.letter_state(letter) {
            LetterState::Network { remote, .. } => Some(remote),
            _ => None,
        }
    }
    fn free_letters(&self) -> Vec<char>;
    fn map(&self, letter: char, unc: &str, user: &str, password: Option<&Secret>) -> Result<(), u32>;
    fn unmap(&self, letter: char) -> Result<(), u32>;
    fn unmap_server(&self, ip: Ipv4Addr) -> Result<(), u32>;
    fn save_credential(&self, ip: Ipv4Addr, user: &str, password: &Secret) -> Result<(), u32>;
    fn delete_credential(&self, ip: Ipv4Addr) -> Result<(), u32>;
    fn set_zone(&self, ip: Ipv4Addr) -> Result<(), u32>;
    fn clear_zone(&self) -> Result<(), u32>;
    fn set_label(&self, ip: Ipv4Addr, share: &str, label: &str);
    fn clear_label(&self, ip: Ipv4Addr, share: &str);
}

pub trait DriveConfig: Send + Sync {
    fn letters(&self) -> Letters;
    fn set_letter(&self, kind: DriveKind, letter: char);
    fn server_ip(&self) -> Option<Ipv4Addr>;
    fn set_server_ip(&self, ip: Ipv4Addr);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_fall_back_when_invalid_or_repeated() {
        let l = Letters { share: 'q', release: 'Q', tool: 'A' }.sanitized();
        assert_eq!(l, Letters { share: 'Q', release: 'R', tool: 'T' });
        let l = Letters { share: 'P', release: 'P', tool: 'T' }.sanitized();
        assert_eq!(l, Letters::default(), "trùng ký tự thì loại sau về mặc định");
        let l = Letters { share: 'T', release: 'R', tool: 'T' }.sanitized();
        assert_eq!(l, Letters::default(), "mặc định cũng trùng thì về cả bộ mặc định");
    }

    #[test]
    fn drive_error_serializes_flat() {
        let e = DriveError { code: LauncherError::DriveLetterTaken, win32: Some(85) };
        assert_eq!(serde_json::to_string(&e).unwrap(), r#"{"code":"DRIVE_LETTER_TAKEN","win32":85}"#);
    }

    #[test]
    fn unc_uses_the_ip() {
        assert_eq!(DriveKind::Tool.unc(Ipv4Addr::new(100, 89, 253, 110)), r"\\100.89.253.110\polym-tool");
    }
}
