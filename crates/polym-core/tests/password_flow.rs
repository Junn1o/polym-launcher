mod support;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::onboard::Idp;
use polym_core::recovery::{AccountInfo, MachineStore};
use support::*;

const S: Duration = Duration::from_secs(1);

fn connected(private: Arc<FakePrivate>, store: Arc<FakeStore>) -> Harness {
    start_full(FakeCli::new("connected"), FakeOnboard::new(), private, store, true)
}

async fn idle(d: Duration) {
    let step = Duration::from_millis(100);
    let mut waited = Duration::ZERO;
    while waited < d {
        tokio::task::yield_now().await;
        tokio::time::sleep(step).await;
        waited += step;
    }
}

async fn settle(_h: &mut Harness) {
    idle(S).await;
}

// ---------- US2: enrolment ----------

#[tokio::test(start_paused = true)]
async fn connected_local_user_enrolls_once_and_stores_key() {
    let mut h = connected(FakePrivate::new(), FakeStore::new());
    let s = h.wait_for(S, |s| s.account.is_some()).await;
    assert_eq!(s.state, "Connected");
    let acc = s.account.unwrap();
    assert_eq!(acc.email, "an@cty.vn");
    assert!(acc.can_reset);
    settle(&mut h).await;
    assert_eq!(*h.private.enroll_calls.lock().unwrap(), [DEVICE.to_string()]);
    assert_eq!(h.store.key("an@cty.vn").as_deref(), Some("K".repeat(43).as_str()));
    assert_eq!(h.store.last_account().unwrap().email, "an@cty.vn");
}

#[tokio::test(start_paused = true)]
async fn existing_key_is_not_enrolled_again() {
    let mut h = connected(FakePrivate::new(), FakeStore::with_keys(&["AN@cty.vn"]));
    h.wait_for(S, |s| s.account.is_some()).await;
    settle(&mut h).await;
    assert_eq!(h.private.enrolls(), 0);
    assert_eq!(h.store.key("an@cty.vn").as_deref(), Some("key-of-AN@cty.vn"));
}

#[tokio::test(start_paused = true)]
async fn google_admin_and_owner_never_enroll() {
    for account in [
        AccountInfo::new("a@gmail.com", "A", Idp::Google, "user"),
        AccountInfo::new("admin@cty.vn", "A", Idp::Local, "admin"),
        AccountInfo::new("owner@cty.vn", "O", Idp::Local, "owner"),
    ] {
        let private = FakePrivate::new();
        *private.me_result.lock().unwrap() = Ok(account.clone());
        let mut h = connected(private, FakeStore::new());
        let s = h.wait_for(S, |s| s.account.is_some()).await;
        assert!(!s.account.unwrap().can_reset);
        settle(&mut h).await;
        assert_eq!(h.private.enrolls(), 0, "{}", account.email);
        assert!(h.store.emails().is_empty());
        assert_eq!(h.store.last_account(), Some(account));
    }
}

#[tokio::test(start_paused = true)]
async fn enroll_or_me_failure_keeps_connected() {
    let private = FakePrivate::new();
    *private.enroll_result.lock().unwrap() = Err(LauncherError::UpstreamUnavailable);
    let mut h = connected(private, FakeStore::new());
    h.wait_for(S, |s| s.account.is_some()).await;
    settle(&mut h).await;
    assert_eq!(h.now().state, "Connected");
    assert_eq!(h.now().error, None);
    assert!(h.store.emails().is_empty());

    let private = FakePrivate::new();
    *private.me_result.lock().unwrap() = Err(LauncherError::NoNetwork);
    let mut h = connected(private, FakeStore::new());
    settle(&mut h).await;
    let s = h.now();
    assert_eq!(s.state, "Connected");
    assert_eq!(s.account, None);
    assert_eq!(h.private.enrolls(), 0);
}

#[tokio::test(start_paused = true)]
async fn broken_store_skips_enrolment() {
    let store = FakeStore::new();
    store.broken.store(true, Ordering::SeqCst);
    let mut h = connected(FakePrivate::new(), store);
    h.wait_for(S, |s| s.account.is_some()).await;
    settle(&mut h).await;
    assert_eq!(h.private.enrolls(), 0);
    assert_eq!(h.now().state, "Connected");
}

#[tokio::test(start_paused = true)]
async fn reconnecting_while_enrolling_runs_one_task() {
    let private = FakePrivate::new();
    *private.enroll_delay.lock().unwrap() = Duration::from_secs(5);
    let mut h = connected(private, FakeStore::new());
    h.wait_for(S, |s| s.account.is_some()).await;
    h.cli.set_status("needslogin");
    h.send(polym_core::flow::supervisor::Command::Retry);
    h.wait_state(S * 3, "Welcome").await;
    h.cli.set_status("connected");
    h.send(polym_core::flow::supervisor::Command::Retry);
    h.wait_state(S * 3, "Connected").await;
    idle(S * 10).await;
    assert_eq!(h.private.enrolls(), 1);
    assert_eq!(h.store.emails(), ["an@cty.vn"]);
}
