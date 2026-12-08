# Contract: Launcher gọi gateway (private và onboard)

Hợp đồng phía server: `specs/001-polym-gateway-server/contracts/private-api.md` và `onboard-api.md`. File này chỉ
ghi cách launcher dùng chúng. Lỗi server luôn có dạng `{"error":{"code","message"}}`; launcher chỉ đọc `code`.

## Gốc URL

| Kênh | Gốc | Nguồn |
|---|---|---|
| private | `POLYM_PRIVATE_BASE`, mặc định `http://100.89.253.110:7000` | build-time (research R1) |
| onboard | `https://{POLYM_DOMAIN}/polym/onboard` | 002 |

Mọi lỗi `reqwest` log bằng `e.without_url()` (bẫy đã gặp ở 002).

## Private (chỉ gọi khi `Connected`)

| Gọi | Timeout | Thành công | Ghi chú |
|---|---|---|---|
| `GET /me` | 10 s | `AccountInfo` | trường lạ bỏ qua; thiếu `email`/`idp`/`role` → `SERVER_ERROR` |
| `POST /recovery/enroll {device_id}` | 10 s | `{recovery_key}` → `Secret` | không log body |
| `POST /password/reset {new_password}` | 20 s | `{ok:true}` | |

## Onboard

| Gọi | Timeout | Thành công |
|---|---|---|
| `POST /password/reset {email, device_id, recovery_key, new_password}` | 20 s | `{ok:true}` |

## Dịch lỗi

| HTTP / `code` | `LauncherError` | Ghi chú |
|---|---|---|
| 400 `WEAK_PASSWORD` | `WEAK_PASSWORD` | |
| 400 `BAD_REQUEST` | `SERVER_ERROR` | launcher gửi sai; log `warn` |
| 401 `INVALID_KEY` | `INVALID_KEY` | chỉ đường khoá; xoá khoá của email khỏi kho |
| 403 `ADMIN_RESET_FORBIDDEN` | `ADMIN_RESET_FORBIDDEN` | |
| 403 `NOT_LOCAL_USER` | `NOT_LOCAL_USER` | |
| 403 `UNKNOWN_PEER` | nội bộ `UnknownPeer` | chỉ private; `Handle` chuyển sang đường khoá (FR-023) |
| 503 `UPSTREAM_UNAVAILABLE` | `UPSTREAM_UNAVAILABLE` | |
| mã khác, body hỏng, 5xx khác | `SERVER_ERROR` | |
| lỗi kết nối, timeout | `NO_NETWORK` | private: cũng chuyển sang đường khoá |

Enroll lỗi bất kỳ: chỉ log (`code`, không body), không trả lên UI.

## Không bao giờ ghi ra log

`recovery_key`, `new_password`, body request/response của 3 lệnh enroll/reset. Log được: đường (`private`/`key`),
kết quả, `code`, email (đã có trong log 002).
