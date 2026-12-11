use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use serde::Serialize;

use crate::drives::DriveError;
use crate::tools::LogLine;

// The UI shows it like a drive error: a code and the raw Windows code.
pub type RunError = DriveError;

pub const MAX_LINES: usize = 10_000;
pub const KEEP_FINISHED: usize = 10;
pub const STDERR_TAIL: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Starting,
    Running,
    Succeeded,
    Failed,
    Stopped,
    StartFailed,
}

impl RunState {
    pub fn is_live(self) -> bool {
        matches!(self, Self::Starting | Self::Running)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RunView {
    pub id: u64,
    pub tool_id: String,
    pub tool_name: String,
    pub console: bool,
    pub state: RunState,
    pub exit_code: Option<i32>,
    pub stderr_tail: Vec<String>,
    pub error_seen: bool,
    pub error: Option<RunError>,
    pub started_at: String,
    pub ended_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum RunEvent {
    Started { run: RunView },
    Lines { run_id: u64, lines: Vec<LogLine> },
    Ended { run: RunView },
}

pub(crate) struct Run {
    pub view: RunView,
    pub lines: VecDeque<LogLine>,
    pub stopper: Option<Box<dyn Fn() + Send + Sync>>,
    pub stopped_by_user: bool,
    pub started: Instant,
}

#[derive(Default)]
pub(crate) struct RunRegistry {
    next: u64,
    runs: Vec<Run>,
}

impl RunRegistry {
    pub fn next_id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    pub fn insert(&mut self, run: Run) {
        self.runs.push(run);
        self.prune();
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Run> {
        self.runs.iter_mut().find(|r| r.view.id == id)
    }

    pub fn get(&self, id: u64) -> Option<&Run> {
        self.runs.iter().find(|r| r.view.id == id)
    }

    pub fn views(&self) -> Vec<RunView> {
        self.runs.iter().map(|r| r.view.clone()).collect()
    }

    pub fn running_tools(&self) -> Vec<String> {
        let mut ids: Vec<String> = Vec::new();
        for r in self.runs.iter().filter(|r| r.view.state.is_live()) {
            if !ids.contains(&r.view.tool_id) {
                ids.push(r.view.tool_id.clone());
            }
        }
        ids
    }

    pub fn push_lines(&mut self, id: u64, lines: &[LogLine]) {
        if let Some(run) = self.get_mut(id) {
            run.lines.extend(lines.iter().cloned());
            let extra = run.lines.len().saturating_sub(MAX_LINES);
            run.lines.drain(..extra);
        }
    }

    pub fn finish(&mut self, id: u64, code: i32, stderr_file: Option<&Path>) -> Option<RunView> {
        let run = self.get_mut(id)?;
        run.view.state = if run.stopped_by_user {
            RunState::Stopped
        } else if code == 0 {
            RunState::Succeeded
        } else {
            RunState::Failed
        };
        run.view.exit_code = Some(code);
        run.view.ended_at = now();
        run.stopper = None;
        if run.view.state == RunState::Failed
            && let Some(path) = stderr_file
        {
            run.view.stderr_tail = tail(path, STDERR_TAIL);
        }
        tracing::info!(
            tool = %run.view.tool_id,
            run = id,
            exit_code = code,
            stopped_by_user = run.stopped_by_user,
            secs = run.started.elapsed().as_secs(),
            "công cụ kết thúc"
        );
        let view = run.view.clone();
        self.prune();
        Some(view)
    }

    pub fn close(&mut self, id: u64) {
        self.runs.retain(|r| r.view.id != id || r.view.state.is_live());
    }

    pub fn mark_seen(&mut self, id: u64) {
        if let Some(run) = self.get_mut(id) {
            run.view.error_seen = true;
        }
    }

    // data-model.md Run: every live run, plus the last KEEP_FINISHED finished ones; a hidden tool's failure the
    // user has not seen yet is never dropped.
    fn prune(&mut self) {
        let finished: Vec<u64> =
            self.runs.iter().filter(|r| !r.view.state.is_live()).map(|r| r.view.id).collect();
        let drop_before = finished.len().saturating_sub(KEEP_FINISHED);
        let old = &finished[..drop_before];
        self.runs.retain(|r| !old.contains(&r.view.id) || unseen_failure(&r.view));
    }
}

fn unseen_failure(v: &RunView) -> bool {
    v.state == RunState::Failed && !v.console && !v.error_seen
}

// Tool output is UTF-8 when it can be; cmd and older tools write the OEM code page, which only Windows can decode.
pub fn decode(bytes: &[u8], fallback: impl Fn(&[u8]) -> String) -> String {
    match std::str::from_utf8(bytes) {
        Ok(s) => s.to_string(),
        Err(_) => fallback(bytes),
    }
}

pub(crate) fn now() -> Option<String> {
    time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).ok()
}

fn tail(path: &Path, n: usize) -> Vec<String> {
    let Ok(bytes) = std::fs::read(path) else { return Vec::new() };
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|l| l.to_string()).collect()
}
