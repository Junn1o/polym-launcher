#![allow(dead_code)]

use std::collections::{HashMap, VecDeque};
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use polym_core::drives::{DriveConfig, DriveKind, DriveOs, LetterState, Letters};
use polym_core::error::LauncherError;
use polym_core::features::FeatureSource;
use polym_core::flow::state::Snapshot;
use polym_core::flow::supervisor::{Command, Deps, Handle};
use polym_core::invite::client::{Invite, Invites};
use polym_core::netbird::status::{NetbirdStatus, parse_status};
use polym_core::netbird::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use polym_core::onboard::{Idp, Onboard, PendingAccount};
use polym_core::private::{Private, SmbCredential};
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
    // Each call takes the front result; the last one repeats.
    pub smb_results: Mutex<VecDeque<Result<(Ipv4Addr, String), LauncherError>>>,
    pub smb_calls: AtomicUsize,
    // None echoes the requested name back, as the gateway does.
    pub rename_error: Mutex<Option<LauncherError>>,
    pub renames: Mutex<Vec<String>>,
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
            smb_results: Mutex::new(VecDeque::from([Ok((SERVER_IP, SMB_PASSWORD.to_string()))])),
            smb_calls: AtomicUsize::new(0),
            rename_error: Mutex::new(None),
            renames: Mutex::new(Vec::new()),
        })
    }

    pub fn smb(&self, results: Vec<Result<(Ipv4Addr, &str), LauncherError>>) {
        *self.smb_results.lock().unwrap() =
            results.into_iter().map(|r| r.map(|(ip, pw)| (ip, pw.to_string()))).collect();
    }

    pub fn smb_calls(&self) -> usize {
        self.smb_calls.load(Ordering::SeqCst)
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

    async fn smb_credential(&self) -> Result<SmbCredential, LauncherError> {
        self.smb_calls.fetch_add(1, Ordering::SeqCst);
        let mut q = self.smb_results.lock().unwrap();
        let r = if q.len() > 1 { q.pop_front().unwrap() } else { q.front().cloned().unwrap() };
        r.map(|(ip, pw)| SmbCredential {
            host: "polym-server.netbird.selfhosted".into(),
            ip,
            user: "polym".into(),
            password: Secret::new(pw),
        })
    }

    async fn rename_peer(&self, name: &str) -> Result<String, LauncherError> {
        self.renames.lock().unwrap().push(name.into());
        match *self.rename_error.lock().unwrap() {
            Some(e) => Err(e),
            None => Ok(name.into()),
        }
    }
}

pub const SERVER_IP: Ipv4Addr = Ipv4Addr::new(100, 89, 253, 110);
pub const OLD_IP: Ipv4Addr = Ipv4Addr::new(100, 89, 1, 1);
pub const SMB_PASSWORD: &str = "Samba-Bí-Mật 77";

// In-memory drive letters. Results can be scripted per letter; every call is recorded in order.
#[derive(Default)]
pub struct FakeDriveOs {
    pub letters: Mutex<HashMap<char, LetterState>>,
    pub map_results: Mutex<HashMap<char, VecDeque<u32>>>,
    pub unmap_results: Mutex<HashMap<char, VecDeque<u32>>>,
    pub unmap_server_result: Mutex<Option<u32>>,
    pub calls: Mutex<Vec<String>>,
    pub passwords: Mutex<Vec<Option<String>>>,
    pub elevated: AtomicBool,
    pub creds: Mutex<HashMap<Ipv4Addr, String>>,
    pub zone: Mutex<Option<Ipv4Addr>>,
    pub labels: Mutex<HashMap<String, String>>,
}

impl FakeDriveOs {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn set(&self, letter: char, state: LetterState) {
        self.letters.lock().unwrap().insert(letter, state);
    }

    pub fn mapped(&self, letter: char, remote: &str) {
        self.set(letter, LetterState::Network { remote: remote.into(), available: true });
    }

    pub fn fail_map(&self, letter: char, codes: &[u32]) {
        self.map_results.lock().unwrap().entry(letter).or_default().extend(codes);
    }

