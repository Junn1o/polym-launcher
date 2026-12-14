use std::io::Read;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

use bytes::Bytes;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Incoming;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::TokioIo;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;

use super::names::{safe_name, unique_path};
use super::worker::{Pending, Shared};
use super::{
    Direction, FileEntry, FileState, OfferFile, OfferView, PeerEntry, PeerRef, State, Transfer, Via,
    WireFile, display, now_secs,
};
use crate::error::LauncherError;

const MAX_FILES: usize = 1000;
const MAX_NAME: usize = 255;
const MAX_OFFER_BYTES: usize = 1024 * 1024;
const SPACE_MARGIN: u64 = 100 * 1024 * 1024;
const INCOMING: &str = ".polym-incoming";

type Resp = Response<Full<Bytes>>;

pub(crate) async fn accept_loop(shared: Arc<Shared>, listener: TcpListener) {
    loop {
        let Ok((stream, peer)) = listener.accept().await else { continue };
        let ip = peer.ip();
        // Checked before any byte is read: outside the VPN range the socket is simply closed.
        if !shared.cfg().range.contains(ip) {
            drop(stream);
            continue;
        }
        let shared = Arc::clone(&shared);
        tokio::spawn(async move {
            let svc = hyper::service::service_fn(move |req| {
                let shared = Arc::clone(&shared);
                async move { Ok::<_, std::convert::Infallible>(handle(shared, ip, req).await) }
            });
            let _ =
                hyper::server::conn::http1::Builder::new().serve_connection(TokioIo::new(stream), svc).await;
        });
    }
}

fn reply(status: StatusCode, body: serde_json::Value) -> Resp {
    Response::builder()
        .status(status)
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(body.to_string())))
        .unwrap()
}

fn code(status: StatusCode, code: &str) -> Resp {
    reply(status, serde_json::json!({ "code": code }))
}

fn received_header(mut r: Resp, n: u64) -> Resp {
    r.headers_mut().insert("polym-received", n.into());
    r
}

async fn handle(shared: Arc<Shared>, ip: IpAddr, req: Request<Incoming>) -> Resp {
    let path: Vec<String> = req.uri().path().trim_matches('/').split('/').map(str::to_string).collect();
    let parts: Vec<&str> = path.iter().map(String::as_str).collect();
    match (req.method().clone(), parts.as_slice()) {
        (Method::POST, ["v1", "offer"]) => offer(shared, ip, req).await,
        (Method::HEAD, ["v1", "transfer", id, index]) => head(&shared, ip, id, index).await,
        (Method::PUT, ["v1", "transfer", id, index]) => {
            let (id, index) = (id.to_string(), index.to_string());
            put(shared, ip, &id, &index, req).await
        }
        (Method::DELETE, ["v1", "transfer", id]) => cancel(&shared, ip, id).await,
        _ => code(StatusCode::NOT_FOUND, "NOT_FOUND"),
    }
}

#[derive(Deserialize)]
struct OfferBody {
    files: Vec<WireFile>,
    #[serde(default)]
    resume_of: Option<String>,
}

fn valid(files: &[WireFile]) -> bool {
    (1..=MAX_FILES).contains(&files.len())
        && files.iter().all(|f| {
            let n = f.name.chars().count();
            (1..=MAX_NAME).contains(&n)
                && f.sha256.len() == 64
                && f.sha256.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        })
}

// Removes an offer from the waiting list however the request ends, the sender hanging up included.
struct OfferGuard<'a> {
    shared: &'a Shared,
    id: u64,
}

impl Drop for OfferGuard<'_> {
    fn drop(&mut self) {
        let left = {
            let mut inner = self.shared.inner.lock().unwrap();
            inner.offers.retain(|p| p.view.id != self.id);
            inner.offers.len()
        };
        self.shared.deps.notify.offers_pending(left);
        self.shared.publish();
    }
}

