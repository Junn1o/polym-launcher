# Contract: IPC giữa frontend và core (Tauri)

Frontend (Svelte) không gọi mạng và không chạy tiến trình. Mọi hành động đi qua các lệnh dưới đây. Lỗi
của lệnh luôn có dạng:

```json
{ "code": "INVITE_EXPIRED" }
```

`code` thuộc danh sách `LauncherError` (data-model). Câu tiếng Việt, nút chính và hành động của "Thử lại"
do frontend tra theo `code` (`ui-screens.md` §Câu lỗi theo mã), không lấy từ core. Mọi lỗi hiện cho
người dùng đều có "Thử lại".

## Sự kiện

### `state-changed`

Phát mỗi khi `AppState` đổi, và một lần ngay sau khi frontend gọi `app_ready`.

```json
{
  "state": "Pending",
  "notice": null,
  "login_url": null,
  "email": null,
  "connected": null,
  "error": null,
  "approve_menu": true,
  "status_bar": { "tone": "warning", "text": "Chờ duyệt" }
}
```

- `state`: `Starting` | `NotInstalled` | `Welcome` | `Register` | `LoggingIn` | `Connecting` | `Pending` |
  `Blocked` | `Connected` | `Error`.
- `notice` (chỉ `Welcome`): `null` | `"session_expired"` | `"login_incomplete"`.
- `login_url` (chỉ `LoggingIn`): chuỗi hoặc `null`.
- `email` (chỉ `LoggingIn`): email vừa đăng ký, hoặc `null` khi đăng nhập thường.
- `connected` (chỉ `Connected`): `{ "ip": "100.89.1.2", "name": "may-cua-an", "peers_online": 12 }`.
- `error` (chỉ `Error`): `{ "code": "LOGIN_TIMEOUT" }`.
- `approve_menu`: giá trị cờ `approve_pending` (FR-028).
- `status_bar.tone`: `ok` (xanh) | `warning` (vàng) | `error` (đỏ) | `neutral` (xám).

## Lệnh

| Lệnh | Tham số | Trả về | Ghi chú |
|---|---|---|---|
| `app_ready` | — | `()` | Frontend đã mount; core phát `state-changed` hiện tại |
| `background_get` | — | `boolean` | Đọc công tắc chạy nền (FR-036), mặc định `true` |
| `background_set` | `{ enabled: boolean }` | `()` | Lưu vào `settings.json` cạnh thư mục log; lỗi ghi file chỉ log cảnh báo, giá trị vẫn áp dụng tới lúc thoát |
| `login_start` | — | `()` | Chạy `up`. Bỏ qua nếu một `up` đang chạy |
| `login_reopen_browser` | — | `()` | Mở `login_url` bằng `opener`; không có URL thì chạy lại `up` |
| `register_open` | — | `()` | `Welcome` → `Register` |
| `register_cancel` | — | `()` | `Register` → `Welcome` |
| `invite_lookup` | `{ input: string }` | `Invite` | Tách mã (lỗi `NOT_INVITE` không gửi request), rồi GET |
| `password_check` | `{ password, confirm }` | `PolicyReport` | Đồng bộ, không log tham số |
| `invite_accept` | `{ input, password, confirm }` | `{ email }` | Kiểm lại policy ở core; khoá: lệnh thứ hai khi lệnh đầu chưa xong trả `BUSY` và không gửi request. Thành công → `Register(Done)`, 2 s sau tự `login_start` |
| `pending_list` | — | `PendingAccount[]` | `GET /polym/onboard/pending` |
| `pending_approve` | `{ user_id, origin: "auto" \| "menu" }` | `()` | `auto`: thành công hoặc `APPROVE_NOT_PENDING` thì core tự chạy lại `up` (research R9). `menu`: không đụng kết nối |
| `retry` | — | `()` | Lặp lại hành động gây lỗi, hoặc chạy lại từ `Starting` |
| `diagnostics_copy` | `{ code }` | `()` | Dựng `DiagnosticBundle`, che mã mời, ghi clipboard |

`invite_accept` nhận lại `input` (không nhận mã đã tách) để core luôn tự tách và kiểm. `password` và
`confirm` là `Secret` trong core, bị xoá sau khi gửi.

## Capabilities

- Cửa sổ `main` chỉ được gọi các lệnh trên, `core:event:default`, `opener:allow-open-url` với scope
  `https://{domain}/*`, `clipboard-manager:allow-write-text`. `{domain}` lấy từ `POLYM_DOMAIN` lúc build: `build.rs`
  sinh `capabilities/main.json` từ mẫu `main.json.in`, nên đổi domain chỉ cần build lại.
- CSP: `default-src 'self'; connect-src ipc: http://ipc.localhost; img-src 'self' data:; style-src 'self'
  'unsafe-inline'`.