    pub fn fail_unmap(&self, letter: char, codes: &[u32]) {
        self.unmap_results.lock().unwrap().entry(letter).or_default().extend(codes);
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    pub fn count(&self, prefix: &str) -> usize {
        self.calls().iter().filter(|c| c.starts_with(prefix)).count()
    }

    pub fn state(&self, letter: char) -> LetterState {
        self.letters.lock().unwrap().get(&letter).cloned().unwrap_or(LetterState::Free)
    }

    fn log(&self, s: String) {
        self.calls.lock().unwrap().push(s);
    }
}

impl DriveOs for FakeDriveOs {
    fn is_elevated(&self) -> bool {
        self.elevated.load(Ordering::SeqCst)
    }

    fn letter_state(&self, letter: char) -> LetterState {
        self.state(letter)
    }

    fn free_letters(&self) -> Vec<char> {
        ('D'..='Z').filter(|c| self.state(*c) == LetterState::Free).collect()
    }

    fn map(&self, letter: char, unc: &str, user: &str, password: Option<&Secret>) -> Result<(), u32> {
        self.log(format!("map {letter} {unc} {user}"));
        self.passwords.lock().unwrap().push(password.map(|p| p.expose().to_string()));
        if let Some(code) = self.map_results.lock().unwrap().get_mut(&letter).and_then(|q| q.pop_front()) {
            return Err(code);
        }
        self.mapped(letter, unc);
        Ok(())
    }

    fn unmap(&self, letter: char) -> Result<(), u32> {
        self.log(format!("unmap {letter}"));
        if let Some(code) = self.unmap_results.lock().unwrap().get_mut(&letter).and_then(|q| q.pop_front()) {
            return Err(code);
        }
        self.set(letter, LetterState::Free);
        Ok(())
    }

    fn unmap_server(&self, ip: Ipv4Addr) -> Result<(), u32> {
        self.log(format!("unmap_server {ip}"));
        if let Some(code) = *self.unmap_server_result.lock().unwrap() {
            return Err(code);
        }
        let prefix = format!(r"\\{ip}\").to_lowercase();
        let mut letters = self.letters.lock().unwrap();
        for state in letters.values_mut() {
            if matches!(state, LetterState::Network { remote, .. } if remote.to_lowercase().starts_with(&prefix))
            {
                *state = LetterState::Free;
            }
        }
        Ok(())
    }

    fn save_credential(&self, ip: Ipv4Addr, user: &str, password: &Secret) -> Result<(), u32> {
        self.log(format!("save_credential {ip} {user}"));
        self.creds.lock().unwrap().insert(ip, password.expose().to_string());
        Ok(())
    }

    fn delete_credential(&self, ip: Ipv4Addr) -> Result<(), u32> {
        self.log(format!("delete_credential {ip}"));
        self.creds.lock().unwrap().remove(&ip);
        Ok(())
    }

    fn set_zone(&self, ip: Ipv4Addr) -> Result<(), u32> {
        self.log(format!("set_zone {ip}"));
        *self.zone.lock().unwrap() = Some(ip);
        Ok(())
    }

    fn clear_zone(&self) -> Result<(), u32> {
        self.log("clear_zone".into());
        *self.zone.lock().unwrap() = None;
        Ok(())
    }

    fn set_label(&self, ip: Ipv4Addr, share: &str, label: &str) {
        self.log(format!("set_label {ip} {share}"));
        self.labels.lock().unwrap().insert(format!("{ip}#{share}"), label.into());
    }

    fn clear_label(&self, ip: Ipv4Addr, share: &str) {
        self.log(format!("clear_label {ip} {share}"));
        self.labels.lock().unwrap().remove(&format!("{ip}#{share}"));
    }
}

#[derive(Default)]
pub struct FakeConfig {
    pub letters: Mutex<Letters>,
    pub ip: Mutex<Option<Ipv4Addr>>,
}

impl FakeConfig {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn with_ip(ip: Ipv4Addr) -> Arc<Self> {
        let c = Self::new();
        *c.ip.lock().unwrap() = Some(ip);
        c
    }
}

impl DriveConfig for FakeConfig {
    fn letters(&self) -> Letters {
        *self.letters.lock().unwrap()
    }

