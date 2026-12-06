use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use async_trait::async_trait;
use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::{mpsc, oneshot};

use super::status::{NetbirdStatus, parse_status};
use super::{NetbirdCli, UpEvent, UpExit, UpOutcome, UpRun};
use crate::error::LauncherError;

const STATUS_TIMEOUT: Duration = Duration::from_secs(5);
const DOWN_TIMEOUT: Duration = Duration::from_secs(15);
const OUTPUT_TAIL_BYTES: usize = 4096;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct ProcessNetbirdCli {
    domain: String,
}

impl ProcessNetbirdCli {
    pub fn new(domain: &str) -> Self {
        Self { domain: domain.to_ascii_lowercase() }
    }

    fn command(&self) -> Result<Command, LauncherError> {
        let path = self.locate().ok_or(LauncherError::NetbirdNotInstalled)?;
        let mut cmd = Command::new(path);
        cmd.stdin(Stdio::null()).kill_on_drop(true);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        Ok(cmd)
    }

    async fn run(&self, args: &[&str], timeout: Duration) -> Result<String, LauncherError> {
        let mut cmd = self.command()?;
        cmd.args(args).stdout(Stdio::piped()).stderr(Stdio::piped());
        let out = match tokio::time::timeout(timeout, cmd.output()).await {
            Ok(Ok(out)) => out,
            Ok(Err(e)) => {
                tracing::warn!(?args, error = %e, "không chạy được netbird");
                return Err(LauncherError::NetbirdCliFailed);
            }
            Err(_) => {
                tracing::warn!(?args, "netbird không trả lời kịp");
                return Err(LauncherError::NetbirdCliFailed);
            }
        };
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            tracing::warn!(?args, code = out.status.code(), stderr = %tail(&stderr, 500), "netbird trả lỗi");
            return Err(LauncherError::NetbirdCliFailed);
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

fn candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    #[cfg(windows)]
    {
        if let Some(pf) = std::env::var_os("ProgramFiles") {
            v.push(Path::new(&pf).join("NetBird").join("netbird.exe"));
        }
    }
    #[cfg(not(windows))]
    v.push(PathBuf::from("/usr/bin/netbird"));
    let exe = if cfg!(windows) { "netbird.exe" } else { "netbird" };
    if let Some(path) = std::env::var_os("PATH") {
        v.extend(std::env::split_paths(&path).map(|d| d.join(exe)));
    }
    v
}

fn tail(s: &str, max: usize) -> &str {
    if s.len() <= max {
        return s;
    }
    let mut start = s.len() - max;
    while !s.is_char_boundary(start) {
        start += 1;
    }
    &s[start..]
}

pub fn find_login_url(line: &str, domain: &str) -> Option<String> {
    let start = line.find("https://")?;
    let url: String = line[start..].chars().take_while(|c| !c.is_whitespace()).collect();
    let parsed = url::Url::parse(&url).ok()?;
    (parsed.host_str()?.eq_ignore_ascii_case(domain)).then_some(url)
}

async fn pump(reader: impl AsyncRead + Unpin, lines: mpsc::UnboundedSender<String>) {
    let mut r = BufReader::new(reader).lines();
    while let Ok(Some(line)) = r.next_line().await {
        if lines.send(line).is_err() {
            break;
        }
    }
}

#[async_trait]
impl NetbirdCli for ProcessNetbirdCli {
    fn locate(&self) -> Option<PathBuf> {
        candidates().into_iter().find(|p| p.is_file())
    }

    async fn status(&self) -> Result<NetbirdStatus, LauncherError> {
        let out = self.run(&["status", "--json"], STATUS_TIMEOUT).await?;
        parse_status(&out)
    }

    async fn up(&self, management_url: &str) -> Result<UpRun, LauncherError> {
        let mut cmd = self.command()?;
        cmd.args(["up", "--management-url", management_url]).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = cmd.spawn().map_err(|e| {
            tracing::warn!(error = %e, "không chạy được netbird up");
            LauncherError::NetbirdCliFailed
        })?;
        tracing::info!("đã chạy netbird up");
        let (line_tx, mut line_rx) = mpsc::unbounded_channel();
        let readers = [
            child.stdout.take().map(|o| tokio::spawn(pump(o, line_tx.clone()))),
            child.stderr.take().map(|e| tokio::spawn(pump(e, line_tx.clone()))),
        ];
        drop(line_tx);
        let (events_tx, events_rx) = mpsc::channel(8);
        let (kill_tx, mut kill_rx) = oneshot::channel::<()>();
        let domain = self.domain.clone();
        tokio::spawn(async move {
            let mut output = String::new();
            let mut login_url = None;
            let mut lines_open = true;
            let mut exit = None;
            loop {
                tokio::select! {
                    line = line_rx.recv(), if lines_open => match line {
                        Some(line) => {
                            if login_url.is_none() && let Some(url) = find_login_url(&line, &domain) {
                                login_url = Some(url.clone());
                                let _ = events_tx.send(UpEvent::LoginUrl(url)).await;
                            }
                            output.push_str(&line);
                            output.push('\n');
                            if output.len() > 2 * OUTPUT_TAIL_BYTES {
                                output = tail(&output, OUTPUT_TAIL_BYTES).to_string();
                            }
                        }
                        None => lines_open = false,
                    },
                    status = child.wait(), if exit.is_none() => {
                        exit = Some(match status {
                            Ok(s) if s.success() => UpExit::Ok,
                            Ok(s) => UpExit::Failed(s.code()),
                            Err(_) => UpExit::Failed(None),
                        });
                    },
                    _ = &mut kill_rx, if exit.is_none() => {
                        let _ = child.kill().await;
                        exit = Some(UpExit::Killed);
                    },
                }
                if exit.is_some() && !lines_open {
                    break;
                }
            }
            for r in readers.into_iter().flatten() {
                let _ = r.await;
            }
            let exit = exit.unwrap_or(UpExit::Failed(None));
            tracing::info!(?exit, "netbird up kết thúc");
            let outcome =
                UpOutcome { login_url, exit, output_tail: tail(&output, OUTPUT_TAIL_BYTES).to_string() };
            let _ = events_tx.send(UpEvent::Exited(outcome)).await;
        });
        Ok(UpRun { events: events_rx, kill: kill_tx })
    }

    async fn down(&self) -> Result<(), LauncherError> {
        self.run(&["down"], DOWN_TIMEOUT).await.map(|_| ())
    }

    async fn version(&self) -> Option<String> {
        self.run(&["version"], STATUS_TIMEOUT).await.ok().map(|s| s.trim().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_login_url_on_domain_only() {
        let line = "Please do the SSO login in your browser. If your browser didn't open automatically, use this URL to log in:\n";
        assert_eq!(find_login_url(line, "vpn.junnio.online"), None);
        let line = "https://vpn.junnio.online/oauth2/auth?client_id=netbird&state=x ";
        assert_eq!(
            find_login_url(line, "vpn.junnio.online").as_deref(),
            Some("https://vpn.junnio.online/oauth2/auth?client_id=netbird&state=x")
        );
        assert_eq!(find_login_url("https://evil.example/oauth2", "vpn.junnio.online"), None);
    }

    #[test]
    fn tail_respects_char_boundaries() {
        let s = "ắắắắ";
        let t = tail(s, 4);
        assert!(s.ends_with(t));
        assert!(t.len() <= 4);
    }
}
