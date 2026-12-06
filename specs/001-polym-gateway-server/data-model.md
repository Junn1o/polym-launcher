# Data Model: Polym Gateway

## Lưu trữ bền (SQLite `/var/lib/polym/gateway.db`)

### `recovery`

| Cột | Kiểu | Ràng buộc |
|---|---|---|
| `user_id` | TEXT | NOT NULL. Id user NetBird |
| `email` | TEXT | NOT NULL. Lưu để `revoke-recovery` tra nhanh; được cập nhật khi enroll |
| `device_id` | TEXT | NOT NULL. UUID v4 do launcher sinh, độ dài 36 |
| `key_hash` | TEXT | NOT NULL. Chuỗi PHC argon2id |
| `created_at` | TEXT | NOT NULL. RFC 3339 UTC |

- PRIMARY KEY `(user_id, device_id)`. INDEX `(email)`.
- Enroll là UPSERT: thay `key_hash` và `created_at` của đúng cặp đó.
- `revoke-recovery <email>`: `DELETE WHERE email = ?` (không phân biệt hoa thường), trả số dòng đã xoá.
- Chỉ được enroll cho user có role `user` và `idp_id == local` (FR-004 của spec 003, kiểm lại ở gateway).

### `pending_seen`

| Cột | Kiểu | Ràng buộc |
|---|---|---|
| `user_id` | TEXT | PRIMARY KEY |
| `first_seen_at` | TEXT | NOT NULL, RFC 3339 |

- Ghi khi `/pending` gặp một user pending lần đầu.
- Xoá khi user không còn pending, dọn mỗi lần gọi `/pending`.

### `audit`

| Cột | Kiểu |
|---|---|
| `id` | INTEGER PK |
| `at` | TEXT RFC 3339 |
| `action` | TEXT: `approve`, `password_reset_private`, `password_reset_onboard`, `recovery_enroll`, `recovery_revoke`, `peer_rename`, `smb_rotate` |
| `target_user_id` | TEXT NULL |
| `source_ip` | TEXT NULL. Private: IP socket. Onboard: IP client theo research R15 (`X-Forwarded-For` cuối, chỉ khi socket peer = `trusted_proxy`) |
| `result` | TEXT: `ok` hoặc mã lỗi |

- Không bao giờ lưu mật khẩu, key, PAT.
- Giữ 180 ngày; dọn lúc khởi động.
- Mỗi dòng cũng được ghi ra journald (FR-004).

## Trong bộ nhớ

### `Presence`

`peer_id → { receiving: bool, last_seen: Instant }`

- Hết hạn 90 s. Hết hạn thì coi `receiving = false`; mục được dọn sau 10 phút.
- Mất khi restart; client báo lại mỗi 30 s.

### `IdentityCache`

`{ peers_by_ip: Map<IpAddr, Peer>, users_by_id: Map<String, User>, fetched_at }`

- TTL 60 s, làm mới single-flight.
- NetBird lỗi: dùng bản cũ thêm tối đa 5 phút, quá thì `UPSTREAM_UNAVAILABLE`.

## Dữ liệu suy ra từ NetBird (không lưu)

### `User` (từ `GET /api/users`)

Các trường dùng: `id`, `email`, `name`, `role` (`owner|admin|user|…`), `is_service_user`, `is_blocked`,
`pending_approval`, `idp_id`, `last_login`.

`idp` của Polym: `local` nếu `idp_id == "local"`, `google` nếu `idp_id` bắt đầu bằng `google`, ngược lại
`other`. Xem research R2.

### `Peer` (từ `GET /api/peers`)

Các trường dùng: `id`, `name`, `ip`, `user_id`, `dns_label`, `connected`, `ssh_enabled`,
`login_expiration_enabled`, `inactivity_expiration_enabled`, `approval_required`.

## Secret dạng file

| File | Quyền | Nội dung |
|---|---|---|
| `/etc/polym/pat` | 0640 root:polym-gw | PAT service user `polym-gateway` (admin tự đặt) |
| `/etc/polym/smb-password` | 0640 root:polym-gw | Mật khẩu Samba user `polym` |
| `/etc/polym/gateway.toml` | 0640 root:polym-gw | Cấu hình, không chứa secret |

## Cấu hình `gateway.toml`

```toml
domain = "vpn.junnio.online"
netbird_api = "https://vpn.junnio.online"   # hoặc http://172.30.0.x nội bộ
pat_file = "/etc/polym/pat"
smb_password_file = "/etc/polym/smb-password"
smb_user = "polym"
onboard_listen = "172.30.0.1:8091"
trusted_proxy = "172.30.0.10"               # IP Traefik; chỉ tin X-Forwarded-For từ IP này
private_listen = "100.89.253.110:7000"
server_wt0_ip = "100.89.253.110"
netbird_container = "netbird-server"
release_dir = "/disk/polym/release/launcher"
tool_config = "/disk/polym/tool/launcher.toml"
db_path = "/var/lib/polym/gateway.db"
netbird_range = "100.64.0.0/10"
```

`private_listen`, `server_wt0_ip`, `trusted_proxy` do `install.sh` quản lý và cập nhật mỗi lần chạy
(research R20); các khoá khác admin tự sửa, script không ghi đè.

## Cấu hình dọn share `/etc/default/polym-cleanup`

| Khoá | Mặc định | Ràng buộc |
|---|---|---|
| `CLEANUP_DAYS` | 7 | số nguyên 1–365; áp cho file ngoài `_inbox` |
| `INBOX_DAYS` | 30 | số nguyên 1–365; áp cho file trong `_inbox/<user>/` |

## Quy tắc kiểm tra

| Trường | Quy tắc |
|---|---|
| `new_password` | ≥ 8 ký tự, ≥ 1 chữ hoa, ≥ 1 chữ số, ≥ 1 ký tự không phải chữ/số (kể cả khoảng trắng); tối đa 128 |
| `email` | regex R7, ≤ 254 |
| `device_id` | UUID v4 |
| `recovery_key` | base64url 43 ký tự |
| `name` (peer) | `^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$` sau khi chuyển chữ thường; không trùng peer khác (không phân biệt hoa thường) |
| `user_id` (approve) | không rỗng, ≤ 256 |

## Trạng thái của user pending

```text
pending (pending_approval=true, is_blocked=true)
   └─ POST /approve ─► active (pending_approval=false, is_blocked=false)
active ─ POST /approve ─► 409 NOT_PENDING (không đổi)
```
