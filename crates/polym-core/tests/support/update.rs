use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use bytes::Bytes;
use polym_core::error::LauncherError;
use polym_core::flow::state::Snapshot;
use polym_core::update::{
    Body, FetchStart, Installer, Target, UpdateConfig, UpdateDeps, UpdateHandle, UpdateOs, UpdateSource,
    UpdateView, build,
};
use semver::Version;
use tokio::sync::watch;
use url::Url;

pub fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/update").join(name)).unwrap()
}

pub fn fixture_text(name: &str) -> String {
    String::from_utf8(fixture(name)).unwrap().trim().to_string()
}

pub const FILE: &str = "Polym_1.3.0_x64-setup.exe";

pub fn manifest(version: &str, min: &str, signature: &str) -> Vec<u8> {
    let url = Url::parse(&format!("http://gw/release/{FILE}")).unwrap();
    let rpm = Url::parse("http://gw/release/polym.rpm").unwrap();
    build(version, min, "ghi chú", Some((url, signature.into())), Some(rpm)).unwrap().into_bytes()
}

pub fn good_manifest(version: &str, min: &str) -> Vec<u8> {
    manifest(version, min, &fixture_text("sample.bin.sig"))
}

pub struct FakeSource {
    pub manifest: Mutex<Result<Vec<u8>, LauncherError>>,
    pub package: Mutex<Vec<u8>>,
    // Fails the body after this many bytes, once.
    pub cut_after: Mutex<Option<usize>>,
    pub ignore_range: AtomicBool,
    pub froms: Mutex<Vec<u64>>,
    pub manifest_calls: AtomicUsize,
    pub chunk_delay: Mutex<Duration>,
}

impl FakeSource {
    pub fn new(manifest: Vec<u8>) -> Arc<Self> {
        Arc::new(Self {
            manifest: Mutex::new(Ok(manifest)),
            package: Mutex::new(fixture("sample.bin")),
            cut_after: Mutex::new(None),
            ignore_range: AtomicBool::new(false),
            froms: Mutex::new(Vec::new()),
            manifest_calls: AtomicUsize::new(0),
            chunk_delay: Mutex::new(Duration::ZERO),
        })
    }

    pub fn set_manifest(&self, m: Result<Vec<u8>, LauncherError>) {
        *self.manifest.lock().unwrap() = m;
    }

    pub fn calls(&self) -> usize {
        self.manifest_calls.load(Ordering::SeqCst)
    }
}

struct ChunkBody {
    chunks: Vec<Bytes>,
    fail_at_end: bool,
    delay: Duration,
}

#[async_trait]
impl Body for ChunkBody {
    async fn chunk(&mut self) -> Result<Option<Bytes>, LauncherError> {
        if !self.delay.is_zero() {
            tokio::time::sleep(self.delay).await;
        }
        if self.chunks.is_empty() {
            return if self.fail_at_end { Err(LauncherError::NoNetwork) } else { Ok(None) };
        }
        Ok(Some(self.chunks.remove(0)))
    }
}

#[async_trait]
impl UpdateSource for FakeSource {
    async fn manifest(&self) -> Result<Vec<u8>, LauncherError> {
        self.manifest_calls.fetch_add(1, Ordering::SeqCst);
        self.manifest.lock().unwrap().clone()
    }

    async fn size(&self, _url: &Url) -> Result<u64, LauncherError> {
        Ok(self.package.lock().unwrap().len() as u64)
    }

