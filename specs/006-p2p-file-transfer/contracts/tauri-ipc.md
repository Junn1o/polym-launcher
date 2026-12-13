# Contract: IPC Tauri cho gửi file

Kiểu dữ liệu ở [data-model.md](../data-model.md). Lỗi trả `{ code, … }` như các lệnh hiện có.

## Sự kiện

| Tên | Payload | Khi |
|---|---|---|
| `transfers-changed` | `TransfersView` | trạng thái đổi; tối đa 4 lần/giây khi đang truyền |

## Lệnh

| Lệnh | Tham số | Trả |
|---|---|---|
| `transfers_get` | – | `TransfersView` |
| `transfer_directory` | – | `DirectoryView` |
| `transfer_send` | `peer_id`, `paths: string[]` | `transfer_id` |
| `transfer_send_inbox` | `user_id`, `paths: string[]` | `transfer_id` |
| `transfer_resume` | `transfer_id` | – |
| `transfer_cancel` | `transfer_id` | – |
| `transfer_dismiss` | `transfer_id` | – |
| `offer_answer` | `offer_id`, `accept: bool` | – |
| `inbox_save` | `batch_id` | – |
| `inbox_skip` | – | – (ẩn thông báo hộp thư tới lần mở sau) |
| `transfer_history` | – | `HistoryEntry[]` |
| `reveal_path` | `path` | – hoặc lỗi `FILE_GONE` |
| `receive_set` | `on: bool` | – hoặc lỗi `P2P_PORT_BUSY` |
| `receive_dir_set` | `path: string \| null` | – |
| `receive_invite_dismiss` | – | – |
| `paths_inspect` | `paths: string[]` | `{ files: {path,name,size}[], folders: string[] }` |

`paths_inspect` dùng cho kéo-thả và "Chọn file": tách thư mục (FR-020), lấy dung lượng.

`diagnostics_copy` nhận thêm `transfer: transfer_id` (người kia, số file, dung lượng, mã lỗi; không có tên file).

## Plugin và quyền

- Thêm `tauri-plugin-dialog`; capability `dialog:allow-open`.
- Cửa sổ `main` bật `dragDropEnabled` (mặc định của Tauri 2 trên Windows là bật; kiểm `tauri.conf.json`).
