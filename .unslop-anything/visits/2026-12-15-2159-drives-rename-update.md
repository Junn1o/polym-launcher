```text
Dr. Unslopovich's diagnosis
Verdict: Mọi hộp thoại xác nhận để bàn phím chạy ra sau lưng nó, và thẻ ổ lỗi đưa ra hai bộ nút làm cùng một việc.
Stack: Tauri 2 + Svelte 5, Windows desktop, 960×640
Reviewed: Ổ mạng (kết nối, lỗi ký tự ổ, đang kết nối), Đổi tên (backend thật), Duyệt TK (từ menu), hộp Có bản mới, ConfirmDialog. Màn Cập nhật bắt buộc chỉ đọc mã.
Score: 14/24 Admitted  Task path 3 · Truth 3 · Native fit 2 · States 2 · Access 2 · Specificity 2
Performance: Not profiled.

Critical
- launcher/src/components/ConfirmDialog.svelte:23, UpdateDialog.svelte:14 `div role="dialog"`: focus không vào hộp, Tab ra trang sau, Esc không đóng -> `<dialog>` `showModal()`; Esc = nút huỷ/"Để sau" (không khi đang cài).

Noticeable
- launcher/src/components/DriveCard.svelte:57 Ổ lỗi hiện "Thử lại" + "Đổi ký tự ổ" trong ErrorPanel và lại "Kết nối lại" + "Đổi ký tự ổ" bên dưới -> ẩn hai nút trùng khi ErrorPanel đã có.
- launcher/src/components/DriveCard.svelte:81 Lỗi đổi ký tự ổ là dòng chữ đỏ, không "Thử lại"/"Copy thông tin gửi admin" -> ErrorPanel.
- launcher/src/components/DriveCard.svelte:91 Vạch màu 6 px mép trái theo trạng thái (`edge-stripe`); trạng thái đã có chữ -> bỏ vạch.
- launcher/src/screens/Rename.svelte:270 Thẻ bị chặn mờ `opacity: 0.6`, chữ phụ tụt dưới 4.5:1 -> bỏ mờ, câu giải thích đã có.
- launcher/src/app.css:9 `--ok` sáng #1f8a4c trên trắng 4.39:1 (RuleList, PolicyList, "Đã đổi tên") -> #1a7a43.

Worth keeping
- RuleList ✓/○ có chữ ẩn và `aria-live`; gợi ý tên bỏ dấu; câu "Hãy bấm Có trên hộp thoại của Windows" lúc chờ UAC.

Not checked
- Màn Cập nhật bắt buộc trên bản chạy; đổi ký tự ổ thật; UAC thật; Narrator; Fedora; hiệu năng.
```