    async fn fetch(&self, _url: &Url, from: u64) -> Result<(FetchStart, Box<dyn Body>), LauncherError> {
        self.froms.lock().unwrap().push(from);
        let data = self.package.lock().unwrap().clone();
        let (start, from) = if self.ignore_range.load(Ordering::SeqCst) || from == 0 {
            (if from == 0 { FetchStart::Partial } else { FetchStart::Full }, 0)
        } else if from as usize >= data.len() {
            (FetchStart::Complete, from as usize)
        } else {
            (FetchStart::Partial, from as usize)
        };
        let mut rest = data[from.min(data.len())..].to_vec();
        let cut = self.cut_after.lock().unwrap().take();
        let fail_at_end = cut.is_some_and(|n| n < rest.len());
        if let Some(n) = cut {
            rest.truncate(n);
        }
        let chunks = rest.chunks(100).map(Bytes::copy_from_slice).collect();
        let delay = *self.chunk_delay.lock().unwrap();
        Ok((start, Box::new(ChunkBody { chunks, fail_at_end, delay })))
    }
}

pub struct FakeOs {
    pub free: AtomicU64,
}

impl UpdateOs for FakeOs {
    fn free_space(&self, _dir: &Path) -> std::io::Result<u64> {
        Ok(self.free.load(Ordering::SeqCst))
    }
}

#[derive(Default)]
pub struct FakeInstaller {
    pub calls: Mutex<Vec<(String, PathBuf)>>,
    pub fail: AtomicBool,
}

#[async_trait]
impl Installer for FakeInstaller {
    async fn install(&self, version: &Version, package: &Path) -> Result<(), LauncherError> {
        self.calls.lock().unwrap().push((version.to_string(), package.to_path_buf()));
        if self.fail.load(Ordering::SeqCst) { Err(LauncherError::ServerError) } else { Ok(()) }
    }
}

pub struct Rig {
    pub handle: UpdateHandle,
    pub view: watch::Receiver<UpdateView>,
    pub net: watch::Sender<Snapshot>,
    pub source: Arc<FakeSource>,
    pub os: Arc<FakeOs>,
    pub installer: Arc<FakeInstaller>,
    pub dir: PathBuf,
    _tmp: tempfile::TempDir,
}

pub struct RigOpts {
    pub current: &'static str,
    pub target: Target,
    pub period: Duration,
    pub retry: Duration,
    pub connected: bool,
}

impl Default for RigOpts {
    fn default() -> Self {
        Self {
            current: "1.2.0",
            target: Target::Windows,
            period: Duration::from_secs(3600),
            retry: Duration::from_secs(3600),
            connected: true,
        }
    }
}

pub fn rig(source: Arc<FakeSource>, opts: RigOpts) -> Rig {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("updates");
    std::fs::create_dir_all(&dir).unwrap();
    rig_in(source, opts, tmp, dir)
}

pub fn rig_in(source: Arc<FakeSource>, opts: RigOpts, tmp: tempfile::TempDir, dir: PathBuf) -> Rig {
    let os = Arc::new(FakeOs { free: AtomicU64::new(u64::MAX) });
    let installer = Arc::new(FakeInstaller::default());
    let mut cfg = UpdateConfig::new(dir.clone(), Version::parse(opts.current).unwrap());
    cfg.target = opts.target;
    cfg.pubkey = fixture_text("test.pub");
    cfg.period = opts.period;
    cfg.retry = opts.retry;
    let deps = UpdateDeps { source: source.clone(), os: os.clone(), installer: installer.clone() };
    let snap =
        if opts.connected { super::transfer::connected("100.89.0.2") } else { super::transfer::offline() };
    let (net, rx) = watch::channel(snap);
    let handle = UpdateHandle::spawn(cfg, deps, rx);
    let view = handle.view();
    Rig { handle, view, net, source, os, installer, dir, _tmp: tmp }
}

pub async fn wait(
    view: &mut watch::Receiver<UpdateView>,
    what: &str,
    f: impl Fn(&UpdateView) -> bool,
) -> UpdateView {
    let r = tokio::time::timeout(Duration::from_secs(10), async {
        loop {
            {
                let v = view.borrow_and_update();
                if f(&v) {
                    return v.clone();
                }
            }
            view.changed().await.unwrap();
        }
    })
    .await;
    r.unwrap_or_else(|_| panic!("timed out waiting for {what}: {:?}", view.borrow()))
}
