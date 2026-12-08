#![allow(dead_code)]

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use polym_core::error::LauncherError;
use polym_core::features::FeatureSource;
use polym_core::flow::state::Snapshot;
use polym_core::flow::supervisor::{Command, Deps, Handle};
use polym_core::invite::client::{Invite, Invites};
use polym_core::netbird::status::{NetbirdStatus, parse_status};
use polym_core::netbird::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use polym_core::onboard::{Idp, Onboard, PendingAccount};
use polym_core::private::Private;
use polym_core::recovery::{AccountInfo, MachineStore, RecoveryEntries};
use polym_core::secret::{InviteToken, Secret};
use polym_core::site::Site;
use tokio::sync::{mpsc, oneshot, watch};

pub fn secret(s: &str) -> Secret {
    Secret::new(s.to_string())
}

pub fn status(name: &str) -> NetbirdStatus {
    let raw = std::fs::read_to_string(format!(
        "{}/tests/fixtures/status-0.84.1-{name}.json",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    parse_status(&raw).unwrap()
}

pub struct UpPlan {
    pub login_url: Option<String>,
    pub after: Duration,
    pub exit: UpExit,
    pub output: String,
    pub then_status: NetbirdStatus,
}

impl UpPlan {
    pub fn connects() -> Self {
        Self {
            login_url: Some("https://vpn.junnio.online/oauth2/auth?x=1".into()),
            after: Duration::from_secs(10),
            exit: UpExit::Ok,
            output: String::new(),
            then_status: status("connected"),
        }
    }

    pub fn fails(output: &str, then: &str) -> Self {
        Self {
            login_url: None,
            after: Duration::from_secs(10),
            exit: UpExit::Failed(Some(1)),
            output: output.into(),
            then_status: status(then),
        }
    }

    pub fn pending() -> Self {
        Self::fails("Error: rpc error: code = PermissionDenied desc = user is pending approval", "needslogin")
    }
}

pub struct FakeCli {
    pub installed: AtomicBool,
    pub status: Arc<Mutex<NetbirdStatus>>,
    pub plans: Mutex<VecDeque<UpPlan>>,
    pub up_calls: AtomicUsize,
    pub down_calls: AtomicUsize,
    pub status_error: Mutex<Option<LauncherError>>,
}

impl FakeCli {
    pub fn new(initial: &str) -> Arc<Self> {
        Arc::new(Self {
            installed: AtomicBool::new(true),
            status: Arc::new(Mutex::new(status(initial))),
            plans: Mutex::new(VecDeque::new()),
            up_calls: AtomicUsize::new(0),
            down_calls: AtomicUsize::new(0),
            status_error: Mutex::new(None),
        })
    }

    pub fn plan(&self, p: UpPlan) {
        self.plans.lock().unwrap().push_back(p);
    }

    pub fn set_status(&self, name: &str) {
        *self.status.lock().unwrap() = status(name);
    }

    pub fn ups(&self) -> usize {
        self.up_calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl NetbirdCli for FakeCli {
    fn locate(&self) -> Option<PathBuf> {
        self.installed.load(Ordering::SeqCst).then(|| PathBuf::from("netbird"))
    }

    async fn status(&self) -> Result<NetbirdStatus, LauncherError> {
        if let Some(e) = *self.status_error.lock().unwrap() {
            return Err(e);
        }
        Ok(self.status.lock().unwrap().clone())
    }

    async fn up(&self, management_url: &str) -> Result<UpRun, LauncherError> {
        assert_eq!(management_url, "https://vpn.junnio.online:443");
        self.up_calls.fetch_add(1, Ordering::SeqCst);
        let plan = self.plans.lock().unwrap().pop_front();
        let (tx, rx) = mpsc::channel(8);
        let (kill_tx, kill_rx) = oneshot::channel::<()>();
        let shared = Arc::clone(&self.status);
        tokio::spawn(async move {
            let Some(plan) = plan else {
                let _ = kill_rx.await;
                let _ = tx
                    .send(UpEvent::Exited(UpOutcome {
                        login_url: None,
                        exit: UpExit::Killed,
                        output_tail: String::new(),
                    }))
                    .await;
                return;
            };
            if let Some(url) = &plan.login_url {
                let _ = tx.send(UpEvent::LoginUrl(url.clone())).await;
            }
            tokio::select! {
                _ = tokio::time::sleep(plan.after) => {
                    *shared.lock().unwrap() = plan.then_status.clone();
                    let _ = tx.send(UpEvent::Exited(UpOutcome {
                        login_url: plan.login_url.clone(), exit: plan.exit.clone(), output_tail: plan.output.clone(),
                    })).await;
                }
                _ = kill_rx => {
                    let _ = tx.send(UpEvent::Exited(UpOutcome {
                        login_url: None, exit: UpExit::Killed, output_tail: String::new(),
                    })).await;
                }
            }
        });
        Ok(UpRun { events: rx, kill: kill_tx })
    }

    async fn down(&self) -> Result<(), LauncherError> {
        self.down_calls.fetch_add(1, Ordering::SeqCst);
        self.status.lock().unwrap().management_url = "https://vpn.junnio.online:443".into();
        Ok(())
    }

    async fn version(&self) -> Option<String> {
        Some("0.84.1".into())
    }
}

pub struct FakeOnboard {
    pub list: Mutex<Result<Vec<PendingAccount>, LauncherError>>,
    pub approve_result: Mutex<Result<(), LauncherError>>,
    pub pending_calls: AtomicUsize,
    pub approve_calls: AtomicUsize,
    pub reset_result: Mutex<Result<(), LauncherError>>,
    pub reset_delay: Mutex<Duration>,
    pub reset_calls: Mutex<Vec<ResetCall>>,
}

impl FakeOnboard {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            list: Mutex::new(Ok(vec![])),
            approve_result: Mutex::new(Ok(())),
            pending_calls: AtomicUsize::new(0),
            approve_calls: AtomicUsize::new(0),
            reset_result: Mutex::new(Ok(())),
            reset_delay: Mutex::new(Duration::ZERO),
            reset_calls: Mutex::new(Vec::new()),
        })
    }

    pub fn with_one() -> Arc<Self> {
        let o = Self::new();
        *o.list.lock().unwrap() = Ok(vec![account("u1", "a@gmail.com")]);
        o
    }
}

pub fn account(id: &str, email: &str) -> PendingAccount {
    PendingAccount {
        id: id.into(),
        name: "A".into(),
        email: email.into(),
        idp: Idp::Google,
        registered_at_estimate: "2026-12-06T06:30:54Z".into(),
    }
}

#[async_trait]
impl Onboard for FakeOnboard {
    async fn pending(&self) -> Result<Vec<PendingAccount>, LauncherError> {
        self.pending_calls.fetch_add(1, Ordering::SeqCst);
        self.list.lock().unwrap().clone()
    }

    async fn approve(&self, _user_id: &str) -> Result<(), LauncherError> {
        self.approve_calls.fetch_add(1, Ordering::SeqCst);
        *self.approve_result.lock().unwrap()
    }

    async fn password_reset(
        &self,
        email: &str,
        device_id: &str,
        recovery_key: &Secret,
        new_password: &Secret,
    ) -> Result<(), LauncherError> {
        self.reset_calls.lock().unwrap().push(ResetCall {
            email: email.into(),
            device_id: device_id.into(),
            key: recovery_key.expose().into(),
            password: new_password.expose().into(),
        });
        let delay = *self.reset_delay.lock().unwrap();
        tokio::time::sleep(delay).await;
        *self.reset_result.lock().unwrap()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetCall {
    pub email: String,
    pub device_id: String,
    pub key: String,
    pub password: String,
}

pub struct FakeInvites {
    pub lookup_result: Mutex<Result<Invite, LauncherError>>,
    pub accept_result: Mutex<Result<(), LauncherError>>,
    pub accept_delay: Mutex<Duration>,
    pub lookup_calls: AtomicUsize,
    pub accept_calls: AtomicUsize,
    pub last_password: Mutex<String>,
}

impl FakeInvites {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            lookup_result: Mutex::new(Ok(Invite {
                email: "an@cty.vn".into(),
                name: "Nguyễn An".into(),
                invited_by: "Admin".into(),
                expires_at: "2099-01-01T00:00:00Z".into(),
            })),
            accept_result: Mutex::new(Ok(())),
            accept_delay: Mutex::new(Duration::ZERO),
            lookup_calls: AtomicUsize::new(0),
            accept_calls: AtomicUsize::new(0),
            last_password: Mutex::new(String::new()),
        })
    }
}