async fn offer(shared: Arc<Shared>, ip: IpAddr, req: Request<Incoming>) -> Resp {
    let Ok(body) = Limited::new(req.into_body(), MAX_OFFER_BYTES).collect().await else {
        return code(StatusCode::BAD_REQUEST, "BAD_OFFER");
    };
    let Ok(body) = serde_json::from_slice::<OfferBody>(&body.to_bytes()) else {
        return code(StatusCode::BAD_REQUEST, "BAD_OFFER");
    };
    if !valid(&body.files) {
        return code(StatusCode::BAD_REQUEST, "BAD_OFFER");
    }
    let Some(sender) = shared.peer_by_ip(ip).await else {
        return code(StatusCode::FORBIDDEN, "UNKNOWN_SENDER");
    };
    if shared.inner.lock().unwrap().offers.len() >= shared.cfg().max_offers {
        return code(StatusCode::SERVICE_UNAVAILABLE, "BUSY");
    }

    // A continuation only counts when the same machine offers exactly the same files.
    let resumed = body.resume_of.as_deref().and_then(|id| {
        let mut inner = shared.inner.lock().unwrap();
        let live = inner.live(id)?;
        let same = live.t.direction == Direction::Receive
            && live.t.peer.peer_id == sender.peer_id
            && live.t.files.iter().map(FileEntry::wire).eq(body.files.iter().cloned());
        (same && !live.t.state.is_final()).then(|| live.t.clone())
    });
    let root =
        resumed.as_ref().and_then(|t| t.root.clone()).unwrap_or_else(|| shared.deps.settings.receive_root());
    let received: Vec<u64> = match &resumed {
        Some(t) => (0..t.files.len()).map(|i| have(t, i)).collect(),
        None => vec![0; body.files.len()],
    };
    let total: u64 = body.files.iter().map(|f| f.size).sum();
    let remaining = total - received.iter().sum::<u64>();

    let _ = std::fs::create_dir_all(&root);
    match shared.deps.os.free_space(&root) {
        Ok(free) if free < remaining.saturating_add(SPACE_MARGIN) => {
            return code(StatusCode::INSUFFICIENT_STORAGE, "NO_SPACE");
        }
        _ => {}
    }

    let (tx, rx) = tokio::sync::oneshot::channel();
    let id = {
        let mut inner = shared.inner.lock().unwrap();
        inner.next_offer += 1;
        let id = inner.next_offer;
        let view = OfferView {
            id,
            user_name: sender.display_name().to_string(),
            peer_name: sender.peer_name.clone(),
            files: body.files.iter().map(|f| OfferFile { name: f.name.clone(), size: f.size }).collect(),
            total,
            remaining,
            resume: resumed.is_some(),
            deadline: now_secs() + shared.cfg().offer_timeout.as_secs(),
        };
        inner.offers.push(Pending { view, reply: Some(tx) });
        id
    };
    let guard = OfferGuard { shared: &shared, id };
    let (view, count) = {
        let inner = shared.inner.lock().unwrap();
        (inner.offers.iter().find(|p| p.view.id == id).map(|p| p.view.clone()), inner.offers.len())
    };
    if let Some(v) = view {
        shared.deps.notify.offer_arrived(&v);
    }
    shared.deps.notify.offers_pending(count);
    shared.publish();

    let answer = tokio::time::timeout(shared.cfg().offer_timeout, rx).await;
    drop(guard);
    let accepted = matches!(answer, Ok(Ok(true)));
    if !accepted {
        if let Some(t) = &resumed {
            // Turning down a continuation ends it: the partial data is not kept any longer (FR-024).
            discard(&shared, t, State::Declined);
        }
        tracing::info!(target: "polym_core::transfer", files = body.files.len(), bytes = total, result = "declined", "lời mời nhận file");
        let what = if answer.is_err() { "TIMEOUT" } else { "DECLINED" };
        return code(StatusCode::FORBIDDEN, what);
    }

    let t = match resumed {
        Some(mut t) => {
            t.state = State::Receiving;
            t.error = None;
            t.peer.ip = sender.ip.clone();
            t
        }
        None => new_incoming(&sender, &body.files, root),
    };
    let incoming = t.root.clone().unwrap_or_default().join(INCOMING);
    let _ = std::fs::create_dir_all(incoming.join(&t.id));
    let _ = shared.deps.os.hide(&incoming);
    let tid = t.id.clone();
    shared.add(t);
    if let Some(l) = shared.inner.lock().unwrap().live(&tid) {
        l.last_data = Instant::now();
    }
    reply(StatusCode::OK, serde_json::json!({ "transfer_id": tid, "received": received }))
}

