# Contract: giao diện cập nhật

## Hộp thoại "Có bản mới" (bản tuỳ chọn)

Hiện khi lần kiểm lúc mở launcher hoặc nút "Kiểm tra cập nhật" thấy `available.required = false`. Không hiện ở lần
kiểm định kỳ (thay bằng toast "Có bản mới <x>" một lần cho mỗi phiên bản + dấu trên StatusBar).

- Tiêu đề "Có bản mới <x>"; ghi chú cuộn được (rỗng → "Không có ghi chú").
- Nút chính "Cập nhật ngay" (Fedora: "Tải bản mới"), nút phụ "Để sau".
- Đang tải: thanh tiến trình "Đang tải… <n> MB / <m> MB"; xong và đã kiểm chữ ký thì chuyển sang cài.

## Màn "Cần cập nhật" (bắt buộc)

Thay toàn bộ nội dung cửa sổ, kể cả thanh điều hướng. StatusBar vàng "Cần cập nhật".

- "Cần cập nhật để tiếp tục sử dụng", phiên bản hiện tại → phiên bản mới, ghi chú.
- Một nút "Cập nhật" (Fedora: "Tải bản mới" + câu "Cài xong hãy mở lại Polym").
- Lỗi: `ErrorPanel` với "Thử lại" và "Copy thông tin gửi admin"; màn vẫn khoá.

## Xác nhận gián đoạn

`ConfirmDialog` có sẵn: "Cập nhật sẽ đóng Polym. Những việc này sẽ bị gián đoạn:" + danh sách; "Vẫn cập nhật" /
"Huỷ". Chỉ hiện khi `update_blockers` không rỗng.

## Màn Tài khoản

Thêm khối cuối: "Phiên bản <x>" và nút phụ "Kiểm tra cập nhật".
- Đang kiểm: nút tắt, chữ "Đang kiểm tra…".
- Đã mới nhất: "Bạn đang dùng bản mới nhất (<x>)".
- Có bản mới: mở hộp thoại ở trên (hoặc màn khoá nếu bắt buộc).
- Lỗi: một dòng "Không kiểm tra được bản mới. Thử lại sau." (không phải lỗi chặn).

## StatusBar

- Luôn có số phiên bản nhỏ ở cuối thanh ("v0.3.0").
- Có bản tuỳ chọn chưa cài: thêm nút nhỏ "Có bản mới" mở hộp thoại.

## Sau khi cập nhật

Toast trong app (không phải toast hệ thống) "Đã cập nhật lên <x>" một lần, rồi `update_seen`.

## Câu chữ (`lib/messages.ts`)

5 câu lỗi ở data-model; "Có bản mới <x>", "Cần cập nhật để tiếp tục sử dụng", "Đã cập nhật lên <x>",
"Bạn đang dùng bản mới nhất (<x>)", "Không có ghi chú", "Cài xong hãy mở lại Polym". Test `vitest` cho các câu có
tham số.
