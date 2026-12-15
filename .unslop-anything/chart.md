# Chart

Stack: Tauri 2, Svelte 5 (runes), TypeScript 5, CSS thuần (`launcher/src/app.css` + `<style>` từng component)
Platforms: Windows 10/11 desktop (WebView2), cửa sổ 960×640, tối thiểu 800×560; sáng và tối theo hệ điều hành. Fedora (WebKitGTK) chỉ kiểm từ mã; Fedora ẩn ổ mạng, công cụ, gửi file.
Visits: on

## Top tasks
1. Vào mạng công ty: Welcome → đăng nhập trình duyệt → Connecting → Trang chủ.
2. Từ Trang chủ: mở ổ mạng, chạy công cụ đã ghim, nhận/gửi file.
3. Khi hỏng: đọc câu lỗi, bấm "Thử lại" hoặc "Copy thông tin gửi admin".

## Users and context
Nhân viên văn phòng không rành máy, ngồi bàn, chuột và bàn phím. Launcher chạy nền cả ngày, mở cửa sổ khi cần.
Toàn bộ chữ tiếng Việt đời thường, không lộ tên lệnh kỹ thuật (hiến chương VIII).

## Brand
- Color: `--accent` mặc định `#2f6fed` (`app.css`); admin đổi qua `[ui] accent` trong `launcher.toml`, `App.svelte` ghi đè lúc chạy. Không có bản tối riêng.
- Type: Segoe UI, `system-ui` dự phòng; 14px, line-height 1.5, số `tabular-nums`. Hai độ đậm: thường và 600.
- Keep: tiêu đề cửa sổ theo `ui.title` của `launcher.toml`, hiện chữ hoa giãn chữ ở thanh trạng thái như wordmark; màu trạng thái `--ok`, `--warn`, `--err`, `--neutral-bg`. Chữ trên nền `--accent` tự chọn trắng/đen theo độ sáng (chủ dự án chọn, 2026-12-15).
- Signature: chữ cái ổ (P: R: T:) in lớn bằng `--mono` ở Trang chủ và màn Ổ mạng; xanh lá khi kết nối, đỏ khi lỗi. Chủ dự án duyệt, 2026-12-15.
- Layout: nền phẳng, nhóm bằng khoảng trắng và đường kẻ, không thẻ viền; màn lần đầu căn trái. Chủ dự án duyệt, 2026-12-15.
- Style: monochrome (2026-12-15). Nền trắng/`#0a0a0a`, thang xám trung tính, `--radius` 6px, nút và ô nhập cao 36px. Accent chỉ ở nút chính, mục đang chọn, focus, link.

## Accepted
- Bề rộng 375/768/1280/1920 và zoom kiểu điện thoại: app desktop cố định 800–960 px, chỉ kiểm 960 và 800. Quyết định trong spec 009, 2026-12-15.
- `tracked-caps-label` `StatusBar.svelte` `.brand`: tên app từ `launcher.toml` đóng vai wordmark. Chủ dự án, 2026-12-15.
- `status-dot` `StatusBar.svelte` `.dot`: chấm luôn kèm chữ trạng thái, theo tone. 2026-12-15.
- `status-dot` `Home.svelte` `.badge`: chấm đỏ ở mục "Gửi file" chỉ khi có file chờ hoặc lần gửi lỗi, kèm chữ cho trình đọc màn hình. 2026-12-15.
- Waiver của style monochrome: bảng màu một accent (accent là màu thương hiệu, màu trạng thái mang nghĩa). 2026-12-15.

## Off limits
- Logic chọn màn trong `launcher/src/App.svelte`, `launcher/src/lib/ipc.ts`, mọi thứ trong `launcher/src-tauri/`.
- Ba thành phần của lỗi: câu giải thích, "Thử lại", "Copy thông tin gửi admin".
- Thứ tự và tên mục điều hướng của Trang chủ, công tắc ở Trang chủ: hỏi trước khi đổi.
