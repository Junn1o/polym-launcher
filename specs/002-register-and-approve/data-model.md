# Data Model: Đăng ký bằng lời mời và tự duyệt tài khoản

Launcher không có cơ sở dữ liệu. Mọi thực thể dưới đây sống trong bộ nhớ của tiến trình. Thứ duy nhất ghi
xuống đĩa là file log (đã che bí mật).

## InviteToken

| Field | Kiểu | Quy tắc |
|---|---|---|
| `value` | chuỗi | `nbi_` + 36 ký tự `[A-Za-z0-9]` (research R4). Chỉ lộ qua `expose()` khi dựng URL |

- Tạo bằng `parse_invite_input(raw, domain)`. Lỗi: `NotInvite` (không gửi request).
- `Display`/`Debug`: `nbi_ab…` (6 ký tự đầu).

## Invite

Kết quả `GET /api/users/invites/{token}`.

| Field | Kiểu | Ghi chú |
|---|---|---|
| `email` | chuỗi | Hiện đầy đủ; dùng lại ở màn "Hãy đăng nhập… bằng email <email>" |
| `name` | chuỗi | |
| `invited_by` | chuỗi | |
| `expires_at` | thời điểm UTC (RFC 3339) | Hiện theo giờ địa phương, dạng `dd/MM/yyyy HH:mm` |
| `valid` | bool | `false` hoặc `expires_at` < bây giờ → `InviteExpired` |

## PasswordDraft (chỉ ở frontend và lệnh `invite_accept`)

| Field | Kiểu | Quy tắc |
|---|---|---|
| `password` | `Secret` | Không cắt khoảng trắng. Không log. Bị xoá sau khi gửi hoặc khi rời màn |
| `confirm` | `Secret` | Phải giống hệt `password` |

## PolicyReport

Kết quả `polym_pwpolicy::evaluate(password, confirm)`.

| Field | Kiểu | Điều kiện đạt |
|---|---|---|
| `min_len` | bool | ≥ 8 ký tự |
| `upper` | bool | Có `char::is_uppercase` |
| `digit` | bool | Có `0`–`9` |
| `special` | bool | Có ký tự không phải chữ/số (kể cả khoảng trắng) |
| `matches` | bool | Hai ô giống hệt nhau |
| `max_len` | bool | ≤ 128 ký tự (chỉ hiện khi sai) |
| `no_control` | bool | Không có ký tự điều khiển/xuống dòng (chỉ hiện khi sai) |

`ok()` = tất cả `true`. Nút "Tạo tài khoản" bật khi `ok()` và không có request đang chạy.

## PendingAccount

Một dòng của `GET /polym/onboard/pending` (onboard-api 001).

| Field | Kiểu | Ghi chú |
|---|---|---|
| `id` | chuỗi | Gửi lại trong `POST /approve` |
| `name` | chuỗi | Có thể rỗng: thẻ hiện email làm tiêu đề |
| `email` | chuỗi | Luôn hiện đầy đủ |
| `idp` | `google` \| `local` \| `other` | Biểu tượng và nhãn: Google / Email / Khác |
| `registered_at_estimate` | thời điểm UTC | Hiện dạng "tạo 3 phút trước" |

Danh sách giữ nguyên thứ tự gateway trả (mới nhất trước); frontend không sắp lại.

## NetbirdStatus

Các field đọc từ `netbird status --json` (S3, client 0.84.1). Field thiếu → giá trị rỗng, không lỗi.

| Field JSON | Kiểu | Dùng cho |
|---|---|---|
| `daemonStatus` | `Idle` \| `Connecting` \| `Connected` \| `NeedsLogin` \| `LoginFailed` \| `SessionExpired` \| khác | Map trạng thái (giá trị khác → `Unknown`) |
| `management.url` | chuỗi | So với `https://{domain}:443` |
| `management.connected` | bool | Hiển thị |
| `management.error` | chuỗi | Tìm `pending approval`, `user is blocked` |
| `netbirdIp` | chuỗi CIDR | Hiện IP ở màn đã kết nối (bỏ `/16`) |
| `fqdn` | chuỗi | Hiện tên máy (phần trước dấu chấm đầu tiên) |
| `peers.connected`, `peers.total` | số | Thanh trạng thái "N máy online" |

## UpOutcome

| Field | Kiểu | Ghi chú |
|---|---|---|
| `login_url` | chuỗi tuỳ chọn | URL `https://{domain}/…` đầu tiên thấy trong output |
| `exit` | `Running` \| `Ok` \| `Failed(code)` \| `Killed` | |
| `output_tail` | chuỗi | 4 KiB cuối stdout+stderr, chỉ để phân loại và log |

## Signal

Kết quả `classify(up, status)` (research R7): `Connected`, `Connecting`, `NeedsLogin`, `Pending`,
`Blocked`, `LoginFailed`, `SessionExpired`, `Ambiguous`.

## AppState

Trạng thái do `Supervisor` giữ; UI vẽ theo `Snapshot` của nó.

