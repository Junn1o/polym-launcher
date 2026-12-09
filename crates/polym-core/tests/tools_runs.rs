mod support;

use std::time::Duration;

use polym_core::drives::DriveState;
use polym_core::error::LauncherError;
use polym_core::tools::runs::{RunEvent, RunState, RunView};
use support::{Behaviour, FakeToolFs, Opts, Rig, drives, rig, until};
use tokio::sync::broadcast;

pub const RUNS: &str = r##"schema = 1

[runtimes]
"py" = "_runtime/py/python.exe"

[[tool]]
id = "app"
name = "Ứng dụng"
kind = "exe"
entry = "app/app.exe"

[[tool]]
id = "live"
name = "Log trực tiếp"
kind = "bat"
entry = "live/run.bat"
console = true

[[tool]]
id = "py"
name = "Python"
kind = "python"
runtime = "py"
entry = "py/main.py"
"##;

pub const APP: &str = r"T:\app\app.exe";
pub const LIVE: &str = r"T:\live\run.bat";

pub async fn ready() -> Rig {
    let fs = FakeToolFs::with_config(r"T:\launcher.toml", RUNS);
    fs.add(APP);
    fs.add(LIVE);
    let mut r = rig(fs, Opts::default());
    r.drives.send(drives(DriveState::Connected, 'T')).unwrap();
    until(&mut r.view, |v| v.drive_ready).await;
    r
}

pub async fn ended(events: &mut broadcast::Receiver<RunEvent>, id: u64) -> RunView {
    tokio::time::timeout(Duration::from_secs(3), async {
        loop {
            if let RunEvent::Ended { run } = events.recv().await.unwrap()
                && run.id == id
            {
                return run;
            }
        }
    })
    .await
    .expect("run never ended")
}

#[tokio::test]
async fn a_run_goes_from_running_to_succeeded() {
    let mut r = ready().await;
    let mut events = r.handle.events();
    let id = r.handle.run("app").await.unwrap();

    match events.recv().await.unwrap() {
        RunEvent::Started { run } => {
            assert_eq!(run.id, id);
            assert_eq!(run.tool_name, "Ứng dụng");
            assert_eq!(run.state, RunState::Running);
        }
        other => panic!("{other:?}"),
    }
    let run = ended(&mut events, id).await;
    assert_eq!(run.state, RunState::Succeeded);
    assert_eq!(run.exit_code, Some(0));
    until(&mut r.view, |v| v.running.is_empty()).await;
}

#[tokio::test]
async fn non_zero_exit_is_failed() {
    let r = ready().await;
    r.process.on(APP, Behaviour { exit: 3, ..Behaviour::default() });
    let mut events = r.handle.events();
    let id = r.handle.run("app").await.unwrap();
    let run = ended(&mut events, id).await;
    assert_eq!(run.state, RunState::Failed);
    assert_eq!(run.exit_code, Some(3));
}

#[tokio::test]
async fn spawn_error_is_start_failed_with_the_windows_code() {
    let r = ready().await;
    r.process.on(APP, Behaviour { spawn_err: Some(5), ..Behaviour::default() });
    let err = r.handle.run("app").await.unwrap_err();
    assert_eq!(err.code, LauncherError::ToolStartFailed);
    assert_eq!(err.win32, Some(5));
    let runs = r.handle.list_runs();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].state, RunState::StartFailed);
}

#[tokio::test]
async fn running_tools_show_in_the_view_and_may_run_twice() {
    let mut r = ready().await;
    r.process.on(APP, Behaviour { hang: true, ..Behaviour::default() });
    let a = r.handle.run("app").await.unwrap();
    let b = r.handle.run("app").await.unwrap();
    assert_ne!(a, b);
    let v = until(&mut r.view, |v| !v.running.is_empty()).await;
    assert_eq!(v.running, ["app"]);

    let mut events = r.handle.events();
    r.handle.stop(a);
    ended(&mut events, a).await;
    assert_eq!(r.view.borrow().running, ["app"], "lần chạy thứ hai vẫn còn");
    r.handle.stop(b);
    until(&mut r.view, |v| v.running.is_empty()).await;
}

#[tokio::test]
async fn nothing_runs_while_the_drive_is_not_ready() {
    let mut r = ready().await;
    r.drives.send(drives(DriveState::Waiting, 'T')).unwrap();
    until(&mut r.view, |v| !v.drive_ready).await;
    let err = r.handle.run("app").await.unwrap_err();
    assert_eq!(err.code, LauncherError::ToolDriveNotReady);
    assert!(r.process.spawned().is_empty());
}

#[tokio::test]
async fn missing_files_are_reported_before_spawning() {
    let r = ready().await;
    assert_eq!(r.handle.run("py").await.unwrap_err().code, LauncherError::ToolRuntimeMissing);
    assert_eq!(r.handle.run("nope").await.unwrap_err().code, LauncherError::ToolEntryMissing);
    assert!(r.process.spawned().is_empty());
}
