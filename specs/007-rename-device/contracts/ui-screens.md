# Contract: giao diện "Đổi tên"

## Điều hướng

- Mục "Đổi tên" (icon Lucide `PenLine`) trên thanh điều hướng của `Home.svelte`, cạnh "Ổ mạng". Ẩn khi
  `features.rename_desktop = false` (FR-030). Hiện trên cả Windows và Fedora.
- Màn mới `screens/Rename.svelte`, hai thẻ xếp dọc. Mỗi thẻ có một nút chính.

## Thẻ "Tên trong mạng"

- Dòng "Tên hiện tại: **may-an**" và câu "Tên đồng nghiệp thấy khi gửi file cho bạn".
- Ô nhập; bên dưới danh sách điều kiện (dùng lại kiểu hiển thị của `PolicyList`), cập nhật mỗi lần gõ qua
  `rename_check`.
- Có `suggestion`: dòng "Gợi ý: **may-cua-an**" kèm nút "Dùng tên này" (điền vào ô).
- Nút chính "Lưu": khoá khi `ok = false` hoặc đang gửi.
- Thành công: thông báo "Đã đổi tên trong mạng", tên hiện tại đổi theo, ô nhập xoá.
- Chưa kết nối: thẻ mờ, câu "Cần kết nối mạng công ty để đổi tên trong mạng" (FR-007).
- `unsynced`: dải "Chưa đồng bộ được tên trong mạng thành **ketoan-an**" + "Thử lại" (gọi `rename_network`).
- Lỗi `NAME_TAKEN`: "Tên này đã có máy khác dùng. Hãy chọn tên khác".

## Thẻ "Tên máy Windows" (Fedora: "Tên máy")

- Tiêu đề có icon khiên (Lucide `ShieldCheck`) trên Windows.
- Windows: câu cảnh báo "Cần quyền quản trị và khởi động lại máy". Fedora: không có câu khởi động lại.
- Dòng "Tên hiện tại", và khi `pending`: "Đang chờ khởi động lại để dùng tên **KETOAN-AN**".
- Ô nhập + điều kiện + gợi ý như thẻ trên, theo quy tắc `Windows`/`Linux`. Gõ quá 15 ký tự: không cắt, điều kiện
  "Tối đa 15 ký tự" hiện đỏ.
- Nút chính "Đổi tên máy". Khi đang chờ UAC: nút quay, câu "Hãy bấm Có trên hộp thoại của Windows".
- Domain: thẻ mờ, "Máy này do bộ phận IT quản lý tên. Hãy liên hệ IT" (FR-018).
- Thành công (Windows): `ConfirmDialog` "Tên máy mới có hiệu lực sau khi khởi động lại. Khởi động lại ngay?" với
  "Khởi động lại ngay" / "Để sau".
  - "Khởi động lại ngay" → `ConfirmDialog` thứ hai "Hãy lưu các file đang mở. Máy sẽ khởi động lại ngay bây giờ" với
    "Khởi động lại" / "Huỷ".
  - Đồng thời hiện kết quả đồng bộ: `Synced` → "Đã đổi tên trong mạng thành **ketoan-an**"; `Failed` → dải
    `unsynced` ở thẻ trên.
- Thành công (Fedora): "Đã đổi tên máy", không hỏi khởi động lại.

## Lỗi (tiếng Việt, qua `ErrorPanel`, có "Thử lại" và "Copy thông tin gửi admin")

| Mã | Câu | "Thử lại" |
|---|---|---|
| `NAME_TAKEN` | Tên này đã có máy khác dùng. Hãy chọn tên khác | Không (sửa tên) |
| `RENAME_CANCELLED` | Chưa đổi tên máy vì không được cấp quyền quản trị | Có |
| `RENAME_ELEVATION_BLOCKED` | Không thể yêu cầu quyền quản trị trên máy này | Có |
| `RENAME_DOMAIN_JOINED` | Máy này do bộ phận IT quản lý tên. Hãy liên hệ IT | Không |
| `RENAME_FAILED` | Chưa đổi được tên máy. Hãy thử lại hoặc gửi thông tin cho admin | Có |
| `RENAME_HELPER_MISSING` | Thiếu thành phần đổi tên máy. Hãy cài lại Polym | Không |

Lỗi mạng (`NO_NETWORK`, `UPSTREAM_UNAVAILABLE`, ...) dùng câu sẵn có, tên cũ giữ nguyên.

## Thanh trạng thái

Không sửa: tên lấy từ `Snapshot.connected.name`. Kiểm ở E2E rằng tên đổi trong 10 s sau khi lưu (research R2).
