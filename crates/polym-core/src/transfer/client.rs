use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use bytes::Bytes;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use super::server::hex;
use super::worker::Shared;
use super::{
    Direction, FileEntry, FileState, PeerEntry, PeerRef, State, Transfer, TransferId, Via, WireFile,
};
use crate::error::LauncherError;

const CHUNK: usize = 256 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);

// Waits between attempts to reach the receiver again: 2, 4, 8, 16, then every 30 seconds.
pub fn retry_delay(attempt: u32) -> Duration {
    Duration::from_secs(match attempt {
        0 => 2,
        1 => 4,
        2 => 8,
        3 => 16,
        _ => 30,
    })
}

fn http(shared: &Shared) -> reqwest::Client {
    reqwest::Client::builder()
        .connect_timeout(CONNECT_TIMEOUT)
        .read_timeout(shared.cfg().offer_timeout + Duration::from_secs(15))
        .tcp_keepalive(Duration::from_secs(15))
        .build()
        .expect("reqwest client")
}

fn base(shared: &Shared, ip: &str) -> String {
    format!("http://{ip}:{}/v1", shared.cfg().peer_port)
}

fn describe(path: &Path) -> Result<FileEntry, LauncherError> {
    let meta = std::fs::metadata(path).map_err(|_| LauncherError::P2pFileRead)?;
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "file".into());
    let mut f = FileEntry::new(&name, meta.len(), "");
    f.path = Some(path.to_path_buf());
    f.modified = meta.modified().ok();
    Ok(f)
}

pub(crate) async fn send(
    shared: &Arc<Shared>,
    peer_id: &str,
    paths: Vec<PathBuf>,
) -> Result<TransferId, LauncherError> {
    let peer = shared
        .peers(false)
        .await
        .ok()
        .and_then(|ps| ps.into_iter().find(|p| p.peer_id == peer_id))
        .ok_or(LauncherError::P2pUnreachable)?;
    start(shared, &peer, paths)
}

fn start(shared: &Arc<Shared>, peer: &PeerEntry, paths: Vec<PathBuf>) -> Result<TransferId, LauncherError> {
    if paths.is_empty() {
        return Err(LauncherError::P2pFileRead);
    }
    let files = paths
        .iter()
        .map(|p| {
            describe(p).unwrap_or_else(|e| {
                let mut f = FileEntry::new(
                    &p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
                    0,
                    "",
                );
                f.path = Some(p.clone());
                f.state = FileState::Failed;
                f.error = Some(e);
                f
            })
        })
        .collect();
    let mut t = Transfer {
        id: uuid::Uuid::new_v4().to_string(),
        direction: Direction::Send,
        via: Via::Direct,
        peer: PeerRef::from(peer),
        files,
        root: None,
        state: State::Preparing,
        error: None,
        updated_at: 0,
        remote_id: None,
    };
    t.touch();
    let id = t.id.clone();
    shared.add(t);
    tokio::spawn(run(Arc::clone(shared), id.clone(), false));
    Ok(id)
}

pub(crate) async fn retry_file(
    shared: &Arc<Shared>,
    id: &str,
    index: usize,
) -> Result<TransferId, LauncherError> {
    let (peer_id, path) = {
        let mut inner = shared.inner.lock().unwrap();
        let l = inner.live(id).ok_or(LauncherError::P2pUnreachable)?;
        let f = l.t.files.get(index).ok_or(LauncherError::P2pFileRead)?;
        (l.t.peer.peer_id.clone(), f.path.clone().ok_or(LauncherError::P2pFileRead)?)
    };
    send(shared, &peer_id, vec![path]).await
}

pub(crate) async fn resume(shared: &Arc<Shared>, id: &str) -> Result<(), LauncherError> {
    let ok = {
        let mut inner = shared.inner.lock().unwrap();
        match inner.live(id) {
            Some(l) if l.t.direction == Direction::Send && l.t.state == State::Interrupted => {
                l.cancel.store(false, Ordering::SeqCst);
                true
            }
            _ => false,
        }
    };
    if !ok {
        return Err(LauncherError::P2pInterrupted);
    }
    tokio::spawn(run(Arc::clone(shared), id.to_string(), true));
    Ok(())
}

pub(crate) async fn cancel(shared: &Arc<Shared>, id: &str) {
    let t = {
        let mut inner = shared.inner.lock().unwrap();
        let Some(l) = inner.live(id) else { return };
        if l.t.direction != Direction::Send || l.t.state.is_final() {
            return;
        }
        l.cancel.store(true, Ordering::SeqCst);
        l.t.clone()
    };
    if let Some(remote) = &t.remote_id {
        let _ = http(shared).delete(format!("{}/transfer/{remote}", base(shared, &t.peer.ip))).send().await;
    }
    shared.update(id, |l| l.t.state = State::Cancelled);
    tracing::info!(target: "polym_core::transfer", files = t.files.len(), bytes = t.total(), result = "cancelled", "gửi file");
}

