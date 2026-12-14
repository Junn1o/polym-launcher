# Contract: lệnh Tauri cho "Đổi tên"

Lỗi trả về theo dạng `LauncherError` như các lệnh khác (UI hiện bằng `ErrorPanel`).

| Lệnh | Tham số | Trả về | Ghi chú |
|---|---|---|---|
| `rename_view` | — | `RenameView` | Gọi `/me` mới nếu đang Connected; đọc tên máy, tên chờ, domain |
| `rename_check` | `kind: "network" \| "host"`, `name`, `current?` | `NameReport` | Đồng bộ, không I/O; `host` tự chọn `Windows`/`Linux`; UI truyền tên hiện tại từ `RenameView` |
| `rename_network` | `name` | `{ name }` | Đổi tên trong mạng; thành công thì cập nhật `AccountInfo.peer_name` (gửi `AccountLoaded`) và xoá `unsynced` |
| `rename_host` | `name` | `HostRenameOutcome` | Một UAC (Windows) hoặc một pkexec (Fedora); `network = Failed` thì đặt `unsynced` |
| `rename_restart` | — | `()` | Chỉ Windows; UI chỉ gọi sau xác nhận lần hai |

- Cờ `[features] rename_desktop = false`: bốn lệnh có I/O (trừ `rename_check`) trả `RENAME_FAILED` (UI đã ẩn mục, đây là chốt chặn).
- `rename_host` và `rename_network` không chạy song song: lệnh thứ hai khi lệnh đầu chưa xong trả `BUSY`.
- `diagnostics_copy` nhận thêm `rename: { kind, name, code, win32 }` để thêm `rename_line` vào gói admin.
- Không có sự kiện mới: tên trên thanh trạng thái đến từ `Snapshot` như cũ (research R2).
