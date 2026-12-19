mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::flow::state::{Notice, Tone};
use polym_core::flow::supervisor::{ApproveOrigin, CONNECTED_POLL_INTERVAL, Command};
use support::*;

const S: Duration = Duration::from_secs(1);

#[tokio::test(start_paused = true)]
async fn startup_not_installed() {
    let cli = FakeCli::new("idle");
    cli.installed.store(false, Ordering::SeqCst);
    let mut h = start(cli, FakeOnboard::new());
    let s = h.wait_state(S, "NotInstalled").await;
    assert_eq!(s.error, Some(LauncherError::NetbirdNotInstalled));
    assert_eq!(s.status_bar.tone, Tone::Error);
}

#[tokio::test(start_paused = true)]
async fn startup_idle_goes_to_welcome() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::with_one());
    let s = h.wait_state(S, "Welcome").await;
    assert_eq!(s.notice, None);
    assert_eq!(s.status_bar.tone, Tone::Neutral);
    // Startup must not ask the pending list, or a fresh machine could land on someone else's card.
    assert_eq!(h.onboard.pending_calls.load(Ordering::SeqCst), 0);
}

#[tokio::test(start_paused = true)]
async fn startup_session_expired() {
    let mut h = start(FakeCli::new("sessionexpired"), FakeOnboard::new());
    let s = h.wait_state(S, "Welcome").await;
    assert_eq!(s.notice, Some(Notice::SessionExpired));
}

#[tokio::test(start_paused = true)]
async fn startup_connected() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::new());
    let s = h.wait_state(S, "Connected").await;
    let c = s.connected.unwrap();
    assert_eq!((c.ip.as_str(), c.name.as_str(), c.peers_online), ("100.89.12.34", "may-cua-an", 12));
    assert_eq!(s.status_bar.tone, Tone::Ok);
    assert_eq!(s.status_bar.text, "Đã kết nối · may-cua-an");
}

#[tokio::test(start_paused = true)]
async fn startup_reads_pending_and_blocked_from_management_error() {
    let mut h = start(FakeCli::new("mgmt-error-pending"), FakeOnboard::new());
    let s = h.wait_state(S, "Pending").await;
    assert_eq!(s.status_bar.text, "Chờ duyệt");
    assert_eq!(h.onboard.pending_calls.load(Ordering::SeqCst), 0);

    let mut h = start(FakeCli::new("mgmt-error-blocked"), FakeOnboard::new());
    let s = h.wait_state(S, "Blocked").await;
    assert_eq!(s.error, Some(LauncherError::AccountBlocked));
}

#[tokio::test(start_paused = true)]
async fn startup_with_wrong_management_url_runs_down_then_up() {
    let cli = FakeCli::new("wrong-mgmt-url");
    cli.plan(UpPlan::connects());
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "LoggingIn").await;
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 1);
    assert_eq!(h.cli.ups(), 1);
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn login_flow_shows_url_then_connects() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::connects());
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    let s = h.wait_for(S, |s| s.state == "LoggingIn" && s.login_url.is_some()).await;
    assert_eq!(s.login_url.as_deref(), Some("https://vpn.junnio.online/oauth2/auth?x=1"));
    assert_eq!(s.email, None);
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn login_start_twice_runs_one_up() {
    let cli = FakeCli::new("idle");
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    tokio::time::sleep(S).await;
    assert_eq!(h.cli.ups(), 1);
}

#[tokio::test(start_paused = true)]
async fn poll_sees_connected_while_up_still_runs() {
    let cli = FakeCli::new("idle");
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    h.cli.set_status("connecting");
    h.wait_state(3 * S, "Connecting").await;
    h.cli.set_status("connected");
    h.wait_state(3 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn pending_from_up_output() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Pending").await;
}

#[tokio::test(start_paused = true)]
async fn blocked_from_up_output() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("Error: user is blocked", "needslogin"));
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Blocked").await;
}

#[tokio::test(start_paused = true)]
async fn ambiguous_with_pending_list_goes_to_pending() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("Error: login failed", "needslogin"));
    let mut h = start(cli, FakeOnboard::with_one());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Pending").await;
    assert_eq!(h.onboard.pending_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn ambiguous_with_empty_list_goes_back_to_welcome() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("Error: login failed", "needslogin"));
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    let s = h.wait_for(20 * S, |s| s.state == "Welcome" && s.notice.is_some()).await;
    assert_eq!(s.notice, Some(Notice::LoginIncomplete));
}

