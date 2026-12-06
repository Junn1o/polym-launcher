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
use polym_core::flow::supervisor::{self, Command, Deps};
use polym_core::netbird::status::{NetbirdStatus, parse_status};
use polym_core::netbird::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use polym_core::onboard::{Idp, Onboard, PendingAccount};
use polym_core::site::Site;
use tokio::sync::{mpsc, oneshot, watch};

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
}

impl FakeCli {
    pub fn new(initial: &str) -> Arc<Self> {
        Arc::new(Self {
            installed: AtomicBool::new(true),
            status: Arc::new(Mutex::new(status(initial))),
            plans: Mutex::new(VecDeque::new()),
            up_calls: AtomicUsize::new(0),
            down_calls: AtomicUsize::new(0),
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
}

impl FakeOnboard {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            list: Mutex::new(Ok(vec![])),
            approve_result: Mutex::new(Ok(())),
            pending_calls: AtomicUsize::new(0),
            approve_calls: AtomicUsize::new(0),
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
    pub tx: mpsc::UnboundedSender<Command>,
    pub rx: watch::Receiver<Snapshot>,
    pub deps: Deps,
}

pub fn deps(cli: &Arc<FakeCli>, onboard: &Arc<FakeOnboard>, approve_menu: bool) -> Deps {
    Deps {
        site: Site::new("vpn.junnio.online"),
        cli: Arc::clone(cli) as _,
        onboard: Arc::clone(onboard) as _,
        features: Arc::new(Flag(approve_menu)),
    }
}

pub fn start(cli: Arc<FakeCli>, onboard: Arc<FakeOnboard>) -> Harness {
    start_with(cli, onboard, true)
}

pub fn start_with(cli: Arc<FakeCli>, onboard: Arc<FakeOnboard>, approve_menu: bool) -> Harness {
    let deps = deps(&cli, &onboard, approve_menu);
    let (tx, rx) = supervisor::spawn(deps.clone());
    Harness { cli, onboard, tx, rx, deps }
}

impl Harness {
    pub fn send(&self, c: Command) {
        self.tx.send(c).unwrap();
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