fn new_incoming(sender: &PeerEntry, files: &[WireFile], root: PathBuf) -> Transfer {
    let mut t = Transfer {
        id: uuid::Uuid::new_v4().to_string(),
        direction: Direction::Receive,
        via: Via::Direct,
        peer: PeerRef::from(sender),
        files: files.iter().map(|f| FileEntry::new(&f.name, f.size, &f.sha256)).collect(),
        root: Some(root),
        state: State::Receiving,
        error: None,
        updated_at: 0,
        remote_id: None,
    };
    t.touch();
    t
}

fn part_path(t: &Transfer, index: usize) -> PathBuf {
    t.root.clone().unwrap_or_default().join(INCOMING).join(&t.id).join(format!("{index}.part"))
}

// Bytes the receiver holds of file `index`: all of it once saved, else what the partial file has.
pub(crate) fn have(t: &Transfer, index: usize) -> u64 {
    let f = &t.files[index];
    match f.state {
        FileState::Done => f.size,
        FileState::Failed => 0,
        _ => std::fs::metadata(part_path(t, index)).map(|m| m.len()).unwrap_or(0),
    }
}

pub(crate) fn remove_partial(t: &Transfer) {
    if t.direction == Direction::Receive
        && let Some(root) = &t.root
    {
        let _ = std::fs::remove_dir_all(root.join(INCOMING).join(&t.id));
    }
}

fn discard(shared: &Shared, t: &Transfer, state: State) {
    remove_partial(t);
    shared.update(&t.id, |l| l.t.state = state);
}

// The transfer, if this source may touch it: same address, or the same machine at a new address.
async fn owned(shared: &Shared, ip: IpAddr, id: &str) -> Option<Transfer> {
    let t = {
        let mut inner = shared.inner.lock().unwrap();
        let l = inner.live(id)?;
        (l.t.direction == Direction::Receive).then(|| l.t.clone())?
    };
    if t.peer.ip == ip.to_string() {
        return Some(t);
    }
    let p = shared.peer_by_ip(ip).await?;
    (p.peer_id == t.peer.peer_id).then_some(t)
}

async fn head(shared: &Shared, ip: IpAddr, id: &str, index: &str) -> Resp {
    let (Some(t), Ok(i)) = (owned(shared, ip, id).await, index.parse::<usize>()) else {
        return code(StatusCode::NOT_FOUND, "NOT_FOUND");
    };
    if i >= t.files.len() {
        return code(StatusCode::NOT_FOUND, "NOT_FOUND");
    }
    let mut r = received_header(code(StatusCode::OK, "OK"), have(&t, i));
    if t.files[i].state == FileState::Done {
        r.headers_mut().insert("polym-done", 1.into());
    }
    r
}

async fn cancel(shared: &Shared, ip: IpAddr, id: &str) -> Resp {
    let Some(t) = owned(shared, ip, id).await else { return code(StatusCode::NOT_FOUND, "NOT_FOUND") };
    if let Some(l) = shared.inner.lock().unwrap().live(id) {
        l.cancel.store(true, Ordering::SeqCst);
    }
    discard(shared, &t, State::Cancelled);
    tracing::info!(target: "polym_core::transfer", files = t.files.len(), bytes = t.total(), result = "cancelled", "nhận file");
    Response::builder().status(StatusCode::NO_CONTENT).body(Full::new(Bytes::new())).unwrap()
}