    fn set_letter(&self, kind: DriveKind, letter: char) {
        self.letters.lock().unwrap().set(kind, letter);
    }

    fn server_ip(&self) -> Option<Ipv4Addr> {
        *self.ip.lock().unwrap()
    }

    fn set_server_ip(&self, ip: Ipv4Addr) {
        *self.ip.lock().unwrap() = Some(ip);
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
    start_deps(cli, onboard, private, store, Arc::new(Flag(approve_menu)))
}

pub fn start_features(
    cli: Arc<FakeCli>,
    onboard: Arc<FakeOnboard>,
    features: Arc<dyn FeatureSource>,
) -> Harness {
    start_deps(cli, onboard, FakePrivate::new(), FakeStore::new(), features)
}

fn start_deps(
    cli: Arc<FakeCli>,
    onboard: Arc<FakeOnboard>,
    private: Arc<FakePrivate>,
    store: Arc<FakeStore>,
    features: Arc<dyn FeatureSource>,
) -> Harness {
    let invites = FakeInvites::new();
    let handle = Handle::start(Deps {
        site: Site::new("vpn.junnio.online"),
        cli: Arc::clone(&cli) as _,
        onboard: Arc::clone(&onboard) as _,
        invites: Arc::clone(&invites) as _,
        features,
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

use polym_core::tools::{LaunchSpec, LogLine, Output, ProcessOs, Running, ToolCache, ToolFs};
use std::sync::Condvar;

#[derive(Default)]
pub struct FakeToolFs {
    pub files: Mutex<HashMap<PathBuf, Result<String, std::io::ErrorKind>>>,
    pub icons: Mutex<HashMap<PathBuf, Vec<u8>>>,
    pub existing: Mutex<Vec<PathBuf>>,
    pub delay: Mutex<Duration>,
    pub reads: AtomicUsize,
}

impl FakeToolFs {
    pub fn with_config(path: &str, text: &str) -> Self {
        let fs = Self::default();
        fs.set(path, text);
        fs
    }

    pub fn set(&self, path: &str, text: &str) {
        self.files.lock().unwrap().insert(PathBuf::from(path), Ok(text.to_string()));
    }

    pub fn fail(&self, path: &str, kind: std::io::ErrorKind) {
        self.files.lock().unwrap().insert(PathBuf::from(path), Err(kind));
    }

    pub fn add(&self, path: &str) {
        self.existing.lock().unwrap().push(PathBuf::from(path));
    }

    pub fn reads(&self) -> usize {
        self.reads.load(Ordering::SeqCst)
    }
}

impl ToolFs for FakeToolFs {
    fn read_config(&self, path: &std::path::Path) -> std::io::Result<String> {
        self.reads.fetch_add(1, Ordering::SeqCst);
        let delay = *self.delay.lock().unwrap();
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        match self.files.lock().unwrap().get(path) {
            Some(Ok(s)) => Ok(s.clone()),
            Some(Err(k)) => Err((*k).into()),
            None => Err(std::io::ErrorKind::NotFound.into()),
        }
    }

    fn exists(&self, path: &std::path::Path) -> bool {
        self.existing.lock().unwrap().iter().any(|p| p == path)
            || self.files.lock().unwrap().contains_key(path)
            || self.icons.lock().unwrap().contains_key(path)
    }

    fn read_icon(&self, path: &std::path::Path, max: u64) -> std::io::Result<Vec<u8>> {
        let bytes = self.icons.lock().unwrap().get(path).cloned().ok_or(std::io::ErrorKind::NotFound)?;
        if bytes.len() as u64 > max {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        Ok(bytes)
    }
}

#[derive(Clone, Default)]
pub struct Behaviour {
    pub exit: i32,
    pub out: Vec<LogLine>,
    pub stderr: Vec<String>,
    pub hang: bool,
    pub spawn_err: Option<u32>,
}

#[derive(Default)]
pub struct FakeProcessOs {
    pub behaviours: Mutex<HashMap<PathBuf, Behaviour>>,
    pub spawned: Mutex<Vec<LaunchSpec>>,
}

impl FakeProcessOs {
    pub fn on(&self, program: &str, b: Behaviour) {
        self.behaviours.lock().unwrap().insert(PathBuf::from(program), b);
    }

    pub fn spawned(&self) -> Vec<LaunchSpec> {
        self.spawned.lock().unwrap().clone()
    }
}

impl ProcessOs for FakeProcessOs {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn Running>, u32> {
        self.spawned.lock().unwrap().push(spec.clone());
        let b = self.behaviours.lock().unwrap().get(&spec.program).cloned().unwrap_or_default();
        if let Some(code) = b.spawn_err {
            return Err(code);
        }
        let output = match &spec.output {
            Output::Piped => {
                let (tx, rx) = mpsc::unbounded_channel();
                for l in &b.out {
                    let _ = tx.send(l.clone());
                }
                // Keep the pipe open while a hanging run is alive, like a real process.
                Some((rx, b.hang.then_some(tx)))
            }
            Output::StderrFile(path) => {
                std::fs::write(path, b.stderr.join("\n")).unwrap();
                None
            }
        };
        let (output, pipe) = match output {
            Some((rx, tx)) => (Some(rx), tx),
            None => (None, None),
        };
        Ok(Box::new(FakeRunning { exit: b.exit, hang: b.hang, output, pipe, stop: Arc::default() }))
    }
}

pub struct FakeRunning {
    exit: i32,
    hang: bool,
    output: Option<mpsc::UnboundedReceiver<LogLine>>,
    pipe: Option<mpsc::UnboundedSender<LogLine>>,
    stop: Arc<(Mutex<bool>, Condvar)>,
}

impl Running for FakeRunning {
    fn take_output(&mut self) -> Option<mpsc::UnboundedReceiver<LogLine>> {
        self.output.take()
    }

    fn wait(&mut self) -> i32 {
        if !self.hang {
            return self.exit;
        }
        let (lock, cv) = &*self.stop;
        let mut stopped = lock.lock().unwrap();
        while !*stopped {
            stopped = cv.wait(stopped).unwrap();
        }
        self.pipe.take();
        1
    }

    fn stopper(&self) -> Box<dyn Fn() + Send + Sync> {
        let stop = Arc::clone(&self.stop);
        Box::new(move || {
            *stop.0.lock().unwrap() = true;
            stop.1.notify_all();
        })
    }
}

#[derive(Default)]
pub struct MemCache {
    pub text: Mutex<Option<String>>,
    pub stores: AtomicUsize,
}

impl MemCache {
    pub fn with(text: &str) -> Self {
        Self { text: Mutex::new(Some(text.to_string())), stores: AtomicUsize::new(0) }
    }

    pub fn get(&self) -> Option<String> {
        self.text.lock().unwrap().clone()
    }

    pub fn stores(&self) -> usize {
        self.stores.load(Ordering::SeqCst)
    }
}

impl ToolCache for MemCache {
    fn load(&self) -> Option<String> {
        self.get()
    }

    fn store(&self, text: &str) -> std::io::Result<()> {
        self.stores.fetch_add(1, Ordering::SeqCst);
        *self.text.lock().unwrap() = Some(text.to_string());
        Ok(())
    }
}

use polym_core::drives::{DriveState, DriveStatus, DrivesSnapshot};
use polym_core::flow::state::AppState;
use polym_core::tools::worker::{ToolsDeps, ToolsHandle};
use polym_core::tools::{FeaturesView, Platform, ToolsView};

pub const VALID: &str = r##"schema = 1

[ui]
title = "Xưởng"

[[category]]
id = "util"
name = "Tiện ích"

[[tool]]
id = "hello"
name = "Hello"
category = "util"
kind = "exe"
entry = "hello/hello.exe"
"##;

pub fn drives(tool: DriveState, tool_letter: char) -> DrivesSnapshot {
    let status = |kind, letter, state| DriveStatus { kind, letter, state, error: None };
    DrivesSnapshot {
        drives: vec![
            status(DriveKind::Share, 'P', DriveState::Connected),
            status(DriveKind::Release, 'R', DriveState::Connected),
            status(DriveKind::Tool, tool_letter, tool),
        ],
        server: None,
        busy: false,
    }
}

pub struct Rig {
    pub fs: Arc<FakeToolFs>,
    pub process: Arc<FakeProcessOs>,
    pub cache: Arc<MemCache>,
    pub features: Arc<Mutex<Vec<FeaturesView>>>,
    pub drives: watch::Sender<DrivesSnapshot>,
    pub net: watch::Sender<Snapshot>,
    pub handle: ToolsHandle,
    pub view: watch::Receiver<ToolsView>,
    pub _dir: tempfile::TempDir,
}

pub struct Opts {
    pub cache: Option<&'static str>,
    pub tool: DriveState,
    pub reload_every: Duration,
    pub read_timeout: Duration,
    pub config_override: Option<PathBuf>,
}

impl Default for Opts {
    fn default() -> Self {
        Self {
            cache: None,
            tool: DriveState::Waiting,
            reload_every: Duration::from_secs(3600),
            read_timeout: Duration::from_millis(300),
            config_override: None,
        }
    }
}

pub fn rig(fs: FakeToolFs, o: Opts) -> Rig {
    let fs = Arc::new(fs);
    let process = Arc::new(FakeProcessOs::default());
    let cache = Arc::new(o.cache.map(MemCache::with).unwrap_or_default());
    let features = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&features);
    let dir = tempfile::tempdir().unwrap();
    let deps = ToolsDeps {
        fs: fs.clone(),
        process: process.clone(),
        cache: cache.clone(),
        on_features: Box::new(move |f| seen.lock().unwrap().push(f)),
        platform: Platform::Windows,
        reload_every: o.reload_every,
        read_timeout: o.read_timeout,
        config_override: o.config_override,
        run_dir: dir.path().to_path_buf(),
    };
    let (drives_tx, drives_rx) = watch::channel(drives(o.tool, 'T'));
    let (net_tx, net_rx) = watch::channel(Snapshot::new(&AppState::Connecting, false, None));
    let handle = ToolsHandle::start(deps, drives_rx, net_rx);
    let view = handle.subscribe();
    Rig { fs, process, cache, features, drives: drives_tx, net: net_tx, handle, view, _dir: dir }
}

pub async fn until(view: &mut watch::Receiver<ToolsView>, pred: impl Fn(&ToolsView) -> bool) -> ToolsView {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            {
                let v = view.borrow_and_update();
                if pred(&v) {
                    return v.clone();
                }
            }
            view.changed().await.unwrap();
        }
    })
    .await
    .expect("view never matched")
}

pub mod transfer;
pub mod update;

// Scripted machine name. `rename` records every call so a test can count the UAC prompts.
pub struct FakeHostOs {
    pub platform: polym_core::rename::Platform,
    pub current: Mutex<String>,
    pub domain_joined: bool,
    pub rename_result: Mutex<Result<(), polym_core::rename::HostFailure>>,
    pub renames: Mutex<Vec<String>>,
}

impl FakeHostOs {
    pub fn windows(current: &str) -> Self {
        Self {
            platform: polym_core::rename::Platform::Windows,
            current: Mutex::new(current.into()),
            domain_joined: false,
            rename_result: Mutex::new(Ok(())),
            renames: Mutex::new(Vec::new()),
        }
    }

    pub fn calls(&self) -> usize {
        self.renames.lock().unwrap().len()
    }
}

#[async_trait]
impl polym_core::rename::HostOs for FakeHostOs {
    fn platform(&self) -> polym_core::rename::Platform {
        self.platform
    }

    fn current(&self) -> Result<String, LauncherError> {
        Ok(self.current.lock().unwrap().clone())
    }

    fn pending(&self) -> Option<String> {
        None
    }

    fn domain_joined(&self) -> bool {
        self.domain_joined
    }

    async fn rename(&self, name: &str) -> Result<(), polym_core::rename::HostFailure> {
        self.renames.lock().unwrap().push(name.into());
        *self.rename_result.lock().unwrap()
    }

    async fn restart(&self) -> Result<(), LauncherError> {
        Ok(())
    }
}
