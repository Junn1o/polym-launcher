use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::WireFile;
use super::names::{safe_name, unique_path};
use super::server::hex;
use crate::error::LauncherError;

pub const META: &str = "polym-meta.json";
const INBOX: &str = "_inbox";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetaFrom {
    pub user_id: String,
    pub name: String,
    pub email: String,
    pub peer_name: String,
}

// data-model.md "Hộp thư": written last, so a batch without it is still being copied (or was abandoned).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    pub version: u32,
    pub from: MetaFrom,
    pub sent_at: String,
    pub files: Vec<WireFile>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub id: String,
    pub dir: PathBuf,
    pub meta: Meta,
}

pub fn user_dir(share: &Path, user_id: &str) -> PathBuf {
    share.join(INBOX).join(safe_name(user_id))
}

pub fn batch_id(now: time::OffsetDateTime) -> String {
    let fmt = time::macros::format_description!("[year][month][day]T[hour][minute][second]Z");
    let stamp = now.to_offset(time::UtcOffset::UTC).format(fmt).unwrap_or_default();
    let tail = uuid::Uuid::new_v4().simple().to_string();
    format!("{stamp}-{}", &tail[..8])
}

// Copies `from` to `to` as a fresh file (so the share's age-based cleanup counts from today, research R9),
// returning the SHA-256 of what was written.
fn copy_hashed(from: &Path, to: &Path, progress: &mut dyn FnMut(u64)) -> io::Result<String> {
    let mut src = std::fs::File::open(from)?;
    let mut dst = std::fs::File::options().write(true).create_new(true).open(to)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])?;
        h.update(&buf[..n]);
        progress(n as u64);
    }
    dst.flush()?;
    Ok(hex(&h.finalize()))
}

pub enum Sent {
    Copied(WireFile),
    Failed(LauncherError),
}

// Copies each file into a new batch for `to`, then writes the meta for the files that made it.
pub fn send(
    share: &Path,
    to: &str,
    batch: &str,
    from: MetaFrom,
    sent_at: String,
    files: &[PathBuf],
    progress: &mut dyn FnMut(u64),
) -> Result<Vec<Sent>, LauncherError> {
    let dir = user_dir(share, to).join(batch);
    std::fs::create_dir_all(&dir).map_err(|_| LauncherError::InboxWrite)?;
    let mut out = Vec::new();
    for f in files {
        let raw = f.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let target = unique_path(&dir, &safe_name(&raw), |p| p.exists());
        let name = target.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let size = std::fs::metadata(f).map(|m| m.len());
        match size.and_then(|size| copy_hashed(f, &target, progress).map(|sha| (size, sha))) {
            Ok((size, sha256)) => out.push(Sent::Copied(WireFile { name, size, sha256 })),
            Err(e) => {
                let _ = std::fs::remove_file(&target);
                let read_side = !f.is_file() || std::fs::File::open(f).is_err();
                tracing::warn!(target: "polym_core::transfer", error = %e, "không chép được file vào hộp thư");
                out.push(Sent::Failed(if read_side {
                    LauncherError::P2pFileRead
                } else {
                    LauncherError::InboxWrite
                }));
            }
        }
    }
    let files: Vec<WireFile> =
        out.iter().filter_map(|s| if let Sent::Copied(w) = s { Some(w.clone()) } else { None }).collect();
    if files.is_empty() {
        let _ = std::fs::remove_dir_all(&dir);
        return Ok(out);
    }
    let meta = Meta { version: 1, from, sent_at, files };
    let bytes = serde_json::to_vec_pretty(&meta).map_err(|_| LauncherError::InboxWrite)?;
    super::store::write_atomic(&dir.join(META), &bytes).map_err(|_| LauncherError::InboxWrite)?;
    Ok(out)
}

// Batches with a readable version-1 meta, oldest first.
pub fn list(share: &Path, user_id: &str) -> io::Result<Vec<Batch>> {
    let root = user_dir(share, user_id);
    let entries = match std::fs::read_dir(&root) {
        Ok(e) => e,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut out: Vec<Batch> = entries
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let dir = e.path();
            let meta: Meta = serde_json::from_slice(&std::fs::read(dir.join(META)).ok()?).ok()?;
            (meta.version == 1).then(|| Batch { id: e.file_name().to_string_lossy().to_string(), dir, meta })
        })
        .collect();
    out.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

pub enum Saved {
    To(PathBuf),
    // Already taken by another machine of the same user.
    Gone,
}

// Copies one file of a batch into `dest_dir`, checks it, and removes it from the mailbox.
pub fn save(
    batch: &Batch,
    index: usize,
    dest_dir: &Path,
    progress: &mut dyn FnMut(u64),
) -> Result<Saved, LauncherError> {
    let f = &batch.meta.files[index];
    let src = batch.dir.join(safe_name(&f.name));
    if !src.is_file() {
        return Ok(Saved::Gone);
    }
    std::fs::create_dir_all(dest_dir).map_err(|_| LauncherError::P2pNoSpace)?;
    let target = unique_path(dest_dir, &safe_name(&f.name), |p| p.exists());
    let sha = match copy_hashed(&src, &target, progress) {
        Ok(sha) => sha,
        Err(_) if !src.is_file() => {
            let _ = std::fs::remove_file(&target);
            return Ok(Saved::Gone);
        }
        Err(_) => {
            let _ = std::fs::remove_file(&target);
            return Err(LauncherError::P2pNoSpace);
        }
    };
    if sha != f.sha256 {
        let _ = std::fs::remove_file(&target);
        return Err(LauncherError::InboxHashMismatch);
    }
    let _ = std::fs::remove_file(&src);
    Ok(Saved::To(target))
}

// Drops the batch once none of its files is left; the user's own folder always stays (001 FR-055).
pub fn finish(batch: &Batch) {
    let left = batch.meta.files.iter().any(|f| batch.dir.join(safe_name(&f.name)).is_file());
    if !left {
        let _ = std::fs::remove_file(batch.dir.join(META));
        let _ = std::fs::remove_dir_all(&batch.dir);
    }
}
