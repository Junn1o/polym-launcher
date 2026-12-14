mod support;

use std::sync::atomic::Ordering;
use std::time::Duration;

use polym_core::error::LauncherError;
use polym_core::update::{Phase, Target};
use support::update::{FILE, FakeSource, RigOpts, fixture, good_manifest, manifest, rig, rig_in, wait};

const SAMPLE_LEN: u64 = 1024;

#[tokio::test]
async fn waits_for_the_network_then_checks_once() {
    let source = FakeSource::new(good_manifest("1.2.0", "1.0.0"));
    let mut r = rig(source.clone(), RigOpts { connected: false, ..Default::default() });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(source.calls(), 0);
    r.net.send(support::transfer::connected("100.89.0.2")).unwrap();
    wait(&mut r.view, "up to date", |v| v.phase == Phase::UpToDate).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(source.calls(), 1);
    assert!(r.view.borrow().checked_at.is_some());
}

#[tokio::test]
async fn checks_again_after_the_period_and_retries_errors_sooner() {
    let source = FakeSource::new(good_manifest("1.2.0", "1.0.0"));
    source.set_manifest(Err(LauncherError::NoNetwork));
    let opts = RigOpts {
        period: Duration::from_millis(600),
        retry: Duration::from_millis(150),
        ..Default::default()
    };
    let mut r = rig(source.clone(), opts);
    tokio::time::sleep(Duration::from_millis(400)).await;
    let failed = source.calls();
    assert!(failed >= 2, "retry after an error, got {failed}");
    assert_ne!(r.view.borrow().phase, Phase::Error, "an automatic check never shows an error");
    source.set_manifest(Ok(good_manifest("1.2.0", "1.0.0")));
    wait(&mut r.view, "up to date", |v| v.phase == Phase::UpToDate).await;
    let after_ok = source.calls();
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(source.calls(), after_ok, "no check before the period");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(source.calls() > after_ok, "checked again after the period");
}

#[tokio::test]
async fn check_now_reports_a_broken_manifest() {
    let source = FakeSource::new(b"{oops".to_vec());
    let r = rig(source, RigOpts::default());
    assert_eq!(r.handle.check_now().await.unwrap_err(), LauncherError::ServerError);
    assert_ne!(r.view.borrow().phase, Phase::Error);
    assert!(!r.handle.required());
}

#[tokio::test]
async fn downloads_an_optional_update_in_the_background() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let mut r = rig(source, RigOpts::default());
    let v = wait(&mut r.view, "ready", |v| v.phase == Phase::Ready).await;
    let a = v.available.unwrap();
    assert_eq!((a.version.as_str(), a.required, v.prompt), ("1.3.0", false, true));
    assert!(!r.handle.required());
    let file = r.dir.join("1.3.0").join(FILE);
    assert_eq!(std::fs::read(&file).unwrap(), fixture("sample.bin"));
    r.handle.install().await.unwrap();
    let calls = r.installer.calls.lock().unwrap().clone();
    assert_eq!(calls, vec![("1.3.0".to_string(), file)]);
}

#[tokio::test]
async fn resumes_an_interrupted_download() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    *source.cut_after.lock().unwrap() = Some(400);
    let mut r = rig(source.clone(), RigOpts::default());
    let v = wait(&mut r.view, "download error", |v| v.phase == Phase::Error).await;
    assert_eq!(v.error, Some(LauncherError::UpdateDownload));
    let part = r.dir.join("1.3.0").join(format!("{FILE}.part"));
    assert_eq!(std::fs::metadata(&part).unwrap().len(), 400);
    r.handle.install().await.unwrap();
    assert_eq!(*source.froms.lock().unwrap(), vec![0, 400]);
    assert_eq!(std::fs::read(r.dir.join("1.3.0").join(FILE)).unwrap(), fixture("sample.bin"));
}

