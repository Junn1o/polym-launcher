# Contract: IPC bổ sung cho 003

Mở rộng `specs/002-register-and-approve/contracts/tauri-ipc.md`. Lỗi lệnh vẫn có dạng `{ "code": "…" }`.

## Sự kiện `state-changed` (trường đổi)

- `state`: thêm `"Reset"`.
- `notice`: thêm `"password_changed"`, dùng khi `state == "LoggingIn"`.
- `account` (mới): `null`, hoặc khi `Connected` và đã đọc `/me`:

```json
{ "email": "an@cty.vn", "name": "An", "idp": "local", "role": "user", "can_reset": true }
```

## Lệnh mới

| Lệnh | Tham số | Trả về | Ghi chú |
|---|---|---|---|
| `reset_open` | — | `()` | Từ `Welcome`, `LoggingIn` (huỷ `up` đang chạy), `Error(LOGIN_FAILED\|LOGIN_TIMEOUT)` → `Reset`. Trạng thái khác: bỏ qua |
| `reset_cancel` | — | `()` | `Reset` → `Welcome` |
| `reset_options` | — | `ResetOptions` | Đọc kho khoá và `last_account`, không gọi mạng |
| `password_reset` | `{ email: string \| null, password, confirm }` | `()` | Kiểm policy ở core; khoá lệnh (`BUSY`); chọn đường theo research R6. `email` bắt buộc khi đi đường khoá và kho có > 1 tài khoản. Thành công → core tự `PasswordChanged` |

`ResetOptions`:

```json
{ "mode": "key", "accounts": ["an@cty.vn", "binh@cty.vn"], "blocked_reason": null }
```

- `mode`: `"online"` (đang `Connected` và `account.can_reset`), `"key"` (kho có ≥ 1 khoá), `"none"`.
- `accounts`: email có khoá trên máy (không bao giờ kèm khoá).
- `blocked_reason` (khi `mode == "none"` hoặc online mà `can_reset == false`): `"google"` | `"admin"` | `null`.

`password` và `confirm` thành `Secret` trong core, xoá sau khi gửi.

## Capabilities

Không thêm quyền plugin; `capabilities/main.json.in` giữ nguyên. 4 lệnh mới chỉ cần đăng ký trong
`invoke_handler` của `main.rs`. CSP giữ nguyên (frontend không gọi mạng).
