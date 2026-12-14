mod support;

use polym_core::error::LauncherError;
use polym_core::rename::rename_network;
use support::FakePrivate;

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