#[tokio::test(start_paused = true)]
async fn ambiguous_with_onboard_error() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("Error: login failed", "needslogin"));
    let onboard = FakeOnboard::new();
    *onboard.list.lock().unwrap() = Err(LauncherError::NoNetwork);
    let mut h = start(cli, onboard);
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    let s = h.wait_state(20 * S, "Error").await;
    assert_eq!(s.error, Some(LauncherError::OnboardUnreachable));
    *h.onboard.list.lock().unwrap() = Ok(vec![account("u1", "a@gmail.com")]);
    h.send(Command::Retry);
    h.wait_state(S, "Pending").await;
}

#[tokio::test(start_paused = true)]
async fn login_failed_status() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::fails("", "loginfailed"));
    let mut h = start(cli, FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    let s = h.wait_state(20 * S, "Error").await;
    assert_eq!(s.error, Some(LauncherError::LoginFailed));
}

#[tokio::test(start_paused = true)]
async fn login_times_out_after_five_minutes() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    tokio::time::sleep(Duration::from_secs(4 * 60)).await;
    assert_eq!(h.now().state, "LoggingIn");
    let s = h.wait_state(2 * 60 * S, "Error").await;
    assert_eq!(s.error, Some(LauncherError::LoginTimeout));
    h.cli.plan(UpPlan::connects());
    h.send(Command::Retry);
    h.wait_state(20 * S, "Connected").await;
    assert_eq!(h.cli.ups(), 2);
}

#[tokio::test(start_paused = true)]
async fn restart_login_kills_and_runs_again() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    h.cli.plan(UpPlan::connects());
    h.send(Command::RestartLogin);
    h.wait_state(20 * S, "Connected").await;
    assert_eq!(h.cli.ups(), 2);
}

#[tokio::test(start_paused = true)]
async fn reopening_the_launcher_lands_on_the_real_state() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::connects());
    let mut h = start(cli.clone(), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Connected").await;
    drop(h);
    let mut again = start(cli, FakeOnboard::new());
    again.wait_state(S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn approve_menu_reflects_feature_source() {
    let mut h = start_with(FakeCli::new("idle"), FakeOnboard::new(), false);
    let s = h.wait_state(S, "Welcome").await;
    assert!(!s.approve_menu);
    let mut h = start_with(FakeCli::new("idle"), FakeOnboard::new(), true);
    assert!(h.wait_state(S, "Welcome").await.approve_menu);
}

#[tokio::test(start_paused = true)]
async fn new_flags_are_published_without_a_state_change() {
    let features = std::sync::Arc::new(polym_core::features::SharedFeatures::default());
    let mut h = start_features(FakeCli::new("idle"), FakeOnboard::new(), features.clone());
    assert!(h.wait_state(S, "Welcome").await.approve_menu);
    features.set(polym_core::tools::FeaturesView {
        approve_pending: false,
        ..polym_core::tools::FeaturesView::ALL_ON
    });
    h.send(Command::FeaturesChanged);
    let s = h.wait_for(S, |s| !s.approve_menu).await;
    assert_eq!(s.state, "Welcome");
}

async fn at_register(h: &mut Harness) {
    h.wait_state(S, "Welcome").await;
    h.send(Command::RegisterOpen);
    h.wait_state(S, "Register").await;
}

#[tokio::test(start_paused = true)]
async fn register_then_login_with_email() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::connects());
    let mut h = start(cli, FakeOnboard::new());
    at_register(&mut h).await;
    let email =
        h.handle.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xyz")).await.unwrap();
    assert_eq!(email, "an@cty.vn");
    assert_eq!(*h.invites.last_password.lock().unwrap(), "Abcd 1xyz");
    let s = h.wait_for(S, |s| s.state == "Register" && s.email.is_some()).await;
    assert_eq!(s.email.as_deref(), Some("an@cty.vn"));
    assert_eq!(h.cli.ups(), 0);
    let s = h.wait_state(3 * S, "LoggingIn").await;
    assert_eq!(s.email.as_deref(), Some("an@cty.vn"));
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn second_accept_while_first_runs_is_busy() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    at_register(&mut h).await;
    *h.invites.accept_delay.lock().unwrap() = Duration::from_secs(3);
    let a = h.handle.clone();
    let first = tokio::spawn(async move {
        a.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xyz")).await
    });
    tokio::task::yield_now().await;
    let second = h.handle.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xyz")).await;
    assert_eq!(second.unwrap_err(), LauncherError::Busy);
    first.await.unwrap().unwrap();
    assert_eq!(h.invites.accept_calls.load(Ordering::SeqCst), 1);
    // The guard is released afterwards.
    *h.invites.accept_delay.lock().unwrap() = Duration::ZERO;
    h.handle.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xyz")).await.unwrap();
}

