use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tokio::io::AsyncWriteExt;

use super::{FetchStart, Package, UpdateOs, UpdateSource, verify};
use crate::error::LauncherError;

pub const SPARE: u64 = 50 * 1024 * 1024;
const PROGRESS_EVERY: Duration = Duration::from_millis(250);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadError {
    Network,
    DiskFull { needed: u64 },
    Signature,
    Disk,
}

impl DownloadError {
    pub fn code(&self) -> LauncherError {
        match self {
            Self::Network | Self::Disk => LauncherError::UpdateDownload,
            Self::DiskFull { .. } => LauncherError::UpdateDiskFull,
            Self::Signature => LauncherError::UpdateSignature,
        }
    }
}

// Keeps only `keep` under the updates folder; older versions are removed.
pub fn prune(dir: &Path, keep: Option<&str>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        if keep.is_some_and(|k| e.file_name() == k) {
            continue;
        }
        let p = e.path();
        let r = if p.is_dir() { std::fs::remove_dir_all(&p) } else { std::fs::remove_file(&p) };
        if let Err(err) = r {
            tracing::warn!(error = %err, "không xoá được bản cập nhật cũ");
        }
    }
}

pub fn package_path(dir: &Path, version: &str, pkg: &Package) -> PathBuf {
    dir.join(version).join(&pkg.file_name)
}

fn part_path(p: &Path) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(".part");
    PathBuf::from(s)
}

async fn verified(path: &Path, pubkey: &str, sig: &str) -> Result<(), DownloadError> {
    let bytes = tokio::fs::read(path).await.map_err(|_| DownloadError::Disk)?;
    verify(pubkey, sig, &bytes).map_err(|e| {
        tracing::warn!(error = %e, "chữ ký gói cập nhật không hợp lệ");
        DownloadError::Signature
    })
}

pub struct Job<'a> {
    pub dir: &'a Path,
    pub version: &'a str,
    pub package: &'a Package,
    pub pubkey: &'a str,
    pub source: &'a dyn UpdateSource,
    pub os: &'a dyn UpdateOs,
}

// research R5: resumes a `.part` file with Range, verifies the signature as soon as every byte is there.
pub async fn run(
    job: Job<'_>,
    progress: &(dyn Fn(u64, u64) + Send + Sync),
) -> Result<PathBuf, DownloadError> {
    prune(job.dir, Some(job.version));
    let target = package_path(job.dir, job.version, job.package);
    let vdir = target.parent().expect("version folder").to_path_buf();
    let result = fetch_and_verify(&job, &target, &vdir, progress).await;
    if result == Err(DownloadError::Signature) {
        let _ = std::fs::remove_dir_all(&vdir);
    }
    result.map(|_| target)
}

async fn fetch_and_verify(
    job: &Job<'_>,
    target: &Path,
    vdir: &Path,
    progress: &(dyn Fn(u64, u64) + Send + Sync),
) -> Result<(), DownloadError> {
    if target.exists() {
        return verified(target, job.pubkey, &job.package.signature).await;
    }
    tokio::fs::create_dir_all(vdir).await.map_err(|_| DownloadError::Disk)?;
    let part = part_path(target);
    let mut have = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    let url = &job.package.url;
    let total = job.source.size(url).await.map_err(|_| DownloadError::Network)?;
    if have > total {
        have = 0;
    }
    if have < total {
        let needed = total - have + SPARE;
        let free = job.os.free_space(vdir).map_err(|_| DownloadError::Disk)?;
        if free < needed {
            return Err(DownloadError::DiskFull { needed: total + SPARE });
        }
        tracing::info!(from = have, total, "tải gói cập nhật");
        let (start, mut body) = job.source.fetch(url, have).await.map_err(|_| DownloadError::Network)?;
        if start != FetchStart::Complete {
            if start == FetchStart::Full {
                have = 0;
            }
            let mut file = tokio::fs::OpenOptions::new()
                .create(true)
                .write(true)
                .append(have > 0)
                .truncate(have == 0)
                .open(&part)
                .await
                .map_err(|_| DownloadError::Disk)?;
            let mut last = Instant::now();
            progress(have, total);
            loop {
                let chunk = body.chunk().await.map_err(|_| DownloadError::Network);
                let chunk = match chunk {
                    Ok(Some(c)) => c,
                    Ok(None) => break,
                    Err(e) => {
                        let _ = file.flush().await;
                        return Err(e);
                    }
                };
                file.write_all(&chunk).await.map_err(|_| DownloadError::Disk)?;
                have += chunk.len() as u64;
                if last.elapsed() >= PROGRESS_EVERY {
                    progress(have, total);
                    last = Instant::now();
                }
            }
            file.flush().await.map_err(|_| DownloadError::Disk)?;
        }
    }
    let len = tokio::fs::metadata(&part).await.map(|m| m.len()).unwrap_or(0);
    if len != total {
        tracing::warn!(len, total, "gói cập nhật tải chưa đủ");
        if len > total {
            let _ = tokio::fs::remove_file(&part).await;
        }
        return Err(DownloadError::Network);
    }
    progress(total, total);
    tokio::fs::rename(&part, target).await.map_err(|_| DownloadError::Disk)?;
    verified(target, job.pubkey, &job.package.signature).await?;
    tracing::info!(version = job.version, "đã tải và kiểm chữ ký gói cập nhật");
    Ok(())
}
