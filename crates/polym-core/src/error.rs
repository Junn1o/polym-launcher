use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, thiserror::Error)]
pub enum LauncherError {
    #[error("NOT_INVITE")]
    NotInvite,
    #[error("INVITE_EXPIRED")]
    InviteExpired,
    #[error("INVITE_INVALID")]
    InviteInvalid,
    #[error("EMAIL_TAKEN")]
    EmailTaken,
    #[error("WEAK_PASSWORD")]
    WeakPassword,
    #[error("NO_NETWORK")]
    NoNetwork,
    #[error("SERVER_ERROR")]
    ServerError,
    #[error("NETBIRD_NOT_INSTALLED")]
    NetbirdNotInstalled,
    #[error("NETBIRD_CLI_FAILED")]
    NetbirdCliFailed,
    #[error("LOGIN_TIMEOUT")]
    LoginTimeout,
    #[error("LOGIN_FAILED")]
    LoginFailed,
    #[error("ACCOUNT_BLOCKED")]
    AccountBlocked,
    #[error("ONBOARD_UNREACHABLE")]
    OnboardUnreachable,
    #[error("APPROVE_NOT_FOUND")]
    ApproveNotFound,
    #[error("APPROVE_NOT_PENDING")]
    ApproveNotPending,
    #[error("APPROVED_STILL_PENDING")]
    ApprovedStillPending,
    #[error("UPSTREAM_UNAVAILABLE")]
    UpstreamUnavailable,
    #[error("BUSY")]
    Busy,
    #[error("INVALID_KEY")]
    InvalidKey,
    #[error("ADMIN_RESET_FORBIDDEN")]
    AdminResetForbidden,
    #[error("NOT_LOCAL_USER")]
    NotLocalUser,
    #[error("NO_RECOVERY_KEY")]
    NoRecoveryKey,
    #[error("SMB_UNREACHABLE")]
    SmbUnreachable,
    #[error("SMB_AUTH")]
    SmbAuth,
    #[error("DRIVE_LETTER_TAKEN")]
    DriveLetterTaken,
    #[error("SMB_CONFLICT")]
    SmbConflict,
    #[error("DRIVE_IN_USE")]
    DriveInUse,
    #[error("SMB_DENIED")]
    SmbDenied,
    #[error("SMB_SECURITY")]
    SmbSecurity,
    #[error("SMB_OTHER")]
    SmbOther,
    #[error("DRIVE_ELEVATED")]
    DriveElevated,
    #[error("TOOL_DRIVE_NOT_READY")]
    ToolDriveNotReady,
    #[error("TOOL_RUNTIME_MISSING")]
    ToolRuntimeMissing,
    #[error("TOOL_ENTRY_MISSING")]
    ToolEntryMissing,
    #[error("TOOL_START_FAILED")]
    ToolStartFailed,
    #[error("TOOL_FAILED")]
    ToolFailed,
    #[error("P2P_UNREACHABLE")]
    P2pUnreachable,
    #[error("P2P_DECLINED")]
    P2pDeclined,
    #[error("P2P_TIMEOUT")]
    P2pTimeout,
    #[error("P2P_NOT_RECEIVING")]
    P2pNotReceiving,
    #[error("P2P_NO_SPACE")]
    P2pNoSpace,
    #[error("P2P_HASH_MISMATCH")]
    P2pHashMismatch,
    #[error("P2P_INTERRUPTED")]
    P2pInterrupted,
    #[error("P2P_FILE_CHANGED")]
    P2pFileChanged,
    #[error("P2P_FILE_READ")]
    P2pFileRead,
    #[error("P2P_PORT_BUSY")]
    P2pPortBusy,
    #[error("P2P_OLD_VERSION")]
    P2pOldVersion,
    #[error("P2P_BUSY")]
    P2pBusy,
    #[error("INBOX_NOT_READY")]
    InboxNotReady,
    #[error("INBOX_WRITE")]
    InboxWrite,
    #[error("INBOX_HASH_MISMATCH")]
    InboxHashMismatch,
    #[error("FILE_GONE")]
    FileGone,
    #[error("UPDATE_DOWNLOAD")]
    UpdateDownload,
    #[error("UPDATE_DISK_FULL")]
    UpdateDiskFull,
    #[error("UPDATE_SIGNATURE")]
    UpdateSignature,
    #[error("UPDATE_INSTALL")]
    UpdateInstall,
    #[error("UPDATE_REQUIRED")]
    UpdateRequired,
    #[error("NAME_TAKEN")]
    NameTaken,
    #[error("RENAME_CANCELLED")]
    RenameCancelled,
    #[error("RENAME_ELEVATION_BLOCKED")]
    RenameElevationBlocked,
    #[error("RENAME_DOMAIN_JOINED")]
    RenameDomainJoined,
    #[error("RENAME_FAILED")]
    RenameFailed,
    #[error("RENAME_HELPER_MISSING")]
    RenameHelperMissing,
    // Internal only: the private gateway did not recognise this peer, so the caller falls back to the key path.
    #[error("UNKNOWN_PEER")]
    UnknownPeer,
}