| State | Màn | Thanh trạng thái |
|---|---|---|
| `Starting` | Màn chờ "Đang kiểm tra…" | vàng |
| `NotInstalled` | "Máy chưa cài NetBird. Hãy liên hệ admin" | đỏ |
| `Welcome { notice }` | Màn chào: "Đăng nhập", "Đăng ký bằng link mời"; `notice` ∈ {không, hết phiên, đăng nhập chưa xong} | xám |
| `Register(RegisterStep)` | Màn đăng ký | xám |
| `LoggingIn { login_url, email }` | "Hãy đăng nhập trong cửa sổ trình duyệt…", nút "Mở lại trình duyệt"; `email` chỉ có khi vừa đăng ký xong (`Invite.email`) | vàng |
| `Connecting` | "Đang kết nối…" | vàng |
| `Pending { approved_at }` | Màn "Duyệt tài khoản" (tự động) | vàng "Chờ duyệt" |
| `Blocked` | "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin" | đỏ |
| `Connected { ip, name, peers_online }` | Panel chính tối thiểu | xanh |
| `Error { code, retry }` | Màn lỗi chung | đỏ |

`RegisterStep`: `Editing` | `Done(email)`. Supervisor chỉ biết người dùng đang ở màn đăng ký hay đã tạo xong tài khoản. Các bước con (nhập mã, đang tra, đặt mật khẩu, đang gửi) là trạng thái cục bộ của `Register.svelte`, dựa trên kết quả của lệnh `invite_lookup` và `invite_accept`.

### Chuyển trạng thái chính

```
Starting ──locate fail──────────────────────────► NotInstalled
Starting ──status──► classify:
   Connected ──────────────────────────────────► Connected
   Connecting ─────────────────────────────────► Connecting
   Idle/NeedsLogin + management.error chứa pending approval ──► Pending
   Idle/NeedsLogin + management.error chứa user is blocked ───► Blocked
   Idle/NeedsLogin, không có chuỗi nào ─────────► Welcome (không gọi /pending)
   SessionExpired ─────────────────────────────► Welcome{hết phiên}
   (mgmt url sai) ──down; up──────────────────► LoggingIn
Welcome ──"Đăng nhập"──up──────────────────────► LoggingIn
Welcome ──"Đăng ký bằng link mời"──────────────► Register(Editing)
Register(Done) ──tự động sau 2 s──up───────────► LoggingIn
LoggingIn/Connecting ──classify──►
   Connected ──────────────────────────────────► Connected
   Pending ────────────────────────────────────► Pending
   Blocked ────────────────────────────────────► Blocked
   LoginFailed ────────────────────────────────► Error{LOGIN_FAILED}
   Ambiguous ──GET /pending──► không rỗng ─────► Pending
                             └ rỗng ───────────► Welcome{đăng nhập chưa xong}
                             └ lỗi ────────────► Error{ONBOARD_UNREACHABLE}
   quá 5 phút ─────────────────────────────────► Error{LOGIN_TIMEOUT}
Pending ──approve ok / NOT_PENDING──up─────────► LoggingIn (approved_at = now)
LoggingIn ──Pending, now - approved_at < 30 s──chờ 5 s, up──► LoggingIn
LoggingIn ──Pending, ≥ 30 s────────────────────► Error{APPROVED_STILL_PENDING}
Pending ──"Đăng nhập lại"──up──────────────────► LoggingIn
Error ──"Thử lại"──────────────────────────────► Starting (hoặc lặp lại hành động lỗi)
```

Duyệt từ mục "Duyệt TK" khi `Connected` không đổi `AppState` (FR-029).

## LauncherError

Mã ổn định, dùng trong UI, log và gói chẩn đoán. Câu tiếng Việt nằm ở `contracts/ui-screens.md`.

`NOT_INVITE`, `INVITE_EXPIRED`, `INVITE_INVALID`, `EMAIL_TAKEN`, `WEAK_PASSWORD`, `NO_NETWORK`,
`SERVER_ERROR`, `NETBIRD_NOT_INSTALLED`, `NETBIRD_CLI_FAILED`, `LOGIN_TIMEOUT`, `LOGIN_FAILED`,
`ACCOUNT_BLOCKED`, `ONBOARD_UNREACHABLE`, `APPROVE_NOT_FOUND`, `APPROVE_NOT_PENDING`,
`APPROVED_STILL_PENDING`, `UPSTREAM_UNAVAILABLE`, `BUSY`.

`BUSY` chỉ dùng nội bộ: lệnh trùng khi lệnh trước chưa xong. Frontend không hiện câu nào cho mã này vì nút đã bị khoá.

## DiagnosticBundle

| Field | Nguồn |
|---|---|
| `code` | `LauncherError` |
| `launcher_version` | `CARGO_PKG_VERSION` |
| `os` | tên + version OS |
| `netbird_version` | `netbird version` nếu chạy được |
| `log_tail` | 50 dòng cuối `launcher.log` |

Trước khi copy: che mọi chuỗi khớp `nbi_[A-Za-z0-9]{8,}` thành dạng rút gọn. Không bao giờ chứa mật khẩu.

## FeatureFlags

| Field | Kiểu | Mặc định | Nguồn |
|---|---|---|---|
| `approve_pending` | bool | `true` | `[features].approve_pending` của file `launcher.toml` (research R12) |
