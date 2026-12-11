# Data Model: Bảng công cụ và chạy tool từ ổ mạng

Kiểu Rust ở `polym-toolcfg` (đã có) và `crates/polym-core/src/tools/` (mới). Kiểu gửi qua IPC ghi ở
[contracts/tauri-ipc.md](./contracts/tauri-ipc.md).

## ToolConfig (`polym-toolcfg`, đã có, sửa nhỏ)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `ui.title` | String | mặc định `"Polym"` |
| `ui.accent` | String | `#rgb`/`#rrggbb`; sai thì `DEFAULT_ACCENT` |
| `ui.announcement` | String | rỗng thì ẩn |
| `ui.home_pinned` | Vec<String> | mã công cụ; mã không tồn tại bị bỏ qua lúc hiển thị |
| `features` | BTreeMap<String, bool> | `send_file`, `rename_desktop`, `approve_pending`; thiếu thì `true` |
| `runtimes` | BTreeMap<String, String> | tên → đường dẫn tương đối trên ổ tool |
| `categories[]` | `Category { id, name, order: Option<i64> }` | **đổi**: `order` từ `i64` sang `Option<i64>` |
| `tools[]` | `Tool` | xem dưới |

`Tool`: `id`, `name`, `description`, `category: Option`, `order: Option<i64>` (**đổi**), `icon: Option`,
`kind: Python|Exe|Bat`, `runtime: Option`, `entry`, `args`, `console`, `platforms`.

Quy tắc kiểm tra (giữ nguyên, FR-003): cú pháp, `schema = 1`, id trùng/rỗng, nhóm không tồn tại, kind sai,
python thiếu runtime hoặc runtime không khai báo, đường dẫn entry/runtime/icon ra ngoài ổ tool. Lỗi có số dòng.

## Sắp xếp (hàm thuần `tools::view`)

- Nhóm: có `order` trước, tăng dần; không có `order` sau, theo tên. Cùng `order` thì theo tên.
- Công cụ trong nhóm: cùng quy tắc. Công cụ không có nhóm nằm trong nhóm "Khác" ở cuối.
- Lọc nền tảng: `platforms` rỗng hoặc chứa `"windows"` thì hiện trên Windows.
- Ghim: theo thứ tự `home_pinned`, bỏ mã không tồn tại hoặc bị lọc theo nền tảng.

## ToolsState (task công cụ, `tools::worker`)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `config` | Option<ToolConfig> | bộ hợp lệ gần nhất (từ cache hoặc ổ) |
| `source_text` | Option<String> | nguyên văn lần đọc gần nhất, để bỏ qua khi không đổi |
| `config_error` | Option<ConfigError> | `{ lines: Vec<usize>, unsupported_schema: bool }`; `None` khi bản mới hợp lệ |
| `drive_ready` | bool | ổ tool `Connected` và lần đọc gần nhất không hết thời gian |
| `read_at` | Option<String> | RFC 3339, lần đọc ổ thành công gần nhất |

Chuyển trạng thái của cấu hình:

```
khởi động ──cache có, parse đúng──▶ config = cache, drive_ready = false
khởi động ──không cache──────────▶ config = None
ổ Connected / Làm mới / 5 phút ──đọc──▶
    đọc hết thời gian hoặc lỗi IO   → drive_ready = false, giữ config, giữ config_error
    nội dung giống source_text      → drive_ready = true, không làm gì thêm
    parse đúng                      → config = mới, config_error = None, ghi cache, cập nhật cờ
    parse lỗi                       → giữ config, config_error = Some(dòng), không ghi cache
ổ rời Connected ─────────────────▶ drive_ready = false
```

## LaunchSpec (`tools::launch`, hàm thuần)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `program` | PathBuf | `<T>:\…` |
| `args` | Vec<OsString> | python: `-B`, entry, args; còn lại: args |
| `cwd` | PathBuf | thư mục cha của entry, ổ chữ cái |
| `env` | Vec<(String, String)> | `POLYM_SHARE`, `POLYM_USER`, biến Python (research R5) |
| `output` | `Piped \| StderrFile(PathBuf)` | theo `console` (R7) |

Mọi lần chạy dùng `CREATE_NO_WINDOW`: công cụ có log đọc qua pipe, công cụ ẩn không cần cửa sổ console; GUI của
công cụ vẫn hiện.

Lỗi: `TOOL_RUNTIME_MISSING`, `TOOL_ENTRY_MISSING` (kiểm qua `ToolFs`), `TOOL_DRIVE_NOT_READY` (ổ chưa sẵn sàng),
`TOOL_START_FAILED` (`spawn` lỗi; giữ mã Win32).

## Run (`tools::runs::RunRegistry`)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `id` | u64 | tăng dần trong phiên launcher |
| `tool_id`, `tool_name` | String | tên lưu lại lúc chạy (cấu hình có thể đổi sau đó) |
| `console` | bool | có tab log hay không |
| `started_at`, `ended_at` | String / Option | RFC 3339 |
| `state` | `Starting \| Running \| Succeeded \| Failed \| Stopped \| StartFailed` | |
| `exit_code` | Option<i32> | |
| `lines` | VecDeque<LogLine> | chỉ khi `console`; tối đa 10.000, `LogLine { stream: Out\|Err, text }` |
| `stderr_tail` | Vec<String> | chỉ khi `!console` và `Failed`; 20 dòng cuối |
| `error_seen` | bool | lỗi đã được người dùng xem (để không hiện lại khi mở cửa sổ) |

```
Starting ──spawn ok──▶ Running ──thoát 0──▶ Succeeded
   │                     ├──thoát ≠ 0──▶ Failed
   │                     └──Dừng──────▶ Stopped   (stopped_by_user = true)
   └──spawn lỗi──▶ StartFailed
```

Giữ: mọi lần `Starting`/`Running`, cộng 10 lần đã xong gần nhất. `Failed` của công cụ ẩn mà `error_seen = false`
không bị xoá cho tới khi được xem. Thẻ "đang chạy" khi có ít nhất một lần chạy `Starting`/`Running` của
công cụ đó (FR-035).

Log launcher (FR-043): mỗi lần chạy ghi một dòng khi bắt đầu (`tool`, `run`) và một dòng khi kết thúc (`tool`,
`run`, `exit_code`, `stopped_by_user`, thời lượng). Không ghi tham số, không ghi đầu ra của công cụ.

## Settings

Không thêm khoá vào `settings.json`. Cache ở `%LOCALAPPDATA%\Polym\tools\launcher.toml`; file stderr ở
`%LOCALAPPDATA%\Polym\runs\`.