impl LauncherError {
    pub const ALL: [LauncherError; 63] = [
        Self::NotInvite,
        Self::InviteExpired,
        Self::InviteInvalid,
        Self::EmailTaken,
        Self::WeakPassword,
        Self::NoNetwork,
        Self::ServerError,
        Self::NetbirdNotInstalled,
        Self::NetbirdCliFailed,
        Self::LoginTimeout,
        Self::LoginFailed,
        Self::AccountBlocked,
        Self::OnboardUnreachable,
        Self::ApproveNotFound,
        Self::ApproveNotPending,
        Self::ApprovedStillPending,
        Self::UpstreamUnavailable,
        Self::Busy,
        Self::InvalidKey,
        Self::AdminResetForbidden,
        Self::NotLocalUser,
        Self::NoRecoveryKey,
        Self::SmbUnreachable,
        Self::SmbAuth,
        Self::DriveLetterTaken,
        Self::SmbConflict,
        Self::DriveInUse,
        Self::SmbDenied,
        Self::SmbSecurity,
        Self::SmbOther,
        Self::DriveElevated,
        Self::ToolDriveNotReady,
        Self::ToolRuntimeMissing,
        Self::ToolEntryMissing,
        Self::ToolStartFailed,
        Self::ToolFailed,
        Self::P2pUnreachable,
        Self::P2pDeclined,
        Self::P2pTimeout,
        Self::P2pNotReceiving,
        Self::P2pNoSpace,
        Self::P2pHashMismatch,
        Self::P2pInterrupted,
        Self::P2pFileChanged,
        Self::P2pFileRead,
        Self::P2pPortBusy,
        Self::P2pOldVersion,
        Self::P2pBusy,
        Self::InboxNotReady,
        Self::InboxWrite,
        Self::InboxHashMismatch,
        Self::FileGone,
        Self::UpdateDownload,
        Self::UpdateDiskFull,
        Self::UpdateSignature,
        Self::UpdateInstall,
        Self::UpdateRequired,
        Self::NameTaken,
        Self::RenameCancelled,
        Self::RenameElevationBlocked,
        Self::RenameDomainJoined,
        Self::RenameFailed,
        Self::RenameHelperMissing,
    ];

