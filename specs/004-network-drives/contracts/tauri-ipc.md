# Contract: IPC bổ sung cho 004

Mở rộng `specs/003-password-self-service/contracts/tauri-ipc.md`. Lỗi lệnh vẫn có dạng `{ "code": "…" }`.

## Sự kiện mới `drives-changed`

Payload là `DrivesSnapshot` ([data-model.md](../data-model.md)), hoặc `null` trên Fedora:

```json
{
  "drives": [
    { "kind": "share", "letter": "P", "state": "connected", "error": null },
    { "kind": "release", "letter": "R", "state": "connected", "error": null },
    { "kind": "tool", "letter": "T", "state": "error", "error": { "code": "DRIVE_LETTER_TAKEN", "win32": 85 } }
  ],
  "server": { "host": "polym-server.netbird.selfhosted", "ip": "100.89.253.110" },
  "busy": false
}
```

`app_ready` phát thêm sự kiện này một lần, như `state-changed`.

## Lệnh mới

| Lệnh | Tham số | Trả về | Ghi chú |
|---|---|---|---|
| `drives_reconnect` | `{ kind: "share"\|"release"\|"tool"\|null }` | `()` | `null` = "Kết nối lại tất cả". Không `Connected` → bỏ qua |
| `drives_free_letters` | — | `string[]` | ký tự trống, không gồm ba ký tự đang cấu hình |
| `drives_change_letter` | `{ kind, letter }` | `()` | ký tự không trống → `{ code: "DRIVE_LETTER_TAKEN" }`; có file mở → `DRIVE_IN_USE` (ổ cũ giữ nguyên) |
| `drives_clear_conflict` | — | `()` | gỡ kết nối cũ tới máy chủ rồi kết nối lại tất cả |
| `drives_open` | `{ kind }` | `()` | mở Explorer tại gốc ổ |

`diagnostics_copy` nhận thêm `{ drive: kind | null }`: khi có, gói chẩn đoán thêm dòng
`Ổ: T: (polym-tool) — Máy chủ: 100.89.253.110 — Mã Windows: 85`. Không bao giờ có mật khẩu.

## CLI

`polym-launcher.exe --cleanup-drives`: dọn theo research R10, không mở cửa sổ, luôn thoát mã 0.

## Capabilities

Không thêm quyền plugin. Năm lệnh mới đăng ký trong `invoke_handler`.
