# Contract: Giao diện công cụ

Mọi chữ tiếng Việt, theo `docs/design.md` 5.1. Chỉ Windows; Fedora ẩn hết phần dưới đây và Trang chủ hiện một dòng
"Công cụ chưa hỗ trợ trên Fedora".

## Điều hướng

Thanh trái (`Home.svelte`): thêm "Công cụ" (icon `wrench`) ngay sau "Trang chủ", và "Đang chạy" (icon
`square-terminal`, kèm số lần chạy có log đang mở) chỉ khi có ít nhất một tab log. Mục Duyệt TK vẫn theo
`snapshot.approve_menu`.

## Màn "Công cụ" (`screens/Tools.svelte`)

- Trên cùng: ô "Tìm công cụ…" và nút "Làm mới".
- Dải vàng khi `config_error`: "Cấu hình công cụ có lỗi (dòng 12, 30)"; `unsupported_schema` thì "Cấu hình công cụ
  có lỗi: phiên bản cấu hình không được hỗ trợ". Dải có "Làm mới" và "Copy thông tin gửi admin" (gói chẩn đoán thêm
  dòng `Cấu hình công cụ: lỗi dòng 12, 30`).
- `drive_ready = false`: dòng "Ổ công cụ chưa sẵn sàng", mọi thẻ mờ, bấm không chạy.
- Không có cấu hình: "Chưa có công cụ nào. Hãy báo admin".
- Lưới thẻ theo nhóm (`components/ToolCard.svelte`): icon 40 px, tên một dòng cắt "…", `title` = mô tả đầy đủ (và
  tên đầy đủ). Có lần chạy đang chạy: biểu tượng xoay ở góc thẻ.
- Đang lọc: lưới phẳng các thẻ khớp; không khớp: "Không tìm thấy công cụ nào".

## Bấm thẻ

1. Thẻ đang chạy → `ConfirmDialog`: "Công cụ đang chạy. Chạy thêm một lần nữa?" ("Chạy thêm" / "Thôi").
2. `tool_run`. Lỗi → `ErrorPanel` với câu dưới đây, "Thử lại" và "Copy thông tin gửi admin".
3. `console = true` → chuyển sang màn "Đang chạy", chọn tab mới.

| Mã | Câu |
|---|---|
| `TOOL_DRIVE_NOT_READY` | Ổ công cụ chưa sẵn sàng. Chờ kết nối mạng công ty rồi thử lại. |
| `TOOL_RUNTIME_MISSING` | Thiếu môi trường chạy cho công cụ này. Hãy báo admin. |
| `TOOL_ENTRY_MISSING` | Không tìm thấy file của công cụ. Hãy báo admin. |
| `TOOL_START_FAILED` | Không mở được công cụ. Thử lại, nếu vẫn lỗi hãy báo admin. |
| `TOOL_FAILED` | <tên công cụ> gặp lỗi. |

## Màn "Đang chạy" (`screens/Runs.svelte`)

- Hàng tab: tên công cụ + trạng thái (xoay / ✓ / ✗ / ■).
- Vùng log: font monospace, stderr màu đỏ nhạt, tự cuộn khi đang ở cuối (người dùng cuộn lên thì dừng tự cuộn).
- Đang chạy: nút "Dừng". Kết thúc: dòng "Hoàn tất" / "Kết thúc với lỗi (mã X)" / "Đã dừng"; nút "Copy log" và
  "Đóng" (đóng tab, gọi `run_close`). Kết thúc với lỗi thì thêm "Thử lại" (chạy lại công cụ, tab mới) và "Copy thông tin gửi
  admin" (truyền `tool`).

## Công cụ ẩn bị lỗi

`ErrorPanel` (dạng thông báo nổi trên màn hiện tại): "<tên công cụ> gặp lỗi", nút "Xem chi tiết" (mở 20 dòng
`stderr_tail`), "Thử lại" (gọi `tool_run` lại, rồi `run_seen`), "Copy thông tin gửi admin", "Đóng" (gọi `run_seen`). Mở cửa sổ lại mà còn lỗi chưa xem thì hiện
ngay.

## Trang chủ

- `announcement` khác rỗng: khung thông báo trên cùng.
- Thẻ ghim: hàng `ToolCard` theo `pinned`, hành vi bấm như màn Công cụ.

## Theme

`--accent` = `ui.accent`; tiêu đề thanh trên = `ui.title`.