#[tokio::test]
async fn resumes_as_soon_as_the_network_returns() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    *source.cut_after.lock().unwrap() = Some(400);
    let mut r = rig(source.clone(), RigOpts::default());
    wait(&mut r.view, "download error", |v| v.phase == Phase::Error).await;
    r.net.send(support::transfer::offline()).unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    r.net.send(support::transfer::connected("100.89.0.2")).unwrap();
    wait(&mut r.view, "ready", |v| v.phase == Phase::Ready).await;
    assert_eq!(*source.froms.lock().unwrap(), vec![0, 400]);
    assert_eq!(source.calls(), 1, "resumed without another manifest check");
}

#[tokio::test]
async fn starts_over_when_the_server_ignores_the_range() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    *source.cut_after.lock().unwrap() = Some(300);
    let mut r = rig(source.clone(), RigOpts::default());
    wait(&mut r.view, "download error", |v| v.phase == Phase::Error).await;
    source.ignore_range.store(true, Ordering::SeqCst);
    r.handle.install().await.unwrap();
    assert_eq!(std::fs::read(r.dir.join("1.3.0").join(FILE)).unwrap(), fixture("sample.bin"));
}

#[tokio::test]
async fn install_waits_for_the_download() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    *source.chunk_delay.lock().unwrap() = Duration::from_millis(20);
    let mut r = rig(source, RigOpts::default());
    wait(&mut r.view, "downloading", |v| v.phase == Phase::Downloading).await;
    r.handle.install().await.unwrap();
    assert_eq!(r.installer.calls.lock().unwrap().len(), 1);
    assert!(
        r.view.borrow().progress.is_some_and(|p| p.total == SAMPLE_LEN) || r.view.borrow().progress.is_none()
    );
}

#[tokio::test]
async fn keeps_only_the_newest_download() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("updates");
    for old in ["1.1.0", "1.2.5", "junk"] {
        std::fs::create_dir_all(dir.join(old)).unwrap();
    }
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let mut r = rig_in(source, RigOpts::default(), tmp, dir.clone());
    wait(&mut r.view, "ready", |v| v.phase == Phase::Ready).await;
    let mut names: Vec<_> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, vec!["1.3.0"]);
}

#[tokio::test]
async fn install_failure_is_reported() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let mut r = rig(source, RigOpts::default());
    wait(&mut r.view, "ready", |v| v.phase == Phase::Ready).await;
    r.installer.fail.store(true, Ordering::SeqCst);
    assert_eq!(r.handle.install().await.unwrap_err(), LauncherError::UpdateInstall);
    assert_eq!(r.view.borrow().error, Some(LauncherError::UpdateInstall));
}

#[tokio::test]
async fn periodic_finds_do_not_prompt() {
    let source = FakeSource::new(good_manifest("1.2.0", "1.0.0"));
    let opts = RigOpts { period: Duration::from_millis(200), ..Default::default() };
    let mut r = rig(source.clone(), opts);
    wait(&mut r.view, "up to date", |v| v.phase == Phase::UpToDate).await;
    source.set_manifest(Ok(good_manifest("1.3.0", "1.1.0")));
    let v = wait(&mut r.view, "available", |v| v.available.is_some()).await;
    assert!(!v.prompt);
    let v = r.handle.check_now().await.unwrap();
    assert!(v.prompt);
}

// US2
#[tokio::test]
async fn below_the_minimum_is_required() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let mut r = rig(source, RigOpts { current: "1.0.0", ..Default::default() });
    let v = wait(&mut r.view, "ready", |v| v.phase == Phase::Ready).await;
    assert!(v.available.unwrap().required);
    assert!(r.handle.required());
}

#[tokio::test]
async fn not_required_before_the_first_check() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let r = rig(source, RigOpts { current: "1.0.0", connected: false, ..Default::default() });
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(!r.handle.required());
}

