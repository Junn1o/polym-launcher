use serde::Serialize;

use crate::error::LauncherError;
use crate::recovery::AccountInfo;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Notice {
    SessionExpired,
    LoginIncomplete,
    PasswordChanged,
    Disconnected,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectedInfo {
    pub ip: String,
    pub name: String,
    pub peers_online: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterStep {
    Editing,
    Done(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppState {
    Starting,
    NotInstalled,
    Welcome { notice: Option<Notice> },
    Register(RegisterStep),
    Reset,
    LoggingIn { login_url: Option<String>, email: Option<String>, notice: Option<Notice> },
    Connecting,
    Pending,
    Blocked,
    Connected(ConnectedInfo),
    Error(LauncherError),
}

impl AppState {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Starting => "Starting",
            Self::NotInstalled => "NotInstalled",
            Self::Welcome { .. } => "Welcome",
            Self::Register(_) => "Register",
            Self::Reset => "Reset",
            Self::LoggingIn { .. } => "LoggingIn",
            Self::Connecting => "Connecting",
            Self::Pending => "Pending",
            Self::Blocked => "Blocked",
            Self::Connected(_) => "Connected",
            Self::Error(_) => "Error",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tone {
    Ok,
    Warning,
    Error,
    Neutral,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct StatusBar {
    pub tone: Tone,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ConnectedView {
    pub ip: String,
    pub name: String,
    pub peers_online: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Snapshot {
    pub state: &'static str,
    pub notice: Option<Notice>,
    pub login_url: Option<String>,
    pub email: Option<String>,
    pub connected: Option<ConnectedView>,
    pub error: Option<LauncherError>,
    pub approve_menu: bool,
    pub account: Option<AccountInfo>,
    pub status_bar: StatusBar,
}

impl Snapshot {
    pub fn new(state: &AppState, approve_menu: bool, account: Option<&AccountInfo>) -> Self {
        let mut s = Snapshot {
            state: state.name(),
            notice: None,
            login_url: None,
            email: None,
            connected: None,
            error: None,
            approve_menu,
            account: None,
            status_bar: bar(Tone::Neutral, "Chưa đăng nhập"),
        };
        match state {
            AppState::Starting => s.status_bar = bar(Tone::Warning, "Đang kiểm tra…"),
            AppState::NotInstalled => {
                s.error = Some(LauncherError::NetbirdNotInstalled);
                s.status_bar = bar(Tone::Error, "Có lỗi");
            }
            AppState::Welcome { notice } => {
                s.notice = *notice;
                if *notice == Some(Notice::Disconnected) {
                    s.status_bar = bar(Tone::Neutral, "Đã ngắt kết nối");
                }
            }
            AppState::Register(RegisterStep::Done(email)) => s.email = Some(email.clone()),
            AppState::Register(RegisterStep::Editing) | AppState::Reset => {}
            AppState::LoggingIn { login_url, email, notice } => {
                s.notice = *notice;
                s.login_url = login_url.clone();
                s.email = email.clone();
                s.status_bar = bar(Tone::Warning, "Đang chờ đăng nhập…");
            }
            AppState::Connecting => s.status_bar = bar(Tone::Warning, "Đang kết nối…"),
            AppState::Pending => s.status_bar = bar(Tone::Warning, "Chờ duyệt"),
            AppState::Blocked => {
                s.error = Some(LauncherError::AccountBlocked);
                s.status_bar = bar(Tone::Error, "Tài khoản bị khoá");
            }
            AppState::Connected(c) => {
                s.account = account.cloned();
                s.connected = Some(ConnectedView {
                    ip: c.ip.clone(),
                    name: c.name.clone(),
                    peers_online: c.peers_online,
                });
                // The UI appends the online count from the gateway directory.
                let text = if c.name.is_empty() {
                    "Đã kết nối".to_string()
                } else {
                    format!("Đã kết nối · {}", c.name)
                };
                s.status_bar = StatusBar { tone: Tone::Ok, text };
            }
            AppState::Error(e) => {
                s.error = Some(*e);
                s.status_bar = bar(Tone::Error, "Có lỗi");
            }
        }
        s
    }
}

fn bar(tone: Tone, text: &str) -> StatusBar {
    StatusBar { tone, text: text.to_string() }
}
