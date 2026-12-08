mod support;

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::flow::state::Notice;
use polym_core::flow::supervisor::Command;
use polym_core::onboard::Idp;
use polym_core::recovery::{AccountInfo, BlockedReason, MachineStore, ResetMode};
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
    h.send(Command::Retry);
    h.wait_state(S * 3, "Welcome").await;
    h.cli.set_status("connected");
    h.send(Command::Retry);
    h.wait_state(S * 3, "Connected").await;
    idle(S * 10).await;
    assert_eq!(h.private.enrolls(), 1);
    assert_eq!(h.store.emails(), ["an@cty.vn"]);
}

// ---------- US1: forgotten password, not connected ----------

const NEW_PW: &str = "Moi-Mat-Khau 1";

fn offline(store: Arc<FakeStore>) -> Harness {
    start_full(FakeCli::new("idle"), FakeOnboard::new(), FakePrivate::new(), store, true)
}

async fn reset(h: &Harness, email: Option<&str>, pw: &str) -> Result<(), LauncherError> {
    h.handle.password_reset(email.map(str::to_string), secret(pw), secret(pw)).await
}

#[tokio::test(start_paused = true)]
async fn reset_opens_from_welcome_and_cancels_back() {
    let mut h = offline(FakeStore::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::ResetOpen);
    h.wait_state(S, "Reset").await;
    h.send(Command::ResetCancel);
    h.wait_state(S, "Welcome").await;
}

#[tokio::test(start_paused = true)]
async fn reset_from_logging_in_cancels_the_pending_login() {
    let mut h = offline(FakeStore::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    h.send(Command::ResetOpen);
    h.wait_state(S, "Reset").await;
    idle(S * 5).await;
    assert_eq!(h.now().state, "Reset", "lần đăng nhập bị huỷ không được kéo màn đi chỗ khác");
    assert_eq!(h.cli.ups(), 1);
}

#[tokio::test(start_paused = true)]
async fn reset_from_login_failed_error() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("", "loginfailed"));
    let mut h = start_full(cli, FakeOnboard::new(), FakePrivate::new(), FakeStore::new(), true);
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Error").await;
    h.send(Command::ResetOpen);
    h.wait_state(S, "Reset").await;
}

#[tokio::test(start_paused = true)]
async fn reset_open_is_ignored_while_connected() {
    let mut h = connected(FakePrivate::new(), FakeStore::new());
    h.wait_state(S, "Connected").await;
    h.send(Command::ResetOpen);
    idle(S).await;
    assert_eq!(h.now().state, "Connected");
}

#[tokio::test(start_paused = true)]
async fn options_list_accounts_with_keys() {
    let mut h = offline(FakeStore::with_keys(&["an@cty.vn", "binh@cty.vn"]));
    h.wait_state(S, "Welcome").await;
    let o = h.handle.reset_options();
    assert_eq!(o.mode, ResetMode::Key);
    assert_eq!(o.accounts, ["an@cty.vn", "binh@cty.vn"]);

    let mut h = offline(FakeStore::new());
    h.wait_state(S, "Welcome").await;
    assert_eq!(h.handle.reset_options().mode, ResetMode::None);

    let store = FakeStore::with_keys(&["an@cty.vn"]);
    store.broken.store(true, Ordering::SeqCst);
    let mut h = offline(store);
    h.wait_state(S, "Welcome").await;
    let o = h.handle.reset_options();
    assert_eq!(o.mode, ResetMode::None);
    assert!(o.accounts.is_empty());
}

#[tokio::test(start_paused = true)]
async fn key_reset_sends_chosen_account_then_logs_in_again() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::connects());
    let mut h = start_full(
        cli,
        FakeOnboard::new(),
        FakePrivate::new(),
        FakeStore::with_keys(&["an@cty.vn", "binh@cty.vn"]),
        true,
    );
    h.wait_state(S, "Welcome").await;
    h.send(Command::ResetOpen);
    h.wait_state(S, "Reset").await;
    reset(&h, Some("binh@cty.vn"), NEW_PW).await.unwrap();
    assert_eq!(
        *h.onboard.reset_calls.lock().unwrap(),
        [ResetCall {
            email: "binh@cty.vn".into(),
            device_id: DEVICE.into(),
            key: "key-of-binh@cty.vn".into(),
            password: NEW_PW.into(),
        }]
    );
    assert_eq!(h.now().state, "Reset", "màn giữ nguyên 2 s để hiện \"Đã đổi mật khẩu\"");
    let s = h.wait_for(4 * S, |s| s.state == "LoggingIn" && s.login_url.is_some()).await;
    assert_eq!(s.notice, Some(Notice::PasswordChanged));
    assert_eq!(s.email.as_deref(), Some("binh@cty.vn"));
    assert_eq!(h.cli.ups(), 1);
}