// "bytes <start>-<end>/<size>" or "bytes */<size>" for an empty file.
fn content_range(v: &str) -> Option<(u64, u64)> {
    let rest = v.strip_prefix("bytes ")?;
    let (range, size) = rest.split_once('/')?;
    let size: u64 = size.parse().ok()?;
    if range == "*" {
        return Some((0, size));
    }
    let (start, _) = range.split_once('-')?;
    Some((start.parse().ok()?, size))
}

async fn put(shared: Arc<Shared>, ip: IpAddr, id: &str, index: &str, req: Request<Incoming>) -> Resp {
    let (Some(t), Ok(i)) = (owned(&shared, ip, id).await, index.parse::<usize>()) else {
        return code(StatusCode::NOT_FOUND, "NOT_FOUND");
    };
    if t.state.is_final() {
        return code(StatusCode::GONE, "GONE");
    }
    if t.state == State::Interrupted {
        return code(StatusCode::GONE, "GONE");
    }
    let Some(file) = t.files.get(i).cloned() else { return code(StatusCode::NOT_FOUND, "NOT_FOUND") };
    if file.state == FileState::Done {
        let name =
            file.saved_as.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string());
        return reply(StatusCode::OK, serde_json::json!({ "saved_as": name }));
    }
    let range = req.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(content_range);
    let Some((start, size)) = range else { return code(StatusCode::BAD_REQUEST, "BAD_RANGE") };
    if size != file.size {
        return code(StatusCode::BAD_REQUEST, "BAD_RANGE");
    }
    let Some((cancel_flag, writer)) =
        shared.inner.lock().unwrap().live(id).map(|l| (l.cancel.clone(), l.writer.clone()))
    else {
        return code(StatusCode::NOT_FOUND, "NOT_FOUND");
    };
    let part = part_path(&t, i);
    // Bumping the generation stops an older stalled PUT before we size the partial file.
    let (generation, held) = {
        let mut g = writer.lock().await;
        *g += 1;
        (*g, std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0))
    };
    if start != held {
        return received_header(code(StatusCode::CONFLICT, "OFFSET"), held);
    }
    shared.update(id, |l| {
        l.t.state = State::Receiving;
        l.t.files[i].state = FileState::Transferring;
        l.t.files[i].done_bytes = held;
        l.last_data = Instant::now();
    });

    let mut hasher = match rehash(&part, held) {
        Ok(h) => h,
        Err(_) => return code(StatusCode::INTERNAL_SERVER_ERROR, "WRITE_FAILED"),
    };
    if let Some(dir) = part.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut out = match tokio::fs::OpenOptions::new().create(true).append(true).open(&part).await {
        Ok(f) => f,
        Err(_) => return code(StatusCode::INTERNAL_SERVER_ERROR, "WRITE_FAILED"),
    };
    let mut got = held;
    let mut body = req.into_body();
    while let Some(frame) = body.frame().await {
        if cancel_flag.load(Ordering::SeqCst) {
            return code(StatusCode::GONE, "GONE");
        }
        let Ok(frame) = frame else { break };
        let Ok(data) = frame.into_data() else { continue };
        if got + data.len() as u64 > size {
            return code(StatusCode::BAD_REQUEST, "BAD_RANGE");
        }
        let current = writer.lock().await;
        if *current != generation {
            return code(StatusCode::CONFLICT, "SUPERSEDED");
        }
        let written = match out.write_all(&data).await {
            Ok(()) => out.flush().await,
            Err(e) => Err(e),
        };
        drop(current);
        if let Err(e) = written {
            let full = e.kind() == std::io::ErrorKind::StorageFull;
            return code(
                if full { StatusCode::INSUFFICIENT_STORAGE } else { StatusCode::INTERNAL_SERVER_ERROR },
                if full { "NO_SPACE" } else { "WRITE_FAILED" },
            );
        }
        hasher.update(&data);
        got += data.len() as u64;
        let mut inner = shared.inner.lock().unwrap();
        if let Some(l) = inner.live(id) {
            l.t.files[i].done_bytes = got;
            l.last_data = Instant::now();
            let done = l.t.done();
            l.meter.record(done);
        }
        drop(inner);
        shared.progress();
    }
    let _ = out.flush().await;
    drop(out);
    if *writer.lock().await != generation {
        return code(StatusCode::CONFLICT, "SUPERSEDED");
    }
    if got < size {
        // The sender went away mid-file; what arrived stays for the next attempt.
        shared.update(id, |l| l.t.state = State::Reconnecting);
        return received_header(code(StatusCode::BAD_REQUEST, "INCOMPLETE"), got);
    }

    let digest = hex(&hasher.finalize());
    if digest != file.sha256 {
        let _ = std::fs::remove_file(&part);
        finish_file(&shared, id, i, Err(LauncherError::P2pHashMismatch));
        return code(StatusCode::UNPROCESSABLE_ENTITY, "HASH_MISMATCH");
    }
    let folder = t.root.clone().unwrap_or_default().join(safe_name(&t.peer.user_name));
    let saved = std::fs::create_dir_all(&folder).and_then(|_| {
        let target = unique_path(&folder, &safe_name(&file.name), |p| p.exists());
        std::fs::rename(&part, &target).map(|_| target)
    });
    match saved {
        Ok(target) => {
            let name = target.file_name().map(|n| n.to_string_lossy().to_string());
            finish_file(&shared, id, i, Ok(target));
            reply(StatusCode::OK, serde_json::json!({ "saved_as": name }))
        }
        Err(_) => {
            finish_file(&shared, id, i, Err(LauncherError::P2pNoSpace));
            code(StatusCode::INTERNAL_SERVER_ERROR, "WRITE_FAILED")
        }
    }
}