// US3
#[tokio::test]
async fn rejects_a_bad_signature_for_the_whole_session() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    source.package.lock().unwrap()[10] ^= 1;
    let mut r = rig(source.clone(), RigOpts::default());
    let v = wait(&mut r.view, "error", |v| v.phase == Phase::Error).await;
    assert_eq!(v.error, Some(LauncherError::UpdateSignature));
    assert!(!r.dir.join("1.3.0").exists());
    assert_eq!(r.handle.install().await.unwrap_err(), LauncherError::UpdateSignature);
    r.handle.check_now().await.unwrap();
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(source.froms.lock().unwrap().len(), 1, "never downloaded again");
    assert!(r.installer.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_signature_from_another_manifest_entry_is_rejected() {
    let source = FakeSource::new(manifest("1.3.0", "1.1.0", "aGVsbG8="));
    let mut r = rig(source, RigOpts::default());
    let v = wait(&mut r.view, "error", |v| v.phase == Phase::Error).await;
    assert_eq!(v.error, Some(LauncherError::UpdateSignature));
}

#[tokio::test]
async fn refuses_to_fill_the_disk() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("updates");
    let mut r = rig_in(source, RigOpts { connected: false, ..Default::default() }, tmp, dir);
    r.os.free.store(1000, Ordering::SeqCst);
    r.net.send(support::transfer::connected("100.89.0.2")).unwrap();
    let v = wait(&mut r.view, "error", |v| v.phase == Phase::Error).await;
    assert_eq!(v.error, Some(LauncherError::UpdateDiskFull));
    assert_eq!(v.disk_needed, Some(SAMPLE_LEN + 50 * 1024 * 1024));
    assert!(!r.dir.join("1.3.0").join(format!("{FILE}.part")).exists());
}

#[tokio::test]
async fn no_package_for_this_machine_never_locks() {
    let source = FakeSource::new(br#"{"version":"1.3.0","min_supported":"1.1.0","platforms":{}}"#.to_vec());
    let mut r = rig(source, RigOpts { current: "1.0.0", ..Default::default() });
    let v = wait(&mut r.view, "checked", |v| v.phase == Phase::UpToDate).await;
    assert!(v.available.is_none());
    assert!(!r.handle.required());
}

#[tokio::test]
async fn fedora_only_reports_the_download_link() {
    let source = FakeSource::new(good_manifest("1.3.0", "1.1.0"));
    let mut r = rig(source.clone(), RigOpts { target: Target::Fedora, ..Default::default() });
    let v = wait(&mut r.view, "available", |v| v.phase == Phase::Available).await;
    assert_eq!(v.fedora_url.as_deref(), Some("http://gw/release/polym.rpm"));
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(source.froms.lock().unwrap().is_empty());
    assert_eq!(r.handle.install().await.unwrap_err(), LauncherError::UpdateInstall);
}

#[tokio::test]
async fn seen_clears_the_just_updated_note() {
    let source = FakeSource::new(good_manifest("1.2.0", "1.0.0"));
    let r = rig(source, RigOpts::default());
    r.handle.seen();
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(r.view.borrow().just_updated.is_none());
}

#[tokio::test]
async fn a_required_update_turns_receiving_off_without_saving_it() {
    use polym_core::transfer::ReceiveSettings;
    use std::sync::atomic::AtomicBool;
    use std::sync::{Arc, Mutex};
    use support::transfer::MemSettings;

    let inner = Arc::new(MemSettings {
        receive: AtomicBool::new(true),
        root: Mutex::new("C:\\Nhan".into()),
        custom: Mutex::new(None),
        dismissed: AtomicBool::new(false),
    });
    let source = FakeSource::new(good_manifest("1.2.0", "1.0.0"));
    let mut r = rig(source.clone(), RigOpts { current: "1.0.0", connected: false, ..Default::default() });
    let gated = r.handle.gate(inner.clone());
    assert!(gated.receive_files(), "not locked before any check");
    source.set_manifest(Ok(good_manifest("1.3.0", "1.1.0")));
    r.net.send(support::transfer::connected("100.89.0.2")).unwrap();
    wait(&mut r.view, "required", |v| v.available.as_ref().is_some_and(|a| a.required)).await;
    assert!(!gated.receive_files());
    gated.set_receive_files(gated.receive_files() || inner.receive.load(Ordering::SeqCst));
    assert!(inner.receive.load(Ordering::SeqCst), "the saved switch keeps its value");
}
