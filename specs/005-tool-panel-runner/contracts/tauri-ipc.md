# Contract: Tauri IPC cho công cụ

Theo cách của 004 (`drives-changed`): Rust đẩy sự kiện, UI gọi lệnh. Trên Fedora không có task công cụ: lệnh
trả `ToolsView { supported: false, … }` hoặc lỗi `TOOL_DRIVE_NOT_READY`, và không có sự kiện.

## Sự kiện

| Tên | Payload | Khi nào |
|---|---|---|
| `tools-changed` | `ToolsView` | cấu hình, lỗi cấu hình, hoặc `drive_ready` đổi; cùng lúc với `app_ready` |
| `tool-run` | `RunEvent` | bắt đầu, lô dòng log (100 ms), kết thúc |
| `tool-error-open` | `{ run_id }` | người dùng bấm toast (nếu plugin hỗ trợ, R9) |

```ts
type ToolsView = {
  supported: boolean;            // false trên Fedora
  drive_ready: boolean;
  ui: { title: string; accent: string; announcement: string };
  features: { send_file: boolean; rename_desktop: boolean; approve_pending: boolean };
  categories: { id: string; name: string; tools: ToolCard[] }[];   // đã sắp, đã lọc nền tảng
  pinned: ToolCard[];
  config_error: { lines: number[]; unsupported_schema: boolean } | null;
  running: string[];             // tool_id đang có lần chạy Starting/Running
};
type ToolCard = { id: string; name: string; description: string; icon: string | null;
                  kind: "python" | "exe" | "bat"; console: boolean };
type RunView = { id: number; tool_id: string; tool_name: string; console: boolean;
                 state: "starting" | "running" | "succeeded" | "failed" | "stopped" | "start_failed";
                 exit_code: number | null; stderr_tail: string[]; error_seen: boolean;
                 error: { code: string; win32: number | null } | null };
type RunEvent =
  | { kind: "started"; run: RunView }
  | { kind: "lines"; run_id: number; lines: { stream: "out" | "err"; text: string }[] }
  | { kind: "ended"; run: RunView };
```

## Lệnh

| Lệnh | Tham số | Trả về | Ghi chú |
|---|---|---|---|
| `tools_get` | – | `ToolsView` | |
| `tools_refresh` | – | – | đọc lại ngay |
| `tool_run` | `id` | `number` (run_id) hoặc lỗi `{ code, win32 }` | mã: `TOOL_DRIVE_NOT_READY`, `TOOL_RUNTIME_MISSING`, `TOOL_ENTRY_MISSING`, `TOOL_START_FAILED` |
| `tool_stop` | `run_id` | – | |
| `tool_runs` | – | `RunView[]` | khi cửa sổ mở lại sau chạy nền |
| `run_log` | `run_id` | `{ stream, text }[]` | toàn bộ buffer hiện có |
| `run_close` | `run_id` | – | đóng tab của lần đã xong |
| `run_seen` | `run_id` | – | đã xem lỗi |
| `tool_icon` | `id` | byte thô (`ArrayBuffer`) hoặc lỗi | png/svg/ico, ≤ 512 KB |
| `diagnostics_copy` | thêm `tool?: { id, run_id }`, `tool_config?: true` | – | `tool`: thêm dòng `Công cụ: <id> — Mã thoát: <n>` và 20 dòng stderr cuối; `tool_config`: thêm dòng `Cấu hình công cụ: lỗi dòng …` |

## Phía Rust ngoài lệnh

- `tools-changed` đổi `ui.title` thì gọi `set_title` cho cửa sổ `main` (nếu còn).
- `tool-run` `ended` với `failed`, `console = false`, và cửa sổ `main` không tồn tại, đang ẩn hoặc thu nhỏ:
  gửi toast `"<tool_name> gặp lỗi"`, nội dung `"Mở Polym để xem chi tiết."`.
- `features` trong `ToolsView` cũng đi vào `SharedFeatures`; `approve_menu` của `Snapshot` vẫn là nguồn cho mục
  Duyệt TK (không đổi IPC cũ).