#[tokio::test(start_paused = true)]
async fn email_taken_stays_on_register() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    at_register(&mut h).await;
    *h.invites.accept_result.lock().unwrap() = Err(LauncherError::EmailTaken);
    let e =
        h.handle.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xyz")).await.unwrap_err();
    assert_eq!(e, LauncherError::EmailTaken);
    tokio::time::sleep(3 * S).await;
    let s = h.now();
    assert_eq!((s.state, s.email), ("Register", None));
    assert_eq!(h.cli.ups(), 0);
    h.send(Command::RegisterCancel);
    h.wait_state(S, "Welcome").await;
}

#[tokio::test(start_paused = true)]
async fn accept_checks_input_and_policy_before_any_request() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    at_register(&mut h).await;
    let e = h.handle.invite_accept("xin chào", secret("Abcd 1xyz"), secret("Abcd 1xyz")).await.unwrap_err();
    assert_eq!(e, LauncherError::NotInvite);
    let e = h.handle.invite_accept(&invite_link(), secret("abcd"), secret("abcd")).await.unwrap_err();
    assert_eq!(e, LauncherError::WeakPassword);
    let e =
        h.handle.invite_accept(&invite_link(), secret("Abcd 1xyz"), secret("Abcd 1xy")).await.unwrap_err();
    assert_eq!(e, LauncherError::WeakPassword);
    assert_eq!(h.invites.lookup_calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.invites.accept_calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.handle.invite_lookup("nbi_short").await.unwrap_err(), LauncherError::NotInvite);
    assert_eq!(h.invites.lookup_calls.load(Ordering::SeqCst), 0);
}

async fn at_pending(h: &mut Harness) {
    h.wait_state(S, "Welcome").await;
    h.send(Command::LoginStart);
    h.wait_state(20 * S, "Pending").await;
}

#[tokio::test(start_paused = true)]
async fn approve_auto_reconnects() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    h.cli.plan(UpPlan::connects());
    h.handle.pending_approve("u1", ApproveOrigin::Auto).await.unwrap();
    h.wait_state(S, "LoggingIn").await;
    h.wait_state(20 * S, "Connected").await;
    assert_eq!(h.cli.ups(), 2);
}

#[tokio::test(start_paused = true)]
async fn approve_retries_while_still_pending_within_30_seconds() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    let mut quick_pending = UpPlan::pending();
    quick_pending.after = Duration::from_secs(1);
    h.cli.plan(quick_pending);
    let mut quick_connect = UpPlan::connects();
    quick_connect.after = Duration::from_secs(1);
    h.cli.plan(quick_connect);
    h.handle.pending_approve("u1", ApproveOrigin::Auto).await.unwrap();
    h.wait_state(20 * S, "Connected").await;
    assert_eq!(h.cli.ups(), 3);
}

#[tokio::test(start_paused = true)]
async fn approve_gives_up_after_30_seconds() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    for _ in 0..20 {
        let mut p = UpPlan::pending();
        p.after = Duration::from_secs(1);
        h.cli.plan(p);
    }
    h.handle.pending_approve("u1", ApproveOrigin::Auto).await.unwrap();
    let s = h.wait_state(60 * S, "Error").await;
    assert_eq!(s.error, Some(LauncherError::ApprovedStillPending));
    let ups = h.cli.ups();
    assert!((5..=8).contains(&ups), "{ups} lần up");
    assert_ne!(h.now().state, "Pending");
}

#[tokio::test(start_paused = true)]
async fn approve_not_pending_is_treated_as_approved() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    *h.onboard.approve_result.lock().unwrap() = Err(LauncherError::ApproveNotPending);
    h.cli.plan(UpPlan::connects());
    let e = h.handle.pending_approve("u1", ApproveOrigin::Auto).await.unwrap_err();
    assert_eq!(e, LauncherError::ApproveNotPending);
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn approve_not_found_stays_pending() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    *h.onboard.approve_result.lock().unwrap() = Err(LauncherError::ApproveNotFound);
    let e = h.handle.pending_approve("u1", ApproveOrigin::Auto).await.unwrap_err();
    assert_eq!(e, LauncherError::ApproveNotFound);
    tokio::time::sleep(3 * S).await;
    assert_eq!(h.now().state, "Pending");
    assert_eq!(h.cli.ups(), 1);
}

