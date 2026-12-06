use polym_core::netbird::classify::{Signal, classify};
use polym_core::netbird::status::{NetbirdStatus, parse_status};
use polym_core::netbird::{UpExit, UpOutcome};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

fn status(name: &str) -> NetbirdStatus {
    parse_status(&fixture(&format!("status-0.84.1-{name}.json"))).unwrap()
}

fn failed(output: &str) -> UpOutcome {
    UpOutcome { login_url: None, exit: UpExit::Failed(Some(1)), output_tail: output.to_string() }
}

#[test]
fn connected_wins() {
    assert_eq!(classify(None, &status("connected")), Signal::Connected);
    assert_eq!(classify(Some(&failed("user is blocked")), &status("connected")), Signal::Connected);
}

#[test]
fn startup_without_up() {
    assert_eq!(classify(None, &status("idle")), Signal::NeedsLogin);
    assert_eq!(classify(None, &status("needslogin")), Signal::NeedsLogin);
    assert_eq!(classify(None, &status("connecting")), Signal::Connecting);
    assert_eq!(classify(None, &status("loginfailed")), Signal::LoginFailed);
    assert_eq!(classify(None, &status("sessionexpired")), Signal::SessionExpired);
    assert_eq!(classify(None, &status("mgmt-error-pending")), Signal::Pending);
    assert_eq!(classify(None, &status("mgmt-error-blocked")), Signal::Blocked);
}

#[test]
fn up_output_from_source_strings() {
    let pending = fixture("up-0.84.1-pending-src.txt");
    let blocked = fixture("up-0.84.1-blocked-src.txt");
    assert_eq!(classify(Some(&failed(&pending)), &status("needslogin")), Signal::Pending);
    assert_eq!(classify(Some(&failed(&blocked)), &status("needslogin")), Signal::Blocked);
}

#[test]
fn pending_beats_blocked() {
    let both = "user is blocked\nuser is pending approval";
    assert_eq!(classify(Some(&failed(both)), &status("needslogin")), Signal::Pending);
}

#[test]
fn match_ignores_case() {
    assert_eq!(classify(Some(&failed("USER IS PENDING APPROVAL")), &status("idle")), Signal::Pending);
    assert_eq!(classify(Some(&failed("User Is Blocked")), &status("idle")), Signal::Blocked);
}

#[test]
fn failed_up_without_known_string_is_ambiguous() {
    assert_eq!(classify(Some(&failed("Error: login failed")), &status("needslogin")), Signal::Ambiguous);
    assert_eq!(classify(Some(&failed("")), &status("idle")), Signal::Ambiguous);
    let ok = UpOutcome { login_url: None, exit: UpExit::Ok, output_tail: String::new() };
    assert_eq!(classify(Some(&ok), &status("needslogin")), Signal::Ambiguous);
}

#[test]
fn running_up_is_not_ambiguous_yet() {
    let running = UpOutcome { login_url: None, exit: UpExit::Running, output_tail: String::new() };
    assert_eq!(classify(Some(&running), &status("needslogin")), Signal::NeedsLogin);
    assert_eq!(classify(Some(&running), &status("connecting")), Signal::Connecting);
}

#[test]
fn login_failed_status_after_up() {
    assert_eq!(classify(Some(&failed("")), &status("loginfailed")), Signal::LoginFailed);
}
