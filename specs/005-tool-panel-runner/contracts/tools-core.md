# Contract: `polym-core::tools`

Mọi quyết định nằm trong `polym-core`, test bằng fake. Chỉ lời gọi hệ điều hành nằm ở `src-tauri/src/tools_win.rs`.

## Trait cho hệ điều hành

```rust
pub trait ToolFs: Send + Sync {
    /// Đọc nguyên văn `<letter>:\launcher.toml` (hoặc đường dẫn ghi đè). Chạy trong spawn_blocking.
    fn read_config(&self, path: &Path) -> io::Result<String>;
    fn exists(&self, path: &Path) -> bool;
    /// Đọc icon; gọi bên ngoài đã kiểm đuôi và cỡ.
    fn read_icon(&self, path: &Path, max: u64) -> io::Result<Vec<u8>>;
}

pub trait ProcessOs: Send + Sync {
    fn spawn(&self, spec: &LaunchSpec) -> Result<Box<dyn Running>, u32 /* mã Win32 */>;
}

pub trait Running: Send {
    /// Dòng đầu ra (chỉ khi output = Piped); None khi cả hai luồng đã đóng.
    fn take_output(&mut self) -> Option<Receiver<LogLine>>;
    fn wait(&mut self) -> i32;           // blocking, gọi trong spawn_blocking
    fn stopper(&self) -> Box<dyn Fn() + Send + Sync>;  // TerminateJobObject
}

pub trait ToolCache: Send + Sync {
    fn load(&self) -> Option<String>;
    fn store(&self, text: &str) -> io::Result<()>;   // ghi tạm rồi đổi tên
}
```

## Hàm thuần

- `tools::view::build(cfg: &ToolConfig, os: Platform) -> ToolsLayout`: lọc nền tảng, sắp nhóm/thẻ, danh sách ghim
  (data-model "Sắp xếp").
- `tools::launch::plan(tool, runtimes, letters, email, run_dir) -> Result<LaunchSpec, LauncherError>`: research R5.
- `tools::launch::check(spec, fs: &dyn ToolFs) -> Result<(), LauncherError>`: runtime/entry tồn tại.
- `tools::runs::decode(bytes) -> String`: UTF-8, nếu không thì OEM (bản Windows truyền vào hàm giải OEM).

## ToolsHandle (task)

```rust
impl ToolsHandle {
    pub fn start(deps: ToolsDeps, drives: watch::Receiver<DrivesSnapshot>,
                 net: watch::Receiver<Snapshot>) -> Self;
    pub fn subscribe(&self) -> watch::Receiver<ToolsView>;
    pub fn runs(&self) -> broadcast::Receiver<RunEvent>;
    pub fn refresh(&self);
    pub async fn run(&self, tool_id: &str) -> Result<u64, LauncherError>;
    pub fn stop(&self, run_id: u64);
    pub fn list_runs(&self) -> Vec<RunView>;
    pub fn run_log(&self, run_id: u64) -> Vec<LogLine>;
    pub fn close_run(&self, run_id: u64);      // bỏ khỏi danh sách (chỉ lần đã xong)
    pub fn mark_seen(&self, run_id: u64);
    pub async fn icon(&self, tool_id: &str) -> Option<Vec<u8>>;
}
```

`ToolsDeps { fs, process, cache, features: Arc<SharedFeatures>, nudge: Box<dyn Fn() + Send + Sync>,
reload_every: Duration (300 s), read_timeout: Duration (10 s), config_override: Option<PathBuf>, run_dir }`.

- `nudge` gửi `Command::FeaturesChanged` cho supervisor.
- Đọc lại khi: task bắt đầu, ổ tool chuyển sang `Connected`, `refresh()`, mỗi `reload_every`.
- `run` từ chối với `TOOL_DRIVE_NOT_READY` khi `drive_ready = false`. Xác nhận "chạy thêm một lần" do UI hỏi
  trước khi gọi; core không chặn chạy song song.
- `RunEvent`: `Started { run }`, `Lines { run_id, lines }` (lô 100 ms), `Ended { run }`. `Ended` của công cụ
  ẩn với `Failed` là tín hiệu để `src-tauri` gửi toast khi cửa sổ không hiện (research R9).

## Bảo đảm cần test (viết trước)

- Cache có, ổ chưa sẵn sàng → view có công cụ, `drive_ready = false`, `run` → `TOOL_DRIVE_NOT_READY`.
- File lỗi sau khi đã có bản đúng → giữ bản cũ, `config_error.lines` đúng, cache không đổi.
- Lần đầu, file lỗi, không cache → `config = None`, có `config_error`.
- Sửa lại đúng → `config_error = None`, cache đổi, cờ tính năng đổi, `nudge` được gọi.
- Đọc hết thời gian → `drive_ready = false`, không coi là file lỗi.
- 5 phút trôi qua (tokio time pause) → đọc lại đúng một lần.
- `plan`: python/exe/bat, cwd, thứ tự tham số, env; đường dẫn đều ở ổ chữ cái.
- Run: thoát 0/≠0, Dừng → `Stopped`, ring buffer cắt ở 10.000 dòng, giữ 10 lần xong gần nhất, lỗi chưa xem không
  bị xoá.