#[tokio::test(start_paused = true)]
async fn login_again_from_pending() {
    let cli = FakeCli::new("idle");
    cli.plan(UpPlan::pending());
    let mut h = start(cli, FakeOnboard::with_one());
    at_pending(&mut h).await;
    h.cli.plan(UpPlan::connects());
    h.send(Command::LoginStart);
    h.wait_state(S, "LoggingIn").await;
    h.wait_state(20 * S, "Connected").await;
}

#[tokio::test(start_paused = true)]
async fn approve_from_menu_while_connected_keeps_the_connection() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::with_one());
    h.wait_state(S, "Connected").await;
    h.handle.pending_approve("u1", ApproveOrigin::Menu).await.unwrap();
    tokio::time::sleep(5 * S).await;
    assert_eq!(h.now().state, "Connected");
    assert_eq!(h.cli.ups(), 0);
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.onboard.approve_calls.load(Ordering::SeqCst), 1);
}

#[tokio::test(start_paused = true)]
async fn disconnect_outside_the_launcher_leaves_connected() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::new());
    h.wait_state(S, "Connected").await;
    h.cli.set_status("idle");
    let s = h.wait_state(CONNECTED_POLL_INTERVAL + 2 * S, "Welcome").await;
    assert_eq!(s.notice, None);
    assert_eq!(h.cli.ups(), 0, "ngắt từ ngoài thì không tự chạy lại up");
}

#[tokio::test(start_paused = true)]
async fn expired_session_while_connected_shows_the_notice() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::new());
    h.wait_state(S, "Connected").await;
    h.cli.set_status("sessionexpired");
    let s = h.wait_state(CONNECTED_POLL_INTERVAL + 2 * S, "Welcome").await;
    assert_eq!(s.notice, Some(Notice::SessionExpired));
}

#[tokio::test(start_paused = true)]
async fn status_error_while_connected_keeps_connected() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::new());
    h.wait_state(S, "Connected").await;
    *h.cli.status_error.lock().unwrap() = Some(LauncherError::NetbirdCliFailed);
    tokio::time::sleep(3 * CONNECTED_POLL_INTERVAL).await;
    assert_eq!(h.now().state, "Connected");
}

#[tokio::test(start_paused = true)]
async fn connecting_outside_the_launcher_leaves_welcome() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.cli.set_status("connected");
    h.wait_state(CONNECTED_POLL_INTERVAL + 2 * S, "Connected").await;
    assert_eq!(h.cli.ups(), 0);
}

#[tokio::test(start_paused = true)]
async fn polling_on_welcome_keeps_the_notice() {
    let mut h = start(FakeCli::new("sessionexpired"), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.cli.set_status("idle");
    tokio::time::sleep(3 * CONNECTED_POLL_INTERVAL).await;
    let s = h.now();
    assert_eq!(s.state, "Welcome");
    assert_eq!(s.notice, Some(Notice::SessionExpired));
}

#[tokio::test(start_paused = true)]
async fn disconnect_runs_down_and_shows_welcome_with_the_notice() {
    let mut h = start(FakeCli::new("connected"), FakeOnboard::new());
    h.wait_state(S, "Connected").await;
    h.send(Command::Disconnect);
    // What `netbird down` leaves behind on a real machine.
    h.cli.set_status("idle");
    let s = h.wait_state(S, "Welcome").await;
    assert_eq!(s.notice, Some(Notice::Disconnected));
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 1);
    tokio::time::sleep(3 * CONNECTED_POLL_INTERVAL).await;
    assert_eq!(h.now().state, "Welcome", "ngắt chủ động thì không tự nối lại");
    assert_eq!(h.cli.ups(), 0);
}

#[tokio::test(start_paused = true)]
async fn disconnect_when_not_connected_does_nothing() {
    let mut h = start(FakeCli::new("idle"), FakeOnboard::new());
    h.wait_state(S, "Welcome").await;
    h.send(Command::Disconnect);
    tokio::time::sleep(2 * S).await;
    assert_eq!(h.cli.down_calls.load(Ordering::SeqCst), 0);
    assert_eq!(h.now().notice, None);
}