#[tokio::test(start_paused = true)]
async fn single_account_needs_no_email() {
    let mut h = offline(FakeStore::with_keys(&["an@cty.vn"]));
    h.wait_state(S, "Welcome").await;
    reset(&h, None, NEW_PW).await.unwrap();
    assert_eq!(h.onboard.reset_calls.lock().unwrap()[0].email, "an@cty.vn");
}

#[tokio::test(start_paused = true)]
async fn up_that_connects_without_browser_goes_home() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan { login_url: None, ..UpPlan::connects() });
    let mut h =
        start_full(cli, FakeOnboard::new(), FakePrivate::new(), FakeStore::with_keys(&["an@cty.vn"]), true);
    h.wait_state(S, "Welcome").await;
    reset(&h, None, NEW_PW).await.unwrap();
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn weak_password_is_refused_before_sending() {
    let mut h = offline(FakeStore::with_keys(&["an@cty.vn"]));
    h.wait_state(S, "Welcome").await;
    assert_eq!(reset(&h, None, "yeu").await.unwrap_err(), LauncherError::WeakPassword);
    let mismatch = h.handle.password_reset(None, secret(NEW_PW), secret("Khac-Han 2")).await;
    assert_eq!(mismatch.unwrap_err(), LauncherError::WeakPassword);
    assert!(h.onboard.reset_calls.lock().unwrap().is_empty());
}

#[tokio::test(start_paused = true)]
async fn second_reset_while_first_runs_is_busy() {
    let h = offline(FakeStore::with_keys(&["an@cty.vn"]));
    *h.onboard.reset_delay.lock().unwrap() = Duration::from_secs(5);
    let first = reset(&h, None, NEW_PW);
    let second = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        reset(&h, None, NEW_PW).await
    };
    let (a, b) = tokio::join!(first, second);
    a.unwrap();
    assert_eq!(b.unwrap_err(), LauncherError::Busy);
    assert_eq!(h.onboard.reset_calls.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn invalid_key_is_dropped_from_the_store() {
    let mut h = offline(FakeStore::with_keys(&["an@cty.vn", "binh@cty.vn"]));
    h.wait_state(S, "Welcome").await;
    *h.onboard.reset_result.lock().unwrap() = Err(LauncherError::InvalidKey);
    assert_eq!(reset(&h, Some("an@cty.vn"), NEW_PW).await.unwrap_err(), LauncherError::InvalidKey);
    assert_eq!(h.store.emails(), ["binh@cty.vn"]);
    assert_eq!(h.cli.ups(), 0);
}

#[tokio::test(start_paused = true)]
async fn busy_server_or_no_network_keeps_the_key() {
    for err in [LauncherError::UpstreamUnavailable, LauncherError::NoNetwork] {
        let mut h = offline(FakeStore::with_keys(&["an@cty.vn"]));
        h.wait_state(S, "Welcome").await;
        *h.onboard.reset_result.lock().unwrap() = Err(err);
        assert_eq!(reset(&h, None, NEW_PW).await.unwrap_err(), err);
        assert_eq!(h.store.emails(), ["an@cty.vn"]);
    }
}

#[tokio::test(start_paused = true)]
async fn no_key_means_no_recovery_key() {
    let mut h = offline(FakeStore::new());
    h.wait_state(S, "Welcome").await;
    assert_eq!(reset(&h, None, NEW_PW).await.unwrap_err(), LauncherError::NoRecoveryKey);
    assert!(h.onboard.reset_calls.lock().unwrap().is_empty());
}

// ---------- US3: change while connected ----------

async fn connected_with_account(private: Arc<FakePrivate>, store: Arc<FakeStore>) -> Harness {
    let mut h = connected(private, store);
    h.wait_for(S, |s| s.account.is_some()).await;
    settle(&mut h).await;
    h
}

#[tokio::test(start_paused = true)]
async fn connected_local_user_gets_online_mode() {
    let h = connected_with_account(FakePrivate::new(), FakeStore::new()).await;
    let o = h.handle.reset_options();
    assert_eq!(o.mode, ResetMode::Online);
    assert!(o.accounts.is_empty());
}

#[tokio::test(start_paused = true)]
async fn online_reset_uses_private_gateway_then_reconnects() {
    let mut h = connected_with_account(FakePrivate::new(), FakeStore::new()).await;
    let keys_before = h.store.emails();
    reset(&h, None, NEW_PW).await.unwrap();
    assert_eq!(*h.private.reset_passwords.lock().unwrap(), [NEW_PW.to_string()]);
    assert!(h.onboard.reset_calls.lock().unwrap().is_empty());
    assert_eq!(h.store.emails(), keys_before);
    h.cli.set_status("needslogin");
    h.cli.plan(UpPlan::connects());
    let s = h.wait_for(4 * S, |s| s.state == "LoggingIn" && s.login_url.is_some()).await;
    assert_eq!(s.notice, Some(Notice::PasswordChanged));
    assert_eq!(s.email.as_deref(), Some("an@cty.vn"));
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 1);
    assert_eq!(h.cli.ups(), 1);
}

