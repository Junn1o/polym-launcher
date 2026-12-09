use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::os::windows::io::AsRawHandle;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;

use polym_core::tools::runs::decode;
use polym_core::tools::{LaunchSpec, LogLine, LogStream, Output, ProcessOs, Running, ToolCache, ToolFs};
use tokio::sync::mpsc;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Globalization::{CP_OEMCP, MultiByteToWideChar};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, TerminateJobObject,
};
use windows_sys::Win32::System::Threading::{
    CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME,
};

pub struct WinToolFs;

impl ToolFs for WinToolFs {
    fn read_config(&self, path: &Path) -> io::Result<String> {
        std::fs::read_to_string(path)
    }

    fn exists(&self, path: &Path) -> bool {
        path.is_file()
    }

    fn read_icon(&self, path: &Path, max: u64) -> io::Result<Vec<u8>> {
        if std::fs::metadata(path)?.len() > max {
            return Err(io::ErrorKind::InvalidData.into());
        }
        std::fs::read(path)
    }
}

// research.md R3: the last valid launcher.toml, kept verbatim.
pub struct FileCache {
    pub path: PathBuf,
}

impl ToolCache for FileCache {
    fn load(&self) -> Option<String> {
        std::fs::read_to_string(&self.path).ok()
    }

    fn store(&self, text: &str) -> io::Result<()> {
        if let Some(dir) = self.path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("toml.tmp");
        std::fs::write(&tmp, text)?;
        std::fs::rename(&tmp, &self.path)
    }
}

struct Job(HANDLE);

// The handle is only used for TerminateJobObject, which is safe from any thread.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Drop for Job {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

// research.md R6: the process starts suspended inside its own job, so "Dừng" ends every child it spawned. The job
// has no kill-on-close: closing the launcher leaves the tool running (spec FR-036).
pub struct WinProcessOs;

impl ProcessOs for WinProcessOs {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn Running>, u32> {
        let os_err = |e: io::Error| e.raw_os_error().unwrap_or(0) as u32;
        let mut cmd = Command::new(&spec.program);
        cmd.args(&spec.args)
            .current_dir(&spec.cwd)
            .envs(spec.env.iter().map(|(k, v)| (k, v)))
            .stdin(Stdio::null())
            .creation_flags(CREATE_SUSPENDED | CREATE_NO_WINDOW);
        match &spec.output {
            Output::Piped => {
                cmd.stdout(Stdio::piped()).stderr(Stdio::piped());
            }
            Output::StderrFile(path) => {
                if let Some(dir) = path.parent() {
                    std::fs::create_dir_all(dir).map_err(os_err)?;
                    prune_runs(dir);
                }
                cmd.stdout(Stdio::null()).stderr(File::create(path).map_err(os_err)?);
            }
        }
        let mut child = cmd.spawn().map_err(os_err)?;

        let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        let job = if job.is_null() {
            None
        } else if unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) } == 0 {
            tracing::warn!(error = %io::Error::last_os_error(), "không gán được công cụ vào job, Dừng chỉ dừng tiến trình chính");
            unsafe { CloseHandle(job) };
            None
        } else {
            Some(Arc::new(Job(job)))
        };
        if let Err(e) = resume(child.id()) {
            let _ = child.kill();
            return Err(os_err(e));
        }

        let output = (spec.output == Output::Piped).then(|| {
            let (tx, rx) = mpsc::unbounded_channel();
            if let Some(out) = child.stdout.take() {
                pipe(out, LogStream::Out, tx.clone());
            }
            if let Some(err) = child.stderr.take() {
                pipe(err, LogStream::Err, tx);
            }
            rx
        });
        let pid = child.id();
        Ok(Box::new(WinRunning { child, job, output, pid }))
    }
}

const KEEP_ERR_FILES: usize = 19;

// Keeps the newest stderr files of hidden tools, so the run directory does not grow forever.
fn prune_runs(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<_> = entries
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "err"))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    files.sort();
    let extra = files.len().saturating_sub(KEEP_ERR_FILES);
    for (_, path) in &files[..extra] {
        let _ = std::fs::remove_file(path);
    }
}

