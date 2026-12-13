# Contract: giao thức P2P (máy gửi → máy nhận)

HTTP/1.1, không TLS (đường hầm WireGuard của NetBird đã mã hoá). Máy nhận nghe `<IP NetBird>:47800`. Mọi body lỗi:
`{"code": "<CODE>"}`. Test-first (hiến chương X): mỗi dòng trong bảng dưới có ít nhất một test chạy trên loopback.

## Kiểm tra trước HTTP

- IP nguồn ngoài dải (R2) → đóng socket ngay, không trả gì.
- Listener tắt → không có gì nghe cổng (bên gửi thấy kết nối bị từ chối hoặc timeout).

## `POST /v1/offer`

Request:

```json
{
  "files": [{ "name": "bao-cao.xlsx", "size": 1048576, "sha256": "<64 hex thường>" }],
  "resume_of": "<transfer_id cũ, tuỳ chọn>"
}
```

Kiểm: 1–1000 file, `name` 1–255 ký tự, `size` ≥ 0, `sha256` đúng 64 hex, body ≤ 1 MiB. Sai thì 400 `BAD_OFFER`.

Xử lý theo thứ tự:

| Điều kiện | Trả |
|---|---|
| IP nguồn không có trong danh bạ (sau một lần tải lại) | 403 `UNKNOWN_SENDER` |
| Đã có 8 offer đang chờ | 503 `BUSY` |
| Dung lượng trống < phần còn thiếu + 100 MB | 507 `NO_SPACE` |
| Hiện popup; người nhận bấm "Từ chối" | 403 `DECLINED` |
| Hết 60 s không bấm | 403 `TIMEOUT` |
| Người nhận bấm "Chấp nhận" | 200 (dưới) |

```json
{ "transfer_id": "<uuid>", "received": [0] }
```

`received[i]` là số byte máy nhận đã có của file `i`: luôn 0 với offer mới. Với `resume_of` còn bản ghi, cùng
`peer_id` người gửi, cùng danh sách `name`/`size`/`sha256`: trả `transfer_id` cũ và số byte đã có. Khác danh sách
hoặc không còn bản ghi: coi như offer mới. Bên gửi giữ kết nối tới 75 s.

## `HEAD /v1/transfer/{id}/{index}`

200, header `Polym-Received: <n>`. `id` không tồn tại hoặc IP nguồn khác IP đã chấp nhận (cùng `peer_id` được tính
là khớp) → 404. File đã xong và khớp băm → `Polym-Received` = `size`, header `Polym-Done: 1`.

## `PUT /v1/transfer/{id}/{index}`

Header `Content-Range: bytes <start>-<end>/<size>` (file 0 byte: `bytes */0`), body là phần từ `start` đến hết file.

| Điều kiện | Trả |
|---|---|
| `id`/IP không khớp | 404 |
| `start` ≠ số byte đang có | 409 `OFFSET`, header `Polym-Received` |
| `size` khác offer | 400 `BAD_RANGE` |
| Ghi đĩa lỗi (đầy, quyền) | 507 `NO_SPACE` hoặc 500 `WRITE_FAILED` |
| Đủ `size` byte, băm khớp | 200 `{"saved_as": "<tên cuối cùng>"}`, file đã rename vào thư mục người gửi |
| Đủ byte, băm lệch | 422 `HASH_MISMATCH`, phần dở đã xoá |
| Kết nối đứt giữa chừng | phần đã ghi được giữ; bên gửi `HEAD` rồi `PUT` tiếp |

Lần truyền đã bị huỷ hoặc gián đoạn quá 5 phút mà chưa "Gửi tiếp" → 410 `GONE`.

## `DELETE /v1/transfer/{id}`

Bên gửi huỷ. 204. Máy nhận dừng, xoá phần dở, hiện "<người gửi> đã huỷ" (US2 #5).

## Phiên bản

Route ngoài bảng trên → 404. Bên gửi nhận 404 ở `POST /v1/offer` thì báo `P2P_OLD_VERSION`
("Máy của Bình cần cập nhật Polym").