    pub fn code(&self) -> &'static str {
        match self {
            Self::NotInvite => "NOT_INVITE",
            Self::InviteExpired => "INVITE_EXPIRED",
            Self::InviteInvalid => "INVITE_INVALID",
            Self::EmailTaken => "EMAIL_TAKEN",
            Self::WeakPassword => "WEAK_PASSWORD",
            Self::NoNetwork => "NO_NETWORK",
            Self::ServerError => "SERVER_ERROR",
            Self::NetbirdNotInstalled => "NETBIRD_NOT_INSTALLED",
            Self::NetbirdCliFailed => "NETBIRD_CLI_FAILED",
            Self::LoginTimeout => "LOGIN_TIMEOUT",
            Self::LoginFailed => "LOGIN_FAILED",
            Self::AccountBlocked => "ACCOUNT_BLOCKED",
            Self::OnboardUnreachable => "ONBOARD_UNREACHABLE",
            Self::ApproveNotFound => "APPROVE_NOT_FOUND",
            Self::ApproveNotPending => "APPROVE_NOT_PENDING",
            Self::ApprovedStillPending => "APPROVED_STILL_PENDING",
            Self::UpstreamUnavailable => "UPSTREAM_UNAVAILABLE",
            Self::Busy => "BUSY",
            Self::InvalidKey => "INVALID_KEY",
            Self::AdminResetForbidden => "ADMIN_RESET_FORBIDDEN",
            Self::NotLocalUser => "NOT_LOCAL_USER",
            Self::NoRecoveryKey => "NO_RECOVERY_KEY",
            Self::SmbUnreachable => "SMB_UNREACHABLE",
            Self::SmbAuth => "SMB_AUTH",
            Self::DriveLetterTaken => "DRIVE_LETTER_TAKEN",
            Self::SmbConflict => "SMB_CONFLICT",
            Self::DriveInUse => "DRIVE_IN_USE",
            Self::SmbDenied => "SMB_DENIED",
            Self::SmbSecurity => "SMB_SECURITY",
            Self::SmbOther => "SMB_OTHER",
            Self::DriveElevated => "DRIVE_ELEVATED",
            Self::ToolDriveNotReady => "TOOL_DRIVE_NOT_READY",
            Self::ToolRuntimeMissing => "TOOL_RUNTIME_MISSING",
            Self::ToolEntryMissing => "TOOL_ENTRY_MISSING",
            Self::ToolStartFailed => "TOOL_START_FAILED",
            Self::ToolFailed => "TOOL_FAILED",
            Self::P2pUnreachable => "P2P_UNREACHABLE",
            Self::P2pDeclined => "P2P_DECLINED",
            Self::P2pTimeout => "P2P_TIMEOUT",
            Self::P2pNotReceiving => "P2P_NOT_RECEIVING",
            Self::P2pNoSpace => "P2P_NO_SPACE",
            Self::P2pHashMismatch => "P2P_HASH_MISMATCH",
            Self::P2pInterrupted => "P2P_INTERRUPTED",
            Self::P2pFileChanged => "P2P_FILE_CHANGED",
            Self::P2pFileRead => "P2P_FILE_READ",
            Self::P2pPortBusy => "P2P_PORT_BUSY",
            Self::P2pOldVersion => "P2P_OLD_VERSION",
            Self::P2pBusy => "P2P_BUSY",
            Self::InboxNotReady => "INBOX_NOT_READY",
            Self::InboxWrite => "INBOX_WRITE",
            Self::InboxHashMismatch => "INBOX_HASH_MISMATCH",
            Self::FileGone => "FILE_GONE",
            Self::UpdateDownload => "UPDATE_DOWNLOAD",
            Self::UpdateDiskFull => "UPDATE_DISK_FULL",
            Self::UpdateSignature => "UPDATE_SIGNATURE",
            Self::UpdateInstall => "UPDATE_INSTALL",
            Self::UpdateRequired => "UPDATE_REQUIRED",
            Self::NameTaken => "NAME_TAKEN",
            Self::RenameCancelled => "RENAME_CANCELLED",
            Self::RenameElevationBlocked => "RENAME_ELEVATION_BLOCKED",
            Self::RenameDomainJoined => "RENAME_DOMAIN_JOINED",
            Self::RenameFailed => "RENAME_FAILED",
            Self::RenameHelperMissing => "RENAME_HELPER_MISSING",
            Self::UnknownPeer => "UNKNOWN_PEER",
        }
    }

    pub fn from_reqwest(e: &reqwest::Error) -> Self {
        if e.is_connect() || e.is_timeout() || e.is_request() { Self::NoNetwork } else { Self::ServerError }
    }
}

impl Serialize for LauncherError {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut st = s.serialize_struct("LauncherError", 1)?;
        st.serialize_field("code", self.code())?;
        st.end()
    }
}

// Read back from the transfer state files, which store the code the UI saw.
impl<'de> serde::Deserialize<'de> for LauncherError {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        struct Wire {
            code: String,
        }
        let w = Wire::deserialize(d)?;
        Self::ALL
            .into_iter()
            .find(|e| e.code() == w.code)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown error code {}", w.code)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_display_and_serialize() {
        for e in LauncherError::ALL {
            assert_eq!(e.to_string(), e.code());
            let json = serde_json::to_string(&e).unwrap();
            assert_eq!(json, format!("{{\"code\":\"{}\"}}", e.code()));
            assert_eq!(serde_json::from_str::<LauncherError>(&json).unwrap(), e);
        }
    }
}
