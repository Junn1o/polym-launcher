# Contract: phân lớp giao diện

Mỗi vùng thuộc đúng một lớp (FR-002). Không chồng kính lên kính; thứ nằm trong kính chỉ dùng lớp tô nhẹ
(`lg-inner`, `lg-btn`, `lg-field`, `lg-seg`, `lg-item`, `lg-mark`). Mỗi vùng tối đa một `lg-btn primary` (FR-016).

| Vùng | Thành phần | Lớp |
|---|---|---|
| Thanh trạng thái | `components/StatusBar.svelte` | `data-glass="bar"`, cố định trên cùng (FR-019) |
| Cột trái (rail) | `<nav>` trong `screens/Home.svelte` | `data-glass="nav"`, 64 px thu gọn / 108 px mở (FR-018) |
| Ô Trang chủ (kết nối, Hộp thư, Ổ mạng, Công cụ ghim, Thông báo, công tắc) | `screens/Home.svelte` trang `home` | `data-glass="pane"` mỗi ô, lưới 6 cột (FR-020) |
| Khối nội dung các màn (Công cụ, Đang chạy, Gửi file, Ổ mạng, Đổi tên, Tài khoản, Welcome, Register, ResetPassword, Pending, Blocked, NotInstalled, Checking, Connecting, LoggingIn, ErrorScreen, UpdateRequired) | khối bao ngoài hiện có | `data-glass="pane"` |
| Thẻ con trong khối (ToolCard, DriveCard, TransferCard, PendingCard, ErrorPanel, PolicyList, RuleList, PeerList) | | `lg-inner` / `lg-item`, không phải pane |
| Hộp thoại (ConfirmDialog, OfferDialog, UpdateDialog), danh sách máy online bung ra, thông báo "đã cập nhật" | | `data-glass="pop"` |
| Chữ nằm thẳng trên nền (nếu có) | | `lg-on-wall` |

## Thuộc tính trên `html`

| Thuộc tính | Ai đặt | Ý nghĩa |
|---|---|---|
| `data-lg` | bộ kính (`prefs.on`) | Có = chế độ kính; không có = phẳng |
| `data-lg-*` khác | bộ kính | Nội bộ bộ vẽ, app không đặt |
| `data-wall="transparent"` | `lib/appearance.svelte.ts` | Nền Trong suốt: `html`/`body` không vẽ nền |

## Rail (FR-018)

- Mỗi mục: `aria-label` = tên, `title` = tên khi thu gọn; mở rộng: icon trên, tên dưới, căn giữa.
- Mở khi `:hover` hoặc `:focus-within`, thu khi rời; đổi bằng `LiquidGlass.slide`.
- Mục đang mở (`aria-current="page"`) và chấm báo (hộp thư mới, lỗi tool chưa xem) thấy được khi thu gọn.
- Chân cột: avatar (chữ viết tắt) + tên người dùng, mở trang Tài khoản.

## Chế độ phẳng

Cùng DOM, cùng thứ tự focus; chỉ khác chất liệu: không `data-lg` thì các `data-glass` là nền đặc `--panel`, viền `--border`.