#[async_trait]
impl Invites for FakeInvites {
    async fn lookup(&self, _token: &InviteToken) -> Result<Invite, LauncherError> {
        self.lookup_calls.fetch_add(1, Ordering::SeqCst);
        self.lookup_result.lock().unwrap().clone()
    }

    async fn accept(&self, _token: &InviteToken, password: &Secret) -> Result<(), LauncherError> {
        self.accept_calls.fetch_add(1, Ordering::SeqCst);
        *self.last_password.lock().unwrap() = password.expose().to_string();
        let delay = *self.accept_delay.lock().unwrap();
        tokio::time::sleep(delay).await;
        *self.accept_result.lock().unwrap()
    }
}

pub fn invite_link() -> String {
    format!("https://vpn.junnio.online/invite?token=nbi_{}", "Zq7".repeat(12))
}

pub const DEVICE: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";

pub fn local_user(email: &str) -> AccountInfo {
    AccountInfo::new(email, "An", Idp::Local, "user")
}

pub struct FakePrivate {
    pub me_result: Mutex<Result<AccountInfo, LauncherError>>,
    pub enroll_result: Mutex<Result<String, LauncherError>>,
    pub enroll_delay: Mutex<Duration>,
    pub reset_result: Mutex<Result<(), LauncherError>>,
    pub me_calls: AtomicUsize,
    pub enroll_calls: Mutex<Vec<String>>,
    pub reset_passwords: Mutex<Vec<String>>,
}

