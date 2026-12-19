# Quickstart: kiểm 012 giao diện Cổ điển

## Chuẩn bị

1. `TMP`/`TEMP` = `G:/DATA/Project/ProjectCache/polym-launcher/tmp`.
2. `npm --prefix launcher run helper` (bắt buộc trước cargo có `polym-launcher`).
3. `npm --prefix launcher run tauri dev` — bản debug mở CDP 9222.
4. MCP chrome-devtools: `list_pages` → `select_page` trang launcher.
5. Bật Cổ điển nhanh (chỉ bản dev, T008): `evaluate_script` chạy `window.__polym.setAppearance({ mode: "classic" })`;
   đọc trạng thái bằng `window.__polym.look`. Khi kiểm như người dùng thì chọn ở Tài khoản › Giao diện.

## Test tự động

```powershell
npm --prefix launcher run test          # vitest: decideMode/sanitize/FRAME có case classic
npm --prefix launcher run check         # svelte-check 0 lỗi
cargo test -p polym-launcher            # Mode::Classic serde, lenient
cargo clippy -p polym-launcher -- -D warnings; cargo fmt --check
```

## Kịch bản

| # | Kịch bản | Mong đợi | Liên quan |
|---|---|---|---|
| 1 | Tài khoản › Giao diện › Kiểu = Cổ điển | đổi < 1 s; Độ mờ, Nền ẩn | FR-001, FR-016, SC-005 |
| 2 | Thoát hẳn, mở lại | mở thẳng Cổ điển, không nháy kính | FR-002 |
| 3 | Quay về Kính | Độ mờ, Nền còn giá trị cũ; kính như 011 | FR-003, FR-016 |
| 4 | Kéo thanh tiêu đề, nhấp đúp, 3 nút cửa sổ, kéo ra mép màn, Win+←, Alt+F4 | di chuyển; phóng to/thu về; Snap nửa màn; Đóng ẩn xuống khay | FR-019, FR-019b |
| 5 | Kéo mép, góc cửa sổ | đổi cỡ, không nhỏ hơn 800×560 | FR-019 |
| 6 | Lặp 4–5 ở Phẳng và Kính | như trên, nút theo phong cách 011 | FR-019 |
| 7 | Bấm "Polym", dùng ↑↓ Enter Esc, bấm ngoài | menu mở/đóng, mở đúng màn, focus trả về nút | US2, FR-006 |
| 8 | Tới mọi màn chỉ bằng bàn phím | ≤ 4 lần nhấn từ nút "Polym" | SC-006 |
| 9 | Alt trên màn Công cụ; mở File, Menu, Trợ giúp | gạch chân; lệnh vô hiệu khắc chìm | US3, FR-007 |
| 10 | Mỗi màn chính + luồng ngoài (Welcome, Register, Pending, Blocked, ErrorScreen, UpdateRequired) | `take_screenshot` đúng dáng; lỗi có "Thử lại" + "Copy thông tin gửi admin" | FR-004, FR-008 |
| 11 | Hộp thoại cập nhật, ConfirmDialog, OfferDialog | thanh tiêu đề + nút Đóng; Enter = nút mặc định; Esc = Hủy | FR-008 |
| 12 | Câu mẫu "Thiết lập ổ mạng – Người dùng ỦY QUYỀN" | đủ dấu, không đè dòng; `take_screenshot` phóng to | FR-010 |
| 13 | `ONLY=classic/light node contrast.mjs`, `classic/dark` | 0 chữ < 4,5:1 (trừ lệnh vô hiệu) | FR-009, SC-001 |
| 14 | `emulate` forced-colors active | màu hệ thống, bố cục giữ | FR-013 |
| 15 | Phóng to 200 % (`resize_page` + zoom), cửa sổ 800 px | không tràn; nút thanh tác vụ chỉ icon | FR-014 |
| 16 | Ngắt mạng / nối lại | icon vùng thông báo đổi < 2 s, chú thích đúng | US2 #4 |
| 17 | Đứng yên 10 s: `performance_start_trace` → `stop_trace` | không khung hình ngoài đồng hồ | FR-018, SC-007 |
| 18 | `take_snapshot` | 3 nút cửa sổ có tên; menu `role="menu"`; màn đang mở `aria-current="page"` | FR-012, FR-019b |
| 19 | Rà tài sản | font OFL + giấy phép kèm; icon tự vẽ; không chữ "Start"/"Windows"/"Microsoft" | FR-011, SC-008 |
| 20 | Build release, đo bộ cài và RAM idle ở Phẳng và Cổ điển | ≤ 15 MB, +≤ 0,5 MB; RAM ≤ 80 MB; WebView ≤ Phẳng + 10 % | SC-003, SC-004 |
| 21 | E2E 002–009 với Cổ điển bật | đạt như trước | SC-002 |
| 22 | Fedora: kéo, đổi cỡ, menu, font | như Windows | FR-019, IX |
| 23 | Người dùng xem máy thật | xác nhận "đúng phong cách cuối thập niên 90" | SC-008 |
| 24 | Giả máy không có tăng tốc đồ họa: đặt `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-gpu --remote-debugging-port=9222` rồi chạy bản dev; kiểm `window.__polym.look.env.webgl === false`, chọn Cổ điển | Cổ điển hiện y như máy có GPU (so ảnh với #10) | FR-017 |
