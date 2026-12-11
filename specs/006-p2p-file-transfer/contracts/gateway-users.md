# Contract: gateway private `GET /users` (mới)

Cùng router private (`gateway/src/private/mod.rs`), cùng cách xác định người gọi (`Caller` theo IP nguồn). Dùng
`IdentityCache` có sẵn, không gọi thêm NetBird API.

Response 200, sắp theo `name` (không phân biệt hoa thường):

```json
[{ "user_id": "<id NetBird>", "name": "Bình", "email": "binh@…" }]
```

Lọc: `!is_service_user && !is_blocked && !pending_approval && id != caller.user.id`.

Lỗi: như các route private khác (`UNKNOWN_PEER` khi IP không khớp peer nào, lỗi NetBird API như `/peers`).

Test-first (`gateway/tests/`): user pending, bị khoá, service user, chính người gọi đều không có trong kết quả; thứ
tự; dùng cache (không gọi NetBird lần hai trong TTL).

`GET /peers` thêm `user_id` cho mỗi máy (gửi vào hộp thư của người đang online nhưng không nhận trực tiếp).
Không đổi: `POST /presence`, `GET /me` (đã có `user_id`).
