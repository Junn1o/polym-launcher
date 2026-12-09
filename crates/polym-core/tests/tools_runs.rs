mod support;

use std::time::Duration;

use polym_core::drives::DriveState;
use polym_core::error::LauncherError;
use polym_core::tools::runs::{KEEP_FINISHED, MAX_LINES, RunEvent, RunState, RunView, decode};
use polym_core::tools::{LogLine, LogStream};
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

fn out(n: usize) -> Vec<LogLine> {
    (1..=n).map(|i| LogLine { stream: LogStream::Out, text: i.to_string() }).collect()
}

#[tokio::test]
async fn piped_lines_arrive_in_batches_and_the_log_keeps_the_last_ten_thousand() {
    let r = ready().await;
    r.process.on(LIVE, Behaviour { out: out(MAX_LINES + 500), ..Behaviour::default() });
    let mut events = r.handle.events();
    let id = r.handle.run("live").await.unwrap();

    let mut batches = 0;
    let mut total = 0;
    loop {
        match events.recv().await.unwrap() {
            RunEvent::Lines { run_id, lines } if run_id == id => {
                batches += 1;
                total += lines.len();
            }
            RunEvent::Ended { run } if run.id == id => break,
            _ => {}
        }
    }
    assert_eq!(total, MAX_LINES + 500, "UI nhận đủ mọi dòng");
    assert!(batches < 50, "gom lô, không gửi từng dòng: {batches}");
    let log = r.handle.run_log(id);
    assert_eq!(log.len(), MAX_LINES);
    assert_eq!(log[0].text, "501");
}

#[tokio::test]
async fn stop_marks_the_run_stopped() {
    let r = ready().await;
    r.process.on(LIVE, Behaviour { hang: true, ..Behaviour::default() });
    let mut events = r.handle.events();
    let id = r.handle.run("live").await.unwrap();
    r.handle.stop(id);
    let run = ended(&mut events, id).await;
    assert_eq!(run.state, RunState::Stopped);
}

#[tokio::test]
async fn a_hidden_failure_keeps_the_last_twenty_stderr_lines() {
    let r = ready().await;
    let stderr = (1..=30).map(|i| format!("lỗi {i}")).collect();
    r.process.on(APP, Behaviour { exit: 2, stderr, ..Behaviour::default() });
    let mut events = r.handle.events();
    let id = r.handle.run("app").await.unwrap();
    let run = ended(&mut events, id).await;
    assert_eq!(run.stderr_tail.len(), 20);
    assert_eq!(run.stderr_tail[0], "lỗi 11");
    assert!(!run.error_seen);
}

#[tokio::test]
async fn keeps_the_last_finished_runs_but_never_an_unseen_failure() {
    let r = ready().await;
    r.process.on(APP, Behaviour { exit: 1, ..Behaviour::default() });
    let mut events = r.handle.events();
    let failed = r.handle.run("app").await.unwrap();
    ended(&mut events, failed).await;

    r.process.on(APP, Behaviour::default());
    for _ in 0..KEEP_FINISHED + 3 {
        let id = r.handle.run("app").await.unwrap();
        ended(&mut events, id).await;
    }
    let runs = r.handle.list_runs();
    assert!(runs.iter().any(|v| v.id == failed), "lỗi chưa xem không bị xoá");
    assert_eq!(runs.len(), KEEP_FINISHED + 1);

    r.handle.mark_seen(failed);
    let id = r.handle.run("app").await.unwrap();
    ended(&mut events, id).await;
    assert!(r.handle.list_runs().iter().all(|v| v.id != failed));
}

#[tokio::test]
async fn closing_a_tab_drops_only_a_finished_run() {
    let r = ready().await;
    r.process.on(LIVE, Behaviour { hang: true, ..Behaviour::default() });
    let mut events = r.handle.events();
    let live = r.handle.run("live").await.unwrap();
    let done = r.handle.run("app").await.unwrap();
    ended(&mut events, done).await;
    r.handle.close_run(live);
    r.handle.close_run(done);
    let ids: Vec<u64> = r.handle.list_runs().iter().map(|v| v.id).collect();
    assert_eq!(ids, [live]);
    r.handle.stop(live);
}

#[test]
fn decode_keeps_utf8_and_falls_back_for_other_bytes() {
    assert_eq!(decode("Tiếng Việt".as_bytes(), |_| unreachable!()), "Tiếng Việt");
    assert_eq!(decode(&[0x82, 0x41], |b| format!("oem:{}", b.len())), "oem:2");
}
