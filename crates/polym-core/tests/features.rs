use std::io::Write;

use polym_core::features::{FeatureSource, FileFeatureSource};

fn source_for(body: Option<&str>) -> (tempfile::TempDir, FileFeatureSource) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("launcher.toml");
    if let Some(body) = body {
        std::fs::File::create(&path).unwrap().write_all(body.as_bytes()).unwrap();
    }
    (dir, FileFeatureSource::new(Some(path)))
}

#[test]
fn no_path_means_enabled() {
    assert!(FileFeatureSource::new(None).approve_pending());
}

#[test]
fn missing_file_means_enabled() {
    let (_d, s) = source_for(None);
    assert!(s.approve_pending());
}

#[test]
fn broken_file_means_enabled() {
    let (_d, s) = source_for(Some("schema = 1\n[features\napprove_pending = false"));
    assert!(s.approve_pending());
}

#[test]
fn missing_key_means_enabled() {
    let (_d, s) = source_for(Some("schema = 1\n[features]\nsend_file = true\n"));
    assert!(s.approve_pending());
}

#[test]
fn explicit_false_hides_the_menu() {
    let (_d, s) = source_for(Some("schema = 1\n[features]\napprove_pending = false\n"));
    assert!(!s.approve_pending());
    let (_d, s) = source_for(Some("schema = 1\n[features]\napprove_pending = true\n"));
    assert!(s.approve_pending());
}

#[test]
fn reads_path_from_environment() {
    let (dir, _) = source_for(Some("schema = 1\n[features]\napprove_pending = false\n"));
    let path = dir.path().join("launcher.toml");
    assert!(!FileFeatureSource::from_env_value(Some(path.into_os_string())).approve_pending());
    assert!(FileFeatureSource::from_env_value(None).approve_pending());
}