fn rehash(part: &Path, held: u64) -> std::io::Result<Sha256> {
    let mut h = Sha256::new();
    if held == 0 {
        return Ok(h);
    }
    let mut f = std::fs::File::open(part)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(h);
        }
        h.update(&buf[..n]);
    }
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

// Records the end of one file and, when every file has ended, the end of the transfer.
fn finish_file(shared: &Shared, id: &str, i: usize, result: Result<PathBuf, LauncherError>) {
    let Some(t) = shared.update(id, |l| {
        let f = &mut l.t.files[i];
        match &result {
            Ok(p) => {
                f.state = FileState::Done;
                f.saved_as = Some(p.clone());
                f.done_bytes = f.size;
            }
            Err(e) => {
                f.state = FileState::Failed;
                f.error = Some(*e);
                f.done_bytes = 0;
            }
        }
        if l.t.files.iter().all(|f| matches!(f.state, FileState::Done | FileState::Failed)) {
            l.t.state = State::Done;
        }
    }) else {
        return;
    };
    if t.state != State::Done {
        return;
    }
    remove_partial(&t);
    let saved: Vec<&FileEntry> = t.files.iter().filter(|f| f.state == FileState::Done).collect();
    tracing::info!(
        target: "polym_core::transfer",
        files = t.files.len(),
        saved = saved.len(),
        bytes = t.total(),
        result = "done",
        "nhận file"
    );
    if let Some(dir) = saved.first().and_then(|f| f.saved_as.as_ref()).and_then(|p| p.parent()) {
        shared.deps.notify.received(display(&t.peer.user_name, ""), saved.len(), dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_content_range() {
        assert_eq!(content_range("bytes 0-99/100"), Some((0, 100)));
        assert_eq!(content_range("bytes 50-99/100"), Some((50, 100)));
        assert_eq!(content_range("bytes */0"), Some((0, 0)));
        assert_eq!(content_range("bytes x-1/2"), None);
        assert_eq!(content_range("50-99/100"), None);
    }

    #[test]
    fn hex_is_lowercase() {
        assert_eq!(hex(&[0, 15, 255]), "000fff");
    }
}
