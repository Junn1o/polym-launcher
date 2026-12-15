# Style monochrome: toàn bộ màn đã kết nối

Lệnh: `style monochrome`. Chủ dự án duyệt hướng, cho đổi bố cục (giữ thứ tự và tên mục điều hướng).

## Đã đổi
- Token (`app.css`): nền `#ffffff`/`#0a0a0a`, chữ `#0a0a0a`/`#ededed`, phụ `#525252`/`#a3a3a3`, đường kẻ `#e5e5e5`/`#262626`, `--hover`, `--radius` 6px; chữ 15 -> 14px, `tabular-nums`; h1 28 -> 24px; nút, ô nhập 40 -> 36px; nút thường có hover.
- Thanh trạng thái: bỏ nền xanh khi kết nối bình thường (cảnh báo, lỗi vẫn tô nền), cao 48 -> 44px.
- Điều hướng: hàng 34px, icon 16, mục chưa chọn màu chữ phụ, mục chọn nền xám + vạch accent 2px.
- Trang chủ: ổ thành một dải ngăn bằng đường kẻ, không thẻ viền.
- Ổ mạng: mỗi ổ một hàng (chữ cái ổ, tên + trạng thái, nút bên phải); "Kết nối lại tất cả" thành nút thường.
- Công cụ: icon màu chữ phụ thay accent; hàng 44px.
- Đổi tên: đường kẻ giữa hai nhóm.
- Cỡ 12px -> 13px (StatusBar, TransferCard, Home), bo góc 8/10px -> `--radius`.

## Kiểm
svelte-check 0, vitest 37/37, wiring 121/121 handler, 12/12 field. Detector: chỉ `status-dot` đã chấp nhận.
Ảnh sáng/tối 960 và 800: Trang chủ, Công cụ, Gửi file, Ổ mạng, Đổi tên, Tài khoản.

## Chưa kiểm
Luồng lần đầu (Welcome, Register, Pending, ErrorScreen), hộp thoại, màn lỗi ổ, zoom 200%, trình đọc màn hình, cái nhìn mới từ sub-agent.
