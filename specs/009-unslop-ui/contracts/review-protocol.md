# Contract: quy trình review và sửa

## Thứ tự

1. `chart` → `.unslop-anything/chart.md`. Hỏi chủ dự án tối đa 4 câu mã không trả lời được.
2. `review <phạm vi>` → visit. Không sửa file nào.
3. Chủ dự án trả lời các mục Ask first và duyệt hướng sửa (ca nặng).
4. `record.js <file trong phạm vi>` trước lượt sửa đầu.
5. Sửa theo lượt: `app.css` → component dùng chung → từng màn. Sau mỗi lượt chạy bộ kiểm R7 và commit.
6. Verify qua CDP: sáng, tối, zoom 200%, Tab/Enter/Space/Esc, ở 960 và 800 px.
7. `follow-up <phạm vi>` → visit mới với điểm trước → sau và Rewritten.

## Cổng duyệt (phải hỏi chủ dự án)

- Đổi `--accent`, font, logo, tên app.
- Đổi điều hướng: thứ tự, tên, vị trí mục trong thanh điều hướng của Home; thêm hoặc bỏ màn.
- Di chuyển, bỏ, đổi nghĩa nút hay dùng: "Đăng nhập", "Thử lại", "Copy thông tin gửi admin", công tắc ở Home.
- Đổi chữ lệch với contract `ui-screens.md` của feature trước.
- Thêm dependency.
- Mục `record.js --check` báo thiếu mà không khôi phục.

## Không được đổi

- `launcher/src-tauri/**`, `launcher/src/lib/ipc.ts`, logic chọn màn trong `App.svelte`.
- Tên lệnh `ipc.*`, payload, thứ tự gọi.
- Ba thành phần của lỗi: câu giải thích, "Thử lại", "Copy thông tin gửi admin".

## Kết quả mỗi lượt sửa

| Kiểm | Đạt khi |
|---|---|
| `npm --prefix launcher test` | Cùng số test đạt như trước |
| `npm --prefix launcher run check` | 0 lỗi |
| `detect.js launcher/src --json` | Không có phát hiện mới trong file đã sửa, trừ mục Accepted |
| `record.js --check` | `exit 0`, hoặc mục thiếu đã vào Ask first |
