use polym_core::error::LauncherError;
use polym_core::netbird::status::{DaemonStatus, parse_status};

fn fixture(name: &str) -> String {
    std::fs::read_to_string(format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"))).unwrap()
}

#[test]
fn parses_idle_output_from_spike_s3() {
    let s = parse_status(&fixture("status-0.84.1-idle.json")).unwrap();
    assert_eq!(s.daemon_status, DaemonStatus::Idle);
    assert_eq!(s.management_url, "https://vpn.junnio.online:443");
    assert!(!s.management_connected);
    assert_eq!(s.management_error, "");
    assert_eq!(s.netbird_ip, "");
    assert_eq!(s.fqdn, "");
    assert_eq!((s.peers_connected, s.peers_total), (0, 0));
}

#[test]
fn parses_connected_fields() {
    let s = parse_status(&fixture("status-0.84.1-connected.json")).unwrap();
    assert_eq!(s.daemon_status, DaemonStatus::Connected);
    assert!(s.management_connected);
    assert_eq!(s.netbird_ip, "100.89.12.34/16");
    assert_eq!(s.ip_address(), "100.89.12.34");
    assert_eq!(s.fqdn, "may-cua-an.netbird.selfhosted");
    assert_eq!(s.short_name(), "may-cua-an");
    assert_eq!((s.peers_connected, s.peers_total), (12, 14));
}

#[test]
fn maps_every_daemon_status() {
    for (file, want) in [
        ("connecting", DaemonStatus::Connecting),
        ("needslogin", DaemonStatus::NeedsLogin),
        ("loginfailed", DaemonStatus::LoginFailed),
        ("sessionexpired", DaemonStatus::SessionExpired),
    ] {
        let s = parse_status(&fixture(&format!("status-0.84.1-{file}.json"))).unwrap();
        assert_eq!(s.daemon_status, want, "{file}");
    }
}

#[test]
fn reads_management_error() {
    let s = parse_status(&fixture("status-0.84.1-mgmt-error-pending.json")).unwrap();
    assert!(s.management_error.contains("pending approval"));
}

#[test]
fn missing_fields_become_empty() {
    let s = parse_status(r#"{"daemonStatus":"Idle"}"#).unwrap();
    assert_eq!(s.daemon_status, DaemonStatus::Idle);
    assert_eq!(s.management_url, "");
    assert_eq!(s.peers_total, 0);
}

#[test]
fn unknown_daemon_status_is_unknown() {
    let s = parse_status(r#"{"daemonStatus":"SomethingNew"}"#).unwrap();
    assert_eq!(s.daemon_status, DaemonStatus::Unknown);
    let s = parse_status("{}").unwrap();
    assert_eq!(s.daemon_status, DaemonStatus::Unknown);
}

#[test]
fn broken_json_is_cli_failure() {
    assert_eq!(parse_status("not json").unwrap_err(), LauncherError::NetbirdCliFailed);
}