#[tokio::test(start_paused = true)]
async fn lost_peer_or_network_falls_back_to_the_key() {
    for err in [LauncherError::UnknownPeer, LauncherError::NoNetwork] {
        let private = FakePrivate::new();
        let h = connected_with_account(Arc::clone(&private), FakeStore::new()).await;
        assert_eq!(h.store.emails(), ["an@cty.vn"], "khoá đã được đăng ký khi kết nối");
        *private.reset_result.lock().unwrap() = Err(err);
        reset(&h, None, NEW_PW).await.unwrap();
        let calls = h.onboard.reset_calls.lock().unwrap().clone();
        assert_eq!(calls.len(), 1, "{err:?}");
        assert_eq!(calls[0].email, "an@cty.vn");
        assert_eq!(calls[0].key, "K".repeat(43));
    }
}

#[tokio::test(start_paused = true)]
async fn fallback_without_key_is_no_recovery_key() {
    let private = FakePrivate::new();
    *private.enroll_result.lock().unwrap() = Err(LauncherError::UpstreamUnavailable);
    let h = connected_with_account(Arc::clone(&private), FakeStore::new()).await;
    *private.reset_result.lock().unwrap() = Err(LauncherError::UnknownPeer);
    assert_eq!(reset(&h, None, NEW_PW).await.unwrap_err(), LauncherError::NoRecoveryKey);
}

#[tokio::test(start_paused = true)]
async fn other_online_errors_do_not_fall_back() {
    let private = FakePrivate::new();
    let h = connected_with_account(Arc::clone(&private), FakeStore::new()).await;
    *private.reset_result.lock().unwrap() = Err(LauncherError::WeakPassword);
    assert_eq!(reset(&h, None, NEW_PW).await.unwrap_err(), LauncherError::WeakPassword);
    assert!(h.onboard.reset_calls.lock().unwrap().is_empty());
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 0);
}

// ---------- US4: accounts that cannot reset here ----------

#[tokio::test(start_paused = true)]
async fn offline_without_key_explains_why_from_last_account() {
    for (account, reason) in [
        (AccountInfo::new("a@gmail.com", "A", Idp::Google, "user"), Some(BlockedReason::Google)),
        (AccountInfo::new("admin@cty.vn", "A", Idp::Local, "admin"), Some(BlockedReason::Admin)),
        (AccountInfo::new("owner@cty.vn", "O", Idp::Local, "owner"), Some(BlockedReason::Admin)),
        (local_user("an@cty.vn"), None),
    ] {
        let store = FakeStore::new();
        store.set_last_account(&account);
        let mut h = offline(store);
        h.wait_state(S, "Welcome").await;
        let o = h.handle.reset_options();
        assert_eq!(o.mode, ResetMode::None, "{}", account.email);
        assert_eq!(o.blocked_reason, reason, "{}", account.email);
    }
}

#[tokio::test(start_paused = true)]
async fn connected_blocked_account_gets_no_reset() {
    let private = FakePrivate::new();
    *private.me_result.lock().unwrap() = Ok(AccountInfo::new("a@gmail.com", "A", Idp::Google, "user"));
    let h = connected_with_account(private, FakeStore::new()).await;
    let o = h.handle.reset_options();
    assert_eq!(o.mode, ResetMode::None);
    assert_eq!(o.blocked_reason, Some(BlockedReason::Google));
}

#[tokio::test(start_paused = true)]
async fn server_refusals_keep_the_key_on_both_paths() {
    for err in [LauncherError::AdminResetForbidden, LauncherError::NotLocalUser] {
        let mut h = offline(FakeStore::with_keys(&["an@cty.vn"]));
        h.wait_state(S, "Welcome").await;
        *h.onboard.reset_result.lock().unwrap() = Err(err);
        assert_eq!(reset(&h, Some("an@cty.vn"), NEW_PW).await.unwrap_err(), err);
        assert_eq!(h.store.emails(), ["an@cty.vn"], "{err:?}");

        let private = FakePrivate::new();
        let h = connected_with_account(Arc::clone(&private), FakeStore::with_keys(&["an@cty.vn"])).await;
        *private.reset_result.lock().unwrap() = Err(err);
        assert_eq!(reset(&h, None, NEW_PW).await.unwrap_err(), err);
        assert!(h.onboard.reset_calls.lock().unwrap().is_empty());
        assert_eq!(h.store.emails(), ["an@cty.vn"], "{err:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn connected_watch_does_not_cut_the_done_message_short() {
    // Start the 2 s hold at every second of the 10 s status check period, so one run overlaps a check.
    for offset in 0..10 {
        let h = connected_with_account(FakePrivate::new(), FakeStore::new()).await;
        idle(offset * S).await;
        reset(&h, None, NEW_PW).await.unwrap();
        h.cli.set_status("needslogin");
        for _ in 0..6 {
            idle(S / 4).await;
            let state = h.now().state;
            assert!(state == "Connected" || state == "LoggingIn", "offset {offset}: {state}");
        }
    }
}
