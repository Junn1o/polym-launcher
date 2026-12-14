mod support;

use polym_core::error::LauncherError;
use polym_core::rename::{HostFailure, NetworkSync, Platform, rename_host, rename_network};
use support::{FakeHostOs, FakePrivate};

fn renames(p: &FakePrivate) -> Vec<String> {
    p.renames.lock().unwrap().clone()
}

#[tokio::test]
async fn network_name_breaking_the_rules_never_reaches_the_gateway() {
    let p = FakePrivate::new();
    for bad in ["", "Máy An", "-an", "may-an"] {
        assert_eq!(
            rename_network(p.as_ref(), Some("may-an"), bad).await,
            Err(LauncherError::RenameFailed),
            "{bad}"
        );
    }
    assert!(renames(&p).is_empty());
}

#[tokio::test]
async fn network_name_taken() {
    let p = FakePrivate::new();
    *p.rename_error.lock().unwrap() = Some(LauncherError::NameTaken);
    assert_eq!(rename_network(p.as_ref(), Some("may-an"), "may-binh").await, Err(LauncherError::NameTaken));
    assert_eq!(renames(&p), ["may-binh"]);
}

#[tokio::test]
async fn network_name_saved() {
    let p = FakePrivate::new();
    assert_eq!(rename_network(p.as_ref(), Some("may-an"), "may-ke-toan-an").await.unwrap(), "may-ke-toan-an");
    assert_eq!(renames(&p), ["may-ke-toan-an"]);
}

#[tokio::test]
async fn network_rename_upstream_errors_pass_through() {
    let p = FakePrivate::new();
    for e in [LauncherError::UpstreamUnavailable, LauncherError::NoNetwork] {
        *p.rename_error.lock().unwrap() = Some(e);
        assert_eq!(rename_network(p.as_ref(), None, "may-binh").await, Err(e));
    }
}

#[tokio::test]
async fn host_name_breaking_the_rules_is_not_renamed() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    for bad in ["12345", "KETOAN-AN-PHONG-2", "-AN", "DESKTOP-7F3K2QA"] {
        assert_eq!(
            rename_host(&os, p.as_ref(), true, bad).await.unwrap_err().error,
            LauncherError::RenameFailed
        );
    }
    assert_eq!(os.calls(), 0);
    assert!(renames(&p).is_empty());
}

// FR-017: a cancelled UAC prompt changes nothing, not even the network name.
#[tokio::test]
async fn cancelled_uac_changes_nothing() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    *os.rename_result.lock().unwrap() = Err(LauncherError::RenameCancelled.into());
    let err = rename_host(&os, p.as_ref(), true, "KETOAN-AN").await.unwrap_err();
    assert_eq!(err.error, LauncherError::RenameCancelled);
    assert_eq!(os.calls(), 1);
    assert!(renames(&p).is_empty());
}

#[tokio::test]
async fn windows_error_code_reaches_the_caller() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    let failure = HostFailure { error: LauncherError::RenameFailed, win32: Some(5) };
    *os.rename_result.lock().unwrap() = Err(failure);
    assert_eq!(rename_host(&os, p.as_ref(), true, "KETOAN-AN").await.unwrap_err(), failure);
}

#[tokio::test]
async fn renamed_while_offline_skips_the_network_name() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    let out = rename_host(&os, p.as_ref(), false, "KETOAN-AN").await.unwrap();
    assert_eq!(out.network, NetworkSync::Skipped);
    assert_eq!(out.name, "KETOAN-AN");
    assert!(renames(&p).is_empty());
}

// FR-015: one UAC, then the network name follows in lowercase.
#[tokio::test]
async fn renamed_while_connected_syncs_the_network_name() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    let out = rename_host(&os, p.as_ref(), true, "KETOAN-AN").await.unwrap();
    assert_eq!(out.network, NetworkSync::Synced("ketoan-an".into()));
    assert!(out.needs_restart);
    assert_eq!(os.calls(), 1);
    assert_eq!(renames(&p), ["ketoan-an"]);
}

#[tokio::test]
async fn taken_network_name_does_not_undo_the_host_rename() {
    let (os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    *p.rename_error.lock().unwrap() = Some(LauncherError::NameTaken);
    let out = rename_host(&os, p.as_ref(), true, "KETOAN-AN").await.unwrap();
    assert_eq!(out.network, NetworkSync::Failed(LauncherError::NameTaken));
    assert_eq!(out.name, "KETOAN-AN");
}

#[tokio::test]
async fn domain_machine_is_never_renamed() {
    let (mut os, p) = (FakeHostOs::windows("DESKTOP-7F3K2QA"), FakePrivate::new());
    os.domain_joined = true;
    let err = rename_host(&os, p.as_ref(), true, "KETOAN-AN").await.unwrap_err();
    assert_eq!(err.error, LauncherError::RenameDomainJoined);
    assert_eq!(os.calls(), 0);
}

#[tokio::test]
async fn linux_rename_needs_no_restart() {
    let (mut os, p) = (FakeHostOs::windows("fedora"), FakePrivate::new());
    os.platform = Platform::Linux;
    let out = rename_host(&os, p.as_ref(), true, "fedora-chu").await.unwrap();
    assert!(!out.needs_restart);
    assert_eq!(out.network, NetworkSync::Synced("fedora-chu".into()));
}
