# Data Model: Tự đổi và đặt lại mật khẩu

Bổ sung cho `specs/002-register-and-approve/data-model.md`. Chỉ ghi phần mới hoặc đổi.

## DeviceId

- Chuỗi UUID v4 chữ thường có gạch, đúng 36 ký tự (gateway `parse_device_id`).
- Sinh bằng `uuid::Uuid::new_v4()` khi `settings.json` chưa có hoặc giá trị không hợp lệ; ghi ngay.
- Một giá trị cho mỗi người dùng hệ điều hành trên một máy (R4).

## RecoveryEntries (giá trị trong kho bí mật, target `Polym/recovery`)

```json
{ "v": 1, "accounts": [ { "email": "an@cty.vn", "key": "<43 ký tự base64url>" } ] }
```

| Trường | Quy tắc |
|---|---|
| `v` | `1`. Giá trị khác hoặc JSON hỏng → coi như kho rỗng, ghi log `warn` (không ghi nội dung) |
| `accounts[].email` | so sánh không phân biệt hoa thường; không trùng |
| `accounts[].key` | `Secret` trong bộ nhớ; không `Debug`/`Display` ra nội dung |
| số phần tử | ≤ 10; thêm mới khi đủ 10 thì bỏ phần tử đầu (cũ nhất) |

Thao tác: `get(email)`, `put(email, key)` (thay nếu có), `remove(email)`, `emails()`.

## LastAccount (trong `settings.json`; trường `email`, `idp`, `role`)

```json
{ "run_in_background": true, "device_id": "3f0c2a4e-…", "last_account": { "email": "an@cty.vn", "idp": "local", "role": "user" } }
```

- Ghi đè mỗi lần `/me` thành công. `idp`: `local` | `google` | `other`. `role`: chuỗi từ gateway (`user`,
  `admin`, `owner`, …).

## Trait `MachineStore` (polym-core; cài đặt ở `launcher/src-tauri/src/keystore.rs`)

| Hàm | Ghi chú |
|---|---|
| `device_id() -> String` | luôn trả giá trị hợp lệ (sinh nếu cần) |
| `entries() -> Result<RecoveryEntries, LauncherError>` | lỗi kho → `Err`, phía gọi coi như không có khoá |
| `save_entries(&RecoveryEntries) -> Result<(), LauncherError>` | |
| `last_account() -> Option<AccountInfo>` / `set_last_account(&AccountInfo)` | |

Test dùng `FakeStore` trong bộ nhớ (`tests/support`).

## AccountInfo (từ private `GET /me`)

| Trường | Nguồn |
|---|---|
| `email`, `name` | `/me` |
| `idp` | `Idp` của 002 (`local`/`google`/`other`) |
| `role` | chuỗi |
| `can_reset` | `idp == Local && role ∉ {owner, admin}` |

## AppState / Snapshot (đổi so với 002)

- `AppState::Reset`: form đặt lại khi chưa kết nối. Tên trong snapshot: `"Reset"`.
- `Notice::PasswordChanged` (`"password_changed"`): dùng ở `LoggingIn` sau khi đổi mật khẩu.
- `Snapshot.notice` áp cho `Welcome` và `LoggingIn`.
- `Snapshot.account`: `null` hoặc `{ "email", "name", "idp", "role", "can_reset" }`, chỉ khi `Connected` và đã đọc
  được `/me`.

### Chuyển trạng thái mới

| Từ | Lệnh / sự kiện | Tới |
|---|---|---|
| `Welcome`, `LoggingIn`, `Error(LOGIN_FAILED \| LOGIN_TIMEOUT)` | `ResetOpen` | `Reset` (từ `LoggingIn`: huỷ `up` trước) |
| `Reset` | `ResetCancel` | `Welcome` |
| bất kỳ | `PasswordChanged { email }` | (`netbird down` nếu `Connected`) → `LoggingIn { email, notice: password_changed }` |
| → `Connected` | (nội bộ) | task enroll nền, không đổi trạng thái |

## LauncherError (thêm)

| Mã | Nguồn |
|---|---|
| `INVALID_KEY` | gateway 401 |
| `ADMIN_RESET_FORBIDDEN` | gateway 403 |
| `NOT_LOCAL_USER` | gateway 403 |
| `NO_RECOVERY_KEY` | launcher: mất kết nối và không có khoá dùng được |

`UNKNOWN_PEER` không hiện cho người dùng: client private trả lỗi nội bộ, `Handle` chuyển sang đường khoá hoặc
`NO_RECOVERY_KEY`. `WEAK_PASSWORD`, `UPSTREAM_UNAVAILABLE`, `NO_NETWORK`, `SERVER_ERROR`, `BUSY` dùng lại của 002.
