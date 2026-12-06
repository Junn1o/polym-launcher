# Contract: Onboard API (public)

- Gốc công khai: `https://vpn.junnio.online/polym/onboard`, qua Traefik router `polym-onboard`.
- Gateway nghe `172.30.0.1:8091` và nhận đúng đường dẫn có tiền tố `/polym/onboard` (Traefik không strip
  prefix).
- Content-Type: `application/json; charset=utf-8`. Body tối đa 16 KiB.
- Không có xác thực (D14). Không lộ PAT.

## Định dạng lỗi (dùng chung cho onboard và private)

```json
{ "error": { "code": "INVALID_KEY", "message": "Recovery key không hợp lệ" } }
```

| HTTP | `code` | Khi nào |
|---|---|---|
| 400 | `BAD_REQUEST` | JSON sai, thiếu trường, sai định dạng |
| 400 | `WEAK_PASSWORD` | Mật khẩu không đạt policy |
| 401 | `INVALID_KEY` | Email, device hoặc key không khớp (không nói phần nào sai) |
| 403 | `ADMIN_RESET_FORBIDDEN` | Role `owner`/`admin` |
| 403 | `NOT_LOCAL_USER` | User không phải local |
| 403 | `UNKNOWN_PEER` | (private) IP không ứng với peer có user |
| 404 | `NOT_FOUND` | User, file hoặc manifest không tồn tại |
| 409 | `NOT_PENDING` | Approve user không còn pending |
| 409 | `NAME_TAKEN` | (private) Tên peer trùng |
| 413 | `PAYLOAD_TOO_LARGE` | Body vượt giới hạn |
| 503 | `UPSTREAM_UNAVAILABLE` | NetBird API hoặc admin CLI lỗi, timeout; hoặc chờ lượt kiểm tra khoá quá 10 s |
| 500 | `INTERNAL` | Lỗi không lường trước (không kèm chi tiết) |

## `GET /polym/onboard/health`

200:
```json
{ "ok": true, "version": "0.1.0", "upstream": "ok", "vpn_ip": "ok" }
```
- `upstream`: `"ok"` hoặc `"error"` (lần gọi NetBird gần nhất trong cache).
- `vpn_ip`: `"ok"`, hoặc `"mismatch"` khi IPv4 hiện tại của `wt0` khác `private_listen` hay `wt0` chưa có
  IP (research R1).
- `ok` luôn `true` nếu tiến trình còn sống; endpoint luôn trả 200.

## `GET /polym/onboard/pending`

200: mảng, mới nhất trước.
```json
[
  { "id": "ChUx…", "name": "Nguyễn An", "email": "an@gmail.com",
    "idp": "google", "registered_at_estimate": "2026-12-06T06:30:54Z" }
]
```
- `idp` là `google`, `local` hoặc `other` (data-model).
- `registered_at_estimate` (thời điểm đăng ký ước tính, FR-011) lấy từ `last_login`, nếu không có thì
  `pending_seen.first_seen_at` (research R3).
- Chỉ gồm user có `pending_approval == true` và `is_service_user == false`.

## `POST /polym/onboard/approve`

Request:
```json
{ "user_id": "ChUx…" }
```
- 200 `{ "ok": true }`
- 409 `NOT_PENDING` khi user tồn tại nhưng không pending
- 404 `NOT_FOUND`
- 503

Hành vi: giữ mutex theo `user_id` (research R16), đọc lại user (bỏ qua cache), kiểm tra pending, gọi `POST /api/users/{id}/approve`, ghi audit, xoá
cache identity.

## `POST /polym/onboard/password/reset`

Request:
```json
{ "email": "an@cty.vn", "device_id": "3f0c…-uuid", "recovery_key": "<43 ký tự>", "new_password": "…" }
```

Thứ tự kiểm tra:
1. Định dạng (400).
2. Policy mật khẩu (`WEAK_PASSWORD`).
3. Tra user theo email. Không có user, hoặc không có dòng `(user_id, device_id)`, hoặc hash không khớp:
   `INVALID_KEY`, với thời gian xử lý tương đương.
4. Role `owner`/`admin`: `ADMIN_RESET_FORBIDDEN`.
5. Không phải local: `NOT_LOCAL_USER`.
6. Gọi wrapper. Lỗi thì 503.

Bước 3 chỉ chạy khi giành được 1 trong 4 lượt kiểm tra khoá; chờ quá 10 s thì 503 `UPSTREAM_UNAVAILABLE`
(research R6).

Kết quả:
- 200 `{ "ok": true }`.
- Key **không** bị huỷ sau khi dùng (spec 003).
