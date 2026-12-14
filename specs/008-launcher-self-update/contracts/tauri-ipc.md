# Contract: IPC Tauri cho cập nhật

Kiểu ở [data-model.md](../data-model.md). Lỗi trả `{ code, … }` như các lệnh hiện có.

## Sự kiện

| Tên | Payload | Khi |
|---|---|---|
| `update-changed` | `UpdateView` | đổi trạng thái; tối đa 4 lần/giây khi đang tải |

## Lệnh

| Lệnh | Tham số | Trả |
|---|---|---|
| `update_get` | – | `UpdateView` |
| `update_check` | – | `UpdateView` (sau khi kiểm xong) hoặc lỗi |
| `update_blockers` | – | `{ transfers: string[], tools: string[] }` (tên người/tên công cụ để liệt kê) |
| `update_install` | – | – (Windows: app thoát khi bộ cài chạy) hoặc lỗi |
| `update_open_download` | – | – (Fedora: mở `fedora_url` bằng trình duyệt) |
| `update_seen` | – | – (xoá `just_updated` sau khi đã hiện) |

Lệnh bị chặn khi `required` (trả `UPDATE_REQUIRED`): `tool_run`, `transfer_send`, `transfer_send_inbox`,
`transfer_resume`, `inbox_save`.

`diagnostics_copy` nhận thêm ngữ cảnh `update`: dòng `Cập nhật: <bản hiện tại> → <bản đích> — Mã: <mã>`.

Plugin: `tauri_plugin_updater::Builder::new().build()` chỉ đăng ký trên Windows. Không cấp capability updater cho
webview (frontend không gọi plugin trực tiếp).
