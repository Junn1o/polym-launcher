# Quickstart: kiểm 011-liquid-glass-ui

Chi tiết lớp và lệnh: `contracts/glass-layers.md`, `contracts/appearance-ipc.md`. Mô hình dữ liệu: `data-model.md`.

## Chuẩn bị

- Máy dev Windows 11 có card đồ họa. `TMP`/`TEMP` = `G:/DATA/Project/ProjectCache/polym-launcher/tmp`.
- Test tự động: `npm --prefix launcher test` (vitest: `decideMode`, độ đặc tối thiểu nền Trong suốt, tương phản cảnh),
  `cargo test -p polym-launcher settings` (mặc định và làm sạch `appearance`).
- Chạy app: `npm --prefix launcher run tauri dev`.

## Kịch bản

| # | Làm | Mong đợi |
|---|---|---|
| 1 | Mở app lần đầu (xoá `appearance` khỏi `settings.json`) | Kính bật, cảnh mặc định; rail 64 px, bar trên cùng, Trang chủ lưới ô A1 như `mockup-home.html` |
| 2 | Đổi Windows sáng ↔ tối lúc app mở | Nền ngày ↔ đêm, chữ và kính đổi theo |
| 3 | Cuộn Công cụ (21 tool) lên xuống, cuộn 300 px | Mép kính đi cùng ô, không rung (người dùng xác nhận bằng mắt, SC-006) |
| 4 | Rê chuột / Tab vào rail | Mở 108 px, icon trên chữ dưới; rời thì thu; mục đang mở và chấm báo thấy được khi thu |
| 5 | Mở ConfirmDialog, OfferDialog, UpdateDialog, danh sách máy online | Kính nổi, giữ focus, Esc đóng như trước |
| 6 | Đứng yên 10 s, xem DevTools Performance / Task Manager | Không vẽ khung nào, CPU ~0 (SC-005) |
| 7 | Tài khoản → Giao diện: Phẳng ↔ Kính, kéo độ mờ, đổi từng nền, Về mặc định | Áp dụng < 1 s (SC-008) |
| 8 | Thoát hẳn (khay → Thoát), mở lại | Lựa chọn còn nguyên |
| 9 | Nền "Trong suốt", đặt cửa sổ trước desktop trắng rồi đen; bấm ra ngoài cho mất focus | Thấy desktop mờ phía sau, kính không bẻ cong, chữ đọc rõ |
| 10 | Nền "Không ảnh" | Dải chuyển màu, mép kính vẫn bẻ cong dải màu |
| 11 | Chạy với `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-gpu` | Phẳng ngay từ khung đầu, không nháy kính; mục Kính bị tắt kèm câu giải thích (SC-007) |
| 12 | Tắt Settings → Personalization → Colors → Transparency effects, mở lại | Phẳng; mục Trong suốt bị tắt |
| 13 | Bật High Contrast | Màu hệ thống, không kính, không hình nền |
| 14 | Bật "Show animations" = tắt | Rail thu/mở không chuyển động |
| 15 | Ctrl + đến 200%, đổi cỡ cửa sổ, kéo sang màn DPI khác | Không vỡ bố cục, mép kính khớp khối |
| 16 | Chạy nền: đóng cửa sổ, mở lại từ khay | Kính (và Mica nếu chọn Trong suốt) đúng ngay khung đầu |
| 17 | `launcher.toml` có `accent` riêng | Nút chính và mục đang chọn dùng màu đó, chữ trên nút đạt tương phản |
| 18 | Đi lại các E2E 002–009 trên máy dev | Vẫn đạt (SC-002) |

## Đo (hiến chương I)

- Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`; kích thước ≤ 15 MB và
  tăng ≤ 1 MB so với `Polym_0.2.4_x64-setup.exe` (SC-003).
- RAM private working set của `polym-launcher.exe` idle ≤ 80 MB; ghi RAM `msedgewebview2.exe` ở kính và phẳng (SC-004).
- Ghi số đo vào `docs/spikes.md` mục 011 và mô tả PR.

## Tương phản (SC-001)

Chụp mỗi màn ở kính/phẳng × sáng/tối × (cảnh rối nhất, 1 cảnh khác, Không ảnh, Trong suốt trên desktop sáng và tối);
đo chữ nhỏ nhất và chữ phụ bằng công cụ đo màu, mọi chỗ ≥ 4,5:1.
