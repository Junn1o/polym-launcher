# Contract: Giao diện ổ mạng

Toàn bộ chỉ hiện trên Windows (`drives-changed` khác `null`).

## Thanh điều hướng

Thêm nút "Ổ mạng" (icon Lucide `HardDrive`) giữa "Trang chủ" và "Tài khoản" (Clarify Q3).

## Màn "Ổ mạng"

- Tiêu đề "Ổ mạng". Hành động chính (hiến chương VIII): nút "Kết nối lại tất cả", kiểu nút `primary`, tắt khi
  `busy` hoặc không `Connected`. Các nút trên thẻ là nút phụ.
- Ba thẻ theo thứ tự Share, Release, Tool:
  - dòng 1: `P:` + "Share"; dòng 2: "Đọc và ghi" / "Chỉ đọc";
  - trạng thái: "Đã kết nối" (xanh), "Đang kết nối…" (vàng), "Chờ kết nối mạng" (xám), "Lỗi" (đỏ) + câu lỗi;
  - nút "Mở" (chỉ khi `connected`), "Kết nối lại", "Đổi ký tự ổ".
- "Đổi ký tự ổ" mở danh sách từ `drives_free_letters`; chọn xong gọi `drives_change_letter`.
- Ổ lỗi hiện `ErrorPanel` có sẵn: câu lỗi, "Thử lại" (= `drives_reconnect(kind)`), "Copy thông tin gửi admin"
  (= `diagnostics_copy` với `drive`), và nút phụ theo mã lỗi (bảng dưới).

## Câu lỗi (`launcher/src/lib/messages.ts`)

| Mã | Câu | Nút phụ |
|---|---|---|
| `SMB_UNREACHABLE` | Không tới được máy chủ ổ mạng. Kiểm tra kết nối mạng công ty rồi thử lại | — |
| `SMB_AUTH` | Máy chủ từ chối đăng nhập ổ mạng. Hãy báo admin | — |
| `DRIVE_LETTER_TAKEN` | Ký tự {L}: đang được ổ khác dùng | "Đổi ký tự ổ" |
| `SMB_CONFLICT` | Máy đang có kết nối khác tới máy chủ này | "Gỡ kết nối cũ và thử lại" |
| `DRIVE_IN_USE` | Có file đang mở trên ổ {L}:. Đóng các file đó rồi thử lại | — |
| `SMB_DENIED` | Máy chủ không cho phép truy cập ổ này. Hãy báo admin | — |
| `SMB_SECURITY` | Máy này chưa đáp ứng yêu cầu bảo mật của ổ mạng. Hãy báo admin | — |
| `DRIVE_ELEVATED` | Launcher đang chạy bằng quyền quản trị nên ổ sẽ không hiện trong Explorer. Hãy đóng và mở lại launcher bình thường | — |
| `SMB_OTHER` | Không gắn được ổ mạng. Hãy thử lại hoặc báo admin | — |

## Trang chủ

Thẻ "Ổ mạng": cùng nội dung tóm tắt như thanh trạng thái, bấm vào mở màn "Ổ mạng".

## Thanh trạng thái

Khi `Connected`, sau phần NetBird thêm: "Ổ P: R: T: ✓" khi cả ba `connected`; "Đang kết nối ổ…" khi có ổ
`connecting`; "Ổ T: lỗi" (biểu tượng cảnh báo) khi có ổ `error`. Không `Connected` thì không hiện phần ổ.