impl FakePrivate {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            me_result: Mutex::new(Ok(local_user("an@cty.vn"))),
            enroll_result: Mutex::new(Ok("K".repeat(43))),
            enroll_delay: Mutex::new(Duration::ZERO),
            reset_result: Mutex::new(Ok(())),
            me_calls: AtomicUsize::new(0),
            enroll_calls: Mutex::new(Vec::new()),
            reset_passwords: Mutex::new(Vec::new()),
        })
    }

    pub fn enrolls(&self) -> usize {
        self.enroll_calls.lock().unwrap().len()
    }
}

#[async_trait]
impl Private for FakePrivate {
    async fn me(&self) -> Result<AccountInfo, LauncherError> {
        self.me_calls.fetch_add(1, Ordering::SeqCst);
        self.me_result.lock().unwrap().clone()
    }

    async fn enroll(&self, device_id: &str) -> Result<Secret, LauncherError> {
        self.enroll_calls.lock().unwrap().push(device_id.into());
        let delay = *self.enroll_delay.lock().unwrap();
        tokio::time::sleep(delay).await;
        self.enroll_result.lock().unwrap().clone().map(Secret::new)
    }

    async fn password_reset(&self, new_password: &Secret) -> Result<(), LauncherError> {
        self.reset_passwords.lock().unwrap().push(new_password.expose().into());
        *self.reset_result.lock().unwrap()
    }
}

pub struct FakeStore {
    pub json: Mutex<String>,
    pub broken: AtomicBool,
    pub last: Mutex<Option<AccountInfo>>,
}

