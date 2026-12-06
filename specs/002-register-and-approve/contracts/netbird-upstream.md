# Contract: Launcher gọi NetBird

Version tham chiếu: management 0.84.0, client 0.84.1. Nguồn: `docs/spikes.md` S1, S3;
`docs/netbird-docs/src/pages/ipa/resources/users.mdx`; `docs/netbird-docs/src/pages/get-started/cli.mdx`.
Mục ghi "chưa xác minh" MUST được kiểm trong E2E của feature này.

## 1. REST lời mời (không xác thực)

Gốc `https://{domain}`. Không gửi header `Authorization`. Timeout 15 s. Không retry tự động.

### `GET /api/users/invites/{token}`

200:
```json
{ "email": "an@cty.vn", "name": "Nguyễn An", "expires_at": "2026-12-09T10:00:00Z",
  "valid": true, "invited_by": "Admin" }
```

### `POST /api/users/invites/{token}/accept`

Request `{"password": "…"}`. 200 `{"success": true}`.

### Dịch lỗi

| Điều kiện | `LauncherError` | Đã xác minh |
|---|---|---|
| GET 200 với `valid == false` hoặc `expires_at` đã qua | `INVITE_EXPIRED` | schema theo docs |
| 422 `invalid invite token: …` | `INVITE_INVALID` | có (S1) |
| 404 | `INVITE_INVALID` | chưa |
| `message` chứa `expired` | `INVITE_EXPIRED` | chưa |
| `message` chứa `already exists` / `already registered` | `EMAIL_TAKEN` | chưa |
| 400/422 và `message` chứa `password` | `WEAK_PASSWORD` | chưa |
| Lỗi kết nối, DNS, TLS, timeout | `NO_NETWORK` | — |
| 5xx hoặc không khớp dòng nào | `SERVER_ERROR` | fallback bắt buộc |

Match chuỗi con, không phân biệt hoa thường, theo thứ tự bảng. Fixture thật lưu ở
`crates/polym-core/tests/fixtures/invite-0.84.0-*.json` (email đã ẩn).

## 2. CLI client

Đường dẫn: Windows `%ProgramFiles%\NetBird\netbird.exe`, rồi `PATH`; Linux `/usr/bin/netbird`, rồi `PATH`.
Chạy ở user context. Windows dùng `CREATE_NO_WINDOW`.

### `netbird status --json`

Timeout 5 s. Field đọc: xem `NetbirdStatus` trong data-model. Fixture:
`crates/polym-core/tests/fixtures/status-0.84.1-idle.json` (output thật ở S3) và các biến thể dựng từ nó
(`connected`, `connecting`, `needslogin`, `loginfailed`, `sessionexpired`, `mgmt-error-pending`).

### `netbird up --management-url https://{domain}:443`

- Không thêm `--no-browser`; client tự mở trình duyệt.
- Đọc stdout và stderr theo dòng. URL `https://{domain}/…` đầu tiên → `login_url`. **Chưa xác minh** định
  dạng dòng chứa URL.
- Kết thúc mã 0 khi đã kết nối. Mã khác 0 → lấy 4 KiB cuối output để phân loại.
- Timeout cả luồng 5 phút → kill, `LOGIN_TIMEOUT`.

### `netbird down`

Chỉ dùng khi `management.url` khác `https://{domain}:443`, trước khi `up`.

### Chuỗi phân loại (`classify`)

| Chuỗi con (không phân biệt hoa thường) | Signal | Đã xác minh |
|---|---|---|
| `pending approval` | `Pending` | trong source v0.84.1 (`user is pending approval`, `user is pending approval by owner <email>`); chưa thấy trên output thật của CLI |
| `user is blocked` | `Blocked` | trong source v0.84.1; chưa thấy trên output thật |

Không khớp chuỗi nào mà `up` lỗi và `daemonStatus` là `NeedsLogin`/`Idle` → `Ambiguous`, gọi onboard
`/pending` (research R7). Output thật khi pending MUST được thêm vào fixture
`up-0.84.1-pending.txt` sau E2E.
