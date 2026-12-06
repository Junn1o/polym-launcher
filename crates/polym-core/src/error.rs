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
}

impl LauncherError {
    pub const ALL: [LauncherError; 18] = [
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
        }
    }

    pub fn from_reqwest(e: &reqwest::Error) -> Self {
        if e.is_connect() || e.is_timeout() || e.is_request() {
            Self::NoNetwork
        } else {
            Self::ServerError
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_match_display_and_serialize() {
        for e in LauncherError::ALL {
            assert_eq!(e.to_string(), e.code());
            assert_eq!(serde_json::to_string(&e).unwrap(), format!("{{\"code\":\"{}\"}}", e.code()));
        }
    }
}
