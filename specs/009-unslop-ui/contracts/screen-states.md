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