fn oem(bytes: &[u8]) -> String {
    let len = i32::try_from(bytes.len()).unwrap_or(i32::MAX);
    unsafe {
        let n = MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), len, std::ptr::null_mut(), 0);
        if n <= 0 {
            return String::from_utf8_lossy(bytes).into_owned();
        }
        let mut wide = vec![0u16; n as usize];
        MultiByteToWideChar(CP_OEMCP, 0, bytes.as_ptr(), len, wide.as_mut_ptr(), n);
        String::from_utf16_lossy(&wide)
    }
}

fn resume(pid: u32) -> io::Result<()> {
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let mut entry: THREADENTRY32 = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<THREADENTRY32>() as u32;
        let mut resumed = false;
        let mut ok = Thread32First(snap, &mut entry);
        while ok != 0 {
            if entry.th32OwnerProcessID == pid {
                let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                if !thread.is_null() {
                    resumed |= ResumeThread(thread) != u32::MAX;
                    CloseHandle(thread);
                }
            }
            ok = Thread32Next(snap, &mut entry);
        }
        CloseHandle(snap);
        if resumed { Ok(()) } else { Err(io::Error::last_os_error()) }
    }
}

// shortcut: if the launcher exits for good while a piped tool still runs, the pipe breaks and the tool's next write
// may fail (research.md R7); upgrade to file-backed logs if that shows up in practice.
fn pipe(src: impl Read + Send + 'static, stream: LogStream, tx: mpsc::UnboundedSender<LogLine>) {
    std::thread::spawn(move || {
        let mut reader = BufReader::new(src);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            match reader.read_until(b'\n', &mut buf) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    while buf.last().is_some_and(|b| *b == b'\n' || *b == b'\r') {
                        buf.pop();
                    }
                    let text = decode(&buf, oem);
                    if tx.send(LogLine { stream, text }).is_err() {
                        break;
                    }
                }
            }
        }
    });
}

struct WinRunning {
    child: Child,
    job: Option<Arc<Job>>,
    output: Option<mpsc::UnboundedReceiver<LogLine>>,
    pid: u32,
}

impl Running for WinRunning {
    fn take_output(&mut self) -> Option<mpsc::UnboundedReceiver<LogLine>> {
        self.output.take()
    }

    fn wait(&mut self) -> i32 {
        self.child.wait().ok().and_then(|s| s.code()).unwrap_or(-1)
    }

    fn stopper(&self) -> Box<dyn Fn() + Send + Sync> {
        let (job, pid) = (self.job.clone(), self.pid);
        Box::new(move || match &job {
            Some(job) => {
                unsafe { TerminateJobObject(job.0, 1) };
            }
            None => {
                let _ = Command::new("taskkill")
                    .args(["/PID", &pid.to_string(), "/T", "/F"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .status();
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn spec(args: &[&str]) -> LaunchSpec {
        LaunchSpec {
            program: "cmd.exe".into(),
            args: args.iter().map(Into::into).collect(),
            cwd: std::env::temp_dir(),
            env: vec![],
            output: Output::Piped,
        }
    }

    fn alive(image: &str) -> bool {
        let out =
            Command::new("tasklist").args(["/FI", &format!("IMAGENAME eq {image}"), "/NH"]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).contains(image)
    }

    #[test]
    #[ignore = "chạy tiến trình thật trên Windows"]
    fn exit_code_comes_back() {
        let mut run = WinProcessOs.spawn(&spec(&["/c", "exit 3"])).unwrap();
        assert_eq!(run.wait(), 3);
    }

    #[test]
    #[ignore = "chạy tiến trình thật trên Windows; dùng ping.exe làm tiến trình con"]
    fn stop_ends_the_whole_tree_within_five_seconds() {
        let mut run = WinProcessOs.spawn(&spec(&["/c", "ping -n 600 127.0.0.1"])).unwrap();
        std::thread::sleep(Duration::from_millis(800));
        assert!(alive("PING.EXE"), "tiến trình con phải đang chạy");
        let started = Instant::now();
        (run.stopper())();
        run.wait();
        while alive("PING.EXE") && started.elapsed() < Duration::from_secs(5) {
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(!alive("PING.EXE"), "tiến trình con phải dừng theo");
    }
}