fn hash_file(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(hex(&h.finalize()));
        }
        h.update(&buf[..n]);
    }
}

fn snapshot(shared: &Shared, id: &str) -> Option<Transfer> {
    shared.inner.lock().unwrap().live(id).map(|l| l.t.clone())
}

fn cancelled(shared: &Shared, id: &str) -> bool {
    shared.inner.lock().unwrap().live(id).is_none_or(|l| l.cancel.load(Ordering::SeqCst))
}

fn fail(shared: &Shared, id: &str, state: State, e: LauncherError) {
    if let Some(t) = shared.update(id, |l| {
        l.t.state = state;
        l.t.error = Some(e);
    }) {
        tracing::info!(target: "polym_core::transfer", files = t.files.len(), bytes = t.total(), result = e.code(), "gửi file");
    }
}

#[derive(Deserialize)]
struct Accepted {
    transfer_id: String,
    received: Vec<u64>,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

async fn run(shared: Arc<Shared>, id: String, resuming: bool) {
    if !resuming {
        prepare(&shared, &id).await;
    }
    let Some(t) = snapshot(&shared, &id) else { return };
    if t.files.iter().all(|f| f.state == FileState::Failed) {
        let e = t.files.first().and_then(|f| f.error).unwrap_or(LauncherError::P2pFileRead);
        return fail(&shared, &id, State::Failed, e);
    }

    // The machine may have a new address since the transfer started.
    let ip = match shared.peers(true).await {
        Ok(ps) => ps.into_iter().find(|p| p.peer_id == t.peer.peer_id).map(|p| p.ip),
        Err(_) => None,
    };
    let Some(ip) = ip.or_else(|| (!resuming).then(|| t.peer.ip.clone())) else {
        return fail(&shared, &id, State::Interrupted, LauncherError::P2pUnreachable);
    };
    shared.update(&id, |l| {
        l.t.state = State::WaitingAccept;
        l.t.error = None;
        l.t.peer.ip = ip.clone();
    });

    let offered: Vec<usize> = t
        .files
        .iter()
        .enumerate()
        .filter(|(_, f)| if resuming { f.offered } else { f.state != FileState::Failed })
        .map(|(i, _)| i)
        .collect();
    let wire: Vec<WireFile> = offered.iter().map(|&i| t.files[i].wire()).collect();
    let mut body = serde_json::json!({ "files": wire });
    if resuming && let Some(r) = &t.remote_id {
        body["resume_of"] = serde_json::Value::String(r.clone());
    }
    let resp = http(&shared).post(format!("{}/offer", base(&shared, &ip))).json(&body).send().await;
    let resp = match resp {
        Ok(r) => r,
        Err(_) => {
            let state = if resuming { State::Interrupted } else { State::Failed };
            return fail(&shared, &id, state, LauncherError::P2pUnreachable);
        }
    };
    let status = resp.status().as_u16();
    if status != 200 {
        let code = resp.json::<Code>().await.map(|c| c.code).unwrap_or_default();
        let (state, e) = match (status, code.as_str()) {
            (403, "DECLINED") => (State::Declined, LauncherError::P2pDeclined),
            (403, "TIMEOUT") => (State::TimedOut, LauncherError::P2pTimeout),
            (404, _) => (State::Failed, LauncherError::P2pOldVersion),
            (503, _) => (State::Failed, LauncherError::P2pBusy),
            (507, _) => (State::Failed, LauncherError::P2pNoSpace),
            _ => (State::Failed, LauncherError::P2pNotReceiving),
        };
        return fail(&shared, &id, state, e);
    }
    let Ok(acc) = resp.json::<Accepted>().await else {
        return fail(&shared, &id, State::Failed, LauncherError::P2pUnreachable);
    };
    shared.update(&id, |l| {
        l.t.remote_id = Some(acc.transfer_id.clone());
        l.t.state = State::Sending;
        for (k, &i) in offered.iter().enumerate() {
            let f = &mut l.t.files[i];
            f.offered = true;
            // An empty file always counts as "0 received", so it is only skipped when this side saw it saved.
            if f.size > 0 && acc.received.get(k).copied() == Some(f.size) && f.state != FileState::Failed {
                f.state = FileState::Done;
            } else if resuming && f.state != FileState::Done {
                f.state = FileState::Pending;
                f.error = None;
            }
            f.done_bytes = acc.received.get(k).copied().unwrap_or(0);
        }
        l.meter.reset();
    });
    tracing::info!(target: "polym_core::transfer", files = offered.len(), result = "accepted", "gửi file");

    for (k, &i) in offered.iter().enumerate() {
        if cancelled(&shared, &id) {
            return;
        }
        let Some(t) = snapshot(&shared, &id) else { return };
        if matches!(t.files[i].state, FileState::Done | FileState::Failed) {
            continue;
        }
        match send_file(&shared, &id, &ip, &acc.transfer_id, k, i).await {
            Ok(()) => {}
            Err(Stop::Interrupted) => {
                return fail(&shared, &id, State::Interrupted, LauncherError::P2pInterrupted);
            }
            Err(Stop::Cancelled) => return,
        }
    }

    let Some(t) = shared.update(&id, |l| {
        let all_failed = l.t.files.iter().all(|f| f.state == FileState::Failed);
        l.t.state = if all_failed { State::Failed } else { State::Done };
        if all_failed {
            l.t.error = l.t.files.iter().find_map(|f| f.error);
        }
    }) else {
        return;
    };
    let failed = t.files.iter().filter(|f| f.state == FileState::Failed).count();
    tracing::info!(target: "polym_core::transfer", files = t.files.len(), failed, bytes = t.total(), result = "done", "gửi file");
}

async fn prepare(shared: &Shared, id: &str) {
    let Some(t) = snapshot(shared, id) else { return };
    for (i, f) in t.files.iter().enumerate() {
        if f.state == FileState::Failed {
            continue;
        }
        let Some(path) = f.path.clone() else { continue };
        let hashed = tokio::task::spawn_blocking(move || hash_file(&path)).await.ok().and_then(|r| r.ok());
        shared.update(id, |l| match hashed {
            Some(h) => l.t.files[i].sha256 = h,
            None => {
                l.t.files[i].state = FileState::Failed;
                l.t.files[i].error = Some(LauncherError::P2pFileRead);
            }
        });
    }
}

enum Stop {
    Interrupted,
    Cancelled,
}

fn mark(shared: &Shared, id: &str, i: usize, f: impl FnOnce(&mut FileEntry)) {
    shared.update(id, |l| f(&mut l.t.files[i]));
}

fn changed(f: &FileEntry) -> bool {
    let Some(path) = &f.path else { return true };
    match std::fs::metadata(path) {
        Ok(m) => m.len() != f.size || m.modified().ok() != f.modified,
        Err(_) => true,
    }
}

// Sends offered file `k` (local index `i`), reconnecting for up to `reconnect_window` when the link drops.
async fn send_file(
    shared: &Arc<Shared>,
    id: &str,
    ip: &str,
    remote: &str,
    k: usize,
    i: usize,
) -> Result<(), Stop> {
    let url = format!("{}/transfer/{remote}/{k}", base(shared, ip));
    let client = http(shared);
    let mut down_since: Option<Instant> = None;
    let mut attempt = 0u32;
    let mut offset = snapshot(shared, id).map(|t| t.files[i].done_bytes).unwrap_or(0);
    loop {
        if cancelled(shared, id) {
            return Err(Stop::Cancelled);
        }
        let Some(t) = snapshot(shared, id) else { return Err(Stop::Cancelled) };
        let file = t.files[i].clone();
        if changed(&file) {
            let e = if file.path.as_ref().is_some_and(|p| p.exists()) {
                LauncherError::P2pFileChanged
            } else {
                LauncherError::P2pFileRead
            };
            mark(shared, id, i, |f| {
                f.state = FileState::Failed;
                f.error = Some(e);
            });
            return Ok(());
        }
        if down_since.is_some() {
            match client.head(&url).send().await {
                Ok(r) if r.status().is_success() => {
                    offset = r
                        .headers()
                        .get("polym-received")
                        .and_then(|v| v.to_str().ok())
                        .and_then(|v| v.parse().ok())
                        .unwrap_or(0);
                    if r.headers().contains_key("polym-done") {
                        mark(shared, id, i, |f| f.state = FileState::Done);
                        return Ok(());
                    }
                }
                Ok(r) if r.status().as_u16() == 404 => return Err(Stop::Interrupted),
                _ => {
                    if wait(shared, id, &mut down_since, &mut attempt).await {
                        continue;
                    }
                    return Err(Stop::Interrupted);
                }
            }
            shared.update(id, |l| l.t.state = State::Sending);
        }
        mark(shared, id, i, |f| {
            f.state = FileState::Transferring;
            f.done_bytes = offset;
        });
        match put(shared, &client, &url, id, i, &file, offset).await {
            Put::Saved(name) => {
                let name = name.unwrap_or(file.name.clone());
                mark(shared, id, i, |f| {
                    f.state = FileState::Done;
                    f.done_bytes = f.size;
                    f.saved_as = Some(PathBuf::from(name));
                });
                return Ok(());
            }
            Put::Failed(e) => {
                mark(shared, id, i, |f| {
                    f.state = FileState::Failed;
                    f.error = Some(e);
                });
                return Ok(());
            }
            Put::Offset(n) => {
                offset = n;
                down_since = None;
            }
            Put::Gone => return Err(Stop::Interrupted),
            Put::Cancelled => return Err(Stop::Cancelled),
            Put::Dropped => {
                shared.update(id, |l| l.t.state = State::Reconnecting);
                if !wait(shared, id, &mut down_since, &mut attempt).await {
                    return Err(Stop::Interrupted);
                }
            }
        }
    }
}

// Sleeps before the next attempt; false once the link has been down for longer than the window.
async fn wait(shared: &Shared, id: &str, down_since: &mut Option<Instant>, attempt: &mut u32) -> bool {
    let since = *down_since.get_or_insert_with(Instant::now);
    if since.elapsed() >= shared.cfg().reconnect_window {
        return false;
    }
    let delay = retry_delay(*attempt).min(shared.cfg().reconnect_window.saturating_sub(since.elapsed()));
    *attempt += 1;
    let step = Duration::from_millis(200);
    let mut slept = Duration::ZERO;
    while slept < delay {
        if cancelled(shared, id) {
            return false;
        }
        tokio::time::sleep(step.min(delay - slept)).await;
        slept += step;
    }
    true
}

enum Put {
    Saved(Option<String>),
    Failed(LauncherError),
    Offset(u64),
    Gone,
    Cancelled,
    Dropped,
}

#[derive(Deserialize)]
struct SavedAs {
    saved_as: Option<String>,
}

async fn put(
    shared: &Arc<Shared>,
    client: &reqwest::Client,
    url: &str,
    id: &str,
    i: usize,
    file: &FileEntry,
    offset: u64,
) -> Put {
    let Some(path) = file.path.clone() else { return Put::Failed(LauncherError::P2pFileRead) };
    let mut f = match tokio::fs::File::open(&path).await {
        Ok(f) => f,
        Err(_) => return Put::Failed(LauncherError::P2pFileRead),
    };
    if f.seek(std::io::SeekFrom::Start(offset)).await.is_err() {
        return Put::Failed(LauncherError::P2pFileRead);
    }
    let range = if file.size == 0 {
        "bytes */0".to_string()
    } else {
        format!("bytes {offset}-{}/{}", file.size - 1, file.size)
    };
    let shared2 = Arc::clone(shared);
    let id2 = id.to_string();
    let stream = futures_util::stream::unfold((f, offset), move |(mut f, sent)| {
        let shared = Arc::clone(&shared2);
        let id = id2.clone();
        async move {
            if cancelled(&shared, &id) {
                return Some((Err(std::io::Error::other("cancelled")), (f, sent)));
            }
            let mut buf = vec![0u8; CHUNK];
            match f.read(&mut buf).await {
                Ok(0) => None,
                Ok(n) => {
                    buf.truncate(n);
                    let sent = sent + n as u64;
                    {
                        let mut inner = shared.inner.lock().unwrap();
                        if let Some(l) = inner.live(&id) {
                            l.t.files[i].done_bytes = sent;
                            let done = l.t.done();
                            l.meter.record(done);
                        }
                    }
                    shared.progress();
                    Some((Ok(Bytes::from(buf)), (f, sent)))
                }
                Err(e) => Some((Err(e), (f, sent))),
            }
        }
    });
    let resp = client
        .put(url)
        .header("content-range", range)
        .header("content-length", file.size - offset)
        .body(reqwest::Body::wrap_stream(stream))
        .send()
        .await;
    let resp = match resp {
        Ok(r) => r,
        Err(_) if cancelled(shared, id) => return Put::Cancelled,
        Err(_) => return Put::Dropped,
    };
    match resp.status().as_u16() {
        200 => Put::Saved(resp.json::<SavedAs>().await.ok().and_then(|s| s.saved_as)),
        409 => Put::Offset(
            resp.headers()
                .get("polym-received")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(0),
        ),
        410 | 404 => Put::Gone,
        422 => Put::Failed(LauncherError::P2pHashMismatch),
        507 => Put::Failed(LauncherError::P2pNoSpace),
        _ => Put::Dropped,
    }
}
