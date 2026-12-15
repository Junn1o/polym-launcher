# Contract: dựng trạng thái màn qua CDP

Chỉ dùng lúc kiểm trên máy dev (research R3). Kiểu dữ liệu: `Snapshot` trong `launcher/src/lib/ipc.ts:88`. Mọi
payload dưới đây là dữ liệu mẫu, không phải dữ liệu thật.

## Cách phát

```js
const emit = (event, payload) =>
  window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event, payload });
```

Phát `state-changed` với một `Snapshot`. Trang chủ cần thêm `drives-changed` (`DrivesSnapshot`) và có thể
`tools-changed`. Supervisor thật có thể phát đè: phát lại ngay trước mỗi ảnh.

`capabilities/main.json` có `core:default` và `core:event:default`; quyền emit và việc webview nhận lại sự kiện của
chính nó chưa xác minh. Không được thì dùng fallback của R3.

## Snapshot gốc

```json
{
  "state": "Welcome",
  "notice": null,
  "login_url": null,
  "email": null,
  "connected": null,
  "error": null,
  "approve_menu": false,
  "account": null,
  "status_bar": { "tone": "neutral", "text": "Chưa kết nối" }
}
```

## Biến thể cho đợt 1

| Màn | Thay đổi so với gốc |
|---|---|
| Checking | `state: "Starting"` |
| Welcome | gốc; thêm một bản `notice: "session_expired"` |
| Register | `state: "Register"` |
| LoggingIn | `state: "LoggingIn"`, `login_url: "http://example.invalid/login"` |
| Connecting | `state: "Connecting"`, `status_bar.tone: "warning"` |
| Pending | `state: "Pending"`, `email: "nguoidung@example.invalid"` |
| Home | `state: "Connected"`, `connected: { "ip": "100.64.0.10", "name": "may-mau", "peers_online": 3 }`, `status_bar.tone: "ok"`; kèm `drives-changed` có một ổ `error` để thấy StatusBar khi ổ lỗi |
| Error | `state: "Error"`, `error: { "code": "<một ErrorCode có trong messages.ts>" }`, `status_bar.tone: "error"` |

Chuỗi `status_bar.text` lấy đúng từ code Rust khi cần so chữ; bảng trên chỉ để dựng bố cục. Email và tên máy dùng
miền `example.invalid`, không dùng email thật.

## Biến thể cho đợt 2

Bắt đầu từ Snapshot `Connected` (thêm `approve_menu: true` để có mục "Duyệt TK"), rồi bấm mục điều hướng. Mẫu đầy đủ
đã dùng ở lần kiểm 2026-12-15 nằm trong các visit `*-tools-runs`, `*-transfer`, `*-drives-rename-update`.

| Sự kiện | Payload (kiểu trong `lib/ipc.ts`) | Dùng cho |
|---|---|---|
| `tools-changed` | `ToolsView`: 2 danh mục, tên dài ≥ 25 ký tự, `config_error: { lines: [12] }`, `running: [id]`, `drive_ready: true` | Công cụ, thẻ ghim |
| `tool-run` | `{ kind: "started", run }`, `{ kind: "lines", run_id, lines }`, `{ kind: "ended", run }` với `state: "failed"` | Đang chạy |
| `transfers-changed` | `TransfersView`: `active` có một lần `Sending` (tên file dài) và một lần `Failed` `P2P_UNREACHABLE`; `offers: [OfferView]` để mở hộp lời mời | Gửi file, hộp lời mời |
| `drives-changed` | `DrivesSnapshot`: một ổ `connected`, một `error` `DRIVE_LETTER_TAKEN`, một `connecting` | Ổ mạng |
| `update-changed` | `UpdateView` có `available` không bắt buộc và `prompt: true`; phát lại `available: null` để đóng | Hộp Có bản mới |

Danh bạ (`transfer_directory`) và Đổi tên (`rename_view`) gọi backend thật: lỗi hay dữ liệu thật đều được chấp nhận.
