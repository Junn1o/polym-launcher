# Contract: Private API (chỉ trong VPN)

- Gốc: `http://<IP wt0 server>:7000`, hiện `http://100.89.253.110:7000`.
- Không có TLS: WireGuard đã mã hoá đường truyền (D5).
- Body tối đa 64 KiB. Định dạng lỗi giống `onboard-api.md`.
- **Danh tính**: chuỗi IP nguồn của socket → peer → user (research R5). Mọi endpoint trả 403 `UNKNOWN_PEER` khi
  không xác định được. Không có endpoint nào nhận `user_id` từ client.

## `GET /me`

200:
```json
{ "user_id": "…", "email": "an@cty.vn", "name": "An", "role": "user", "idp": "local",
  "peer_id": "…", "peer_name": "may-an", "ip": "100.89.10.5" }
```

## `POST /recovery/enroll`

Request:
```json
{ "device_id": "uuid-v4" }
```
- 200 `{ "recovery_key": "<43 ký tự>" }`. Key chỉ trả một lần, UPSERT theo `(user_id, device_id)`.
- 403 `ADMIN_RESET_FORBIDDEN` hoặc `NOT_LOCAL_USER`: không cấp key cho tài khoản không được reset.

## `POST /password/reset`

Request:
```json
{ "new_password": "…" }
```
- 200 `{ "ok": true }`
- Lỗi: 400 `WEAK_PASSWORD`, 403 `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`, `UNKNOWN_PEER`, 503.

Thứ tự kiểm tra giống onboard, chỉ bỏ bước key.

## `GET /smb-credential`

200:
```json
{ "host": "polym-server.<nb-dns-domain>", "ip": "100.89.253.110", "user": "polym", "password": "…" }
```
- `host` lấy từ `dns_label` của peer có IP `server_wt0_ip`.
- `ip` là `server_wt0_ip`. Client map share bằng `ip`: tên `host` chỉ phân giải được khi DNS của NetBird bật
  trên client (tắt bằng `--disable-dns`, hoặc bị phần mềm như Cloudflare WARP ghi đè). Kiểm thực tế
  2026-12-06: Win11 không phân giải được `host`, map bằng `ip` thành công.
- `password` đọc từ file mỗi request.
- Response có header `Cache-Control: no-store`.

## `GET /peers`

200: các peer online (`connected == true`) có user, trừ chính người gọi.
```json
[ { "peer_id": "…", "peer_name": "may-binh", "user_name": "Bình", "email": "binh@cty.vn",
    "ip": "100.89.10.7", "receiving": true } ]
```
`receiving` là `true` khi máy đó báo presence `true` trong 90 s gần nhất.

## `POST /presence`

Request:
```json
{ "receiving": true }
```
- 200 `{ "ok": true }`.
- Client gọi mỗi 30 s khi đang bật nhận file, và gọi `false` khi tắt.

## `PUT /peer-name`

Request:
```json
{ "name": "may-ke-toan-an" }
```
- 200 `{ "ok": true, "name": "may-ke-toan-an" }`
- Lỗi:
  - 400 `BAD_REQUEST` (quy tắc tên, xem data-model);
  - 409 `NAME_TAKEN`;
  - 503.

Hành vi: GET peer của người gọi, rồi PUT, giữ nguyên các cờ (research R4). Sau đó xoá cache identity.

## `GET /release`

- 200: nội dung `manifest.json` nguyên văn, `Content-Type: application/json`.
- 404 `NOT_FOUND` khi chưa có manifest.

## `GET /release/{file}`

- Phục vụ file trong `release_dir`. Hỗ trợ `Range` / `206`, `HEAD`.
- `{file}` chứa `/`, `\`, `..` hoặc là đường dẫn tuyệt đối thì trả 400.
- Không tồn tại thì trả 404.