impl FakeStore {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            json: Mutex::new(String::new()),
            broken: AtomicBool::new(false),
            last: Mutex::new(None),
        })
    }

    pub fn with_keys(emails: &[&str]) -> Arc<Self> {
        let s = Self::new();
        let mut e = RecoveryEntries::default();
        for email in emails {
            e.put(email, Secret::new(format!("key-of-{email}")));
        }
        *s.json.lock().unwrap() = e.to_json();
        s
    }

    pub fn emails(&self) -> Vec<String> {
        RecoveryEntries::from_json(&self.json.lock().unwrap()).emails()
    }

    pub fn key(&self, email: &str) -> Option<String> {
        RecoveryEntries::from_json(&self.json.lock().unwrap()).get(email).map(|k| k.expose().to_string())
    }
}

impl MachineStore for FakeStore {
    fn device_id(&self) -> String {
        DEVICE.into()
    }

    fn entries(&self) -> Result<RecoveryEntries, LauncherError> {
        if self.broken.load(Ordering::SeqCst) {
            return Err(LauncherError::NoRecoveryKey);
        }
        Ok(RecoveryEntries::from_json(&self.json.lock().unwrap()))
    }

    fn save_entries(&self, entries: &RecoveryEntries) -> Result<(), LauncherError> {
        if self.broken.load(Ordering::SeqCst) {
            return Err(LauncherError::NoRecoveryKey);
        }
        *self.json.lock().unwrap() = entries.to_json();
        Ok(())
    }

    fn last_account(&self) -> Option<AccountInfo> {
        self.last.lock().unwrap().clone()
    }

    fn set_last_account(&self, account: &AccountInfo) {
        *self.last.lock().unwrap() = Some(account.clone());
    }
}

pub struct Flag(pub bool);

impl FeatureSource for Flag {
    fn approve_pending(&self) -> bool {
        self.0
    }
}

pub struct Harness {
    pub cli: Arc<FakeCli>,
    pub onboard: Arc<FakeOnboard>,
    pub invites: Arc<FakeInvites>,
    pub private: Arc<FakePrivate>,
    pub store: Arc<FakeStore>,
    pub handle: Handle,
    pub rx: watch::Receiver<Snapshot>,
}

pub fn start(cli: Arc<FakeCli>, onboard: Arc<FakeOnboard>) -> Harness {
    start_with(cli, onboard, true)
}

pub fn start_with(cli: Arc<FakeCli>, onboard: Arc<FakeOnboard>, approve_menu: bool) -> Harness {
    start_full(cli, onboard, FakePrivate::new(), FakeStore::new(), approve_menu)
}

pub fn start_full(
    cli: Arc<FakeCli>,
    onboard: Arc<FakeOnboard>,
    private: Arc<FakePrivate>,
    store: Arc<FakeStore>,
    approve_menu: bool,
) -> Harness {
    let invites = FakeInvites::new();
    let handle = Handle::start(Deps {
        site: Site::new("vpn.junnio.online"),
        cli: Arc::clone(&cli) as _,
        onboard: Arc::clone(&onboard) as _,
        invites: Arc::clone(&invites) as _,
        features: Arc::new(Flag(approve_menu)),
        private: Arc::clone(&private) as _,
        store: Arc::clone(&store) as _,
    });
    let rx = handle.subscribe();
    Harness { cli, onboard, invites, private, store, handle, rx }
}

impl Harness {
    pub fn send(&self, c: Command) {
        self.handle.send(c);
    }

    pub fn now(&self) -> Snapshot {
        self.rx.borrow().clone()
    }

    // Advances paused time in small steps until the predicate holds, or panics after `limit`.
    pub async fn wait_for(&mut self, limit: Duration, f: impl Fn(&Snapshot) -> bool) -> Snapshot {
        let step = Duration::from_millis(100);
        let mut waited = Duration::ZERO;
        loop {
            tokio::task::yield_now().await;
            let s = self.now();
            if f(&s) {
                return s;
            }
            if waited >= limit {
                panic!("hết thời gian chờ, trạng thái hiện tại: {s:?}");
            }
            tokio::time::sleep(step).await;
            waited += step;
        }
    }

    pub async fn wait_state(&mut self, limit: Duration, state: &str) -> Snapshot {
        self.wait_for(limit, |s| s.state == state).await
    }
}
