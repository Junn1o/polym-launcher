# Contract: Launcher gọi gateway onboard

Hợp đồng phía server: `specs/001-polym-gateway-server/contracts/onboard-api.md`. Tài liệu này chỉ ghi phần
launcher dùng và cách dịch kết quả.

Gốc `https://{domain}/polym/onboard`. Không xác thực (D14). Timeout 10 s.

## `GET /pending`

Dùng ở màn duyệt (mở, "Làm mới", tự làm mới 15 s) và ở nhánh `Ambiguous` của `classify`.

| Kết quả | Launcher |
|---|---|
| 200 `[]` | Màn trống: "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước" (hoặc `Welcome{login_incomplete}` khi đang ở nhánh `Ambiguous`) |
| 200 mảng | Thẻ theo thứ tự trả về |
| 503 `UPSTREAM_UNAVAILABLE` | `UPSTREAM_UNAVAILABLE` |
| Lỗi mạng | `NO_NETWORK` |
| Mã khác | `SERVER_ERROR` |

Field `idp` lạ (không phải `google`/`local`) được coi là `other`. Field thiếu → bỏ qua dòng đó và ghi log
cảnh báo, không làm hỏng cả danh sách.

## `POST /approve`

Request `{ "user_id": "<id>" }`.

| Kết quả | Launcher |
|---|---|
| 200 `{ "ok": true }` | "Đã duyệt". `origin=auto`: chạy lại `up` (retry ≤ 30 s). `origin=menu`: không đụng kết nối |
| 409 `NOT_PENDING` | `APPROVE_NOT_PENDING`: "Tài khoản này đã được duyệt", làm mới danh sách; `origin=auto` thì xử lý như 200 |
| 404 `NOT_FOUND` | `APPROVE_NOT_FOUND`: báo, làm mới danh sách |
| 503 | `UPSTREAM_UNAVAILABLE` |
| Lỗi mạng | `NO_NETWORK` |
| Mã khác | `SERVER_ERROR` |

Trong lúc chờ, mọi nút "Đây là tôi – Duyệt" bị khoá (FR-023).
