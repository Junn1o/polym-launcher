# Contract: giao diện gửi file

Mọi chữ tiếng Việt đời thường (hiến chương VIII). Mục ẩn khi `TransfersView.supported = false` (Fedora) hoặc cờ
`send_file` tắt.

## Thanh điều hướng

Mục "Gửi file" (icon `send`) giữa "Đang chạy" và "Duyệt TK". Có chấm đỏ khi hộp thư có file hoặc có lần truyền
lỗi chưa xem.

## Màn "Gửi file"

Từ trên xuống:

1. **Thẻ mời** (FR-012a), khi `receive_files = false` và chưa đóng: "Bật nhận file để đồng nghiệp gửi trực tiếp cho
   bạn" — nút "Bật", nút đóng.
2. **Dòng cài đặt**: công tắc "Nhận file"; "Lưu vào: Downloads\Polym" + nút "Đổi…".
3. **Danh bạ**: ô tìm (bỏ dấu, dùng `lib/search.ts`), danh sách máy online (chữ cái đầu, tên máy, tên người, chấm
   xanh khi đang nhận), sau đó nhóm "Người dùng khác" (chỉ gửi vào hộp thư). Nút "Làm mới".
4. **Vùng gửi** (khi đã chọn người): kéo-thả hoặc "Chọn file", danh sách file (tên, dung lượng, nút bỏ), tổng.
   Hành động chính:
   - Người nhận đang nhận: "Gửi".
   - Không thì: "Gửi vào hộp thư" + lời nhắc "Bình sẽ nhận khi mở launcher. File trong hộp thư nằm trên ổ chung và tự
     xoá sau 30 ngày". Ổ share chưa sẵn sàng thì nút mờ kèm "Ổ chung chưa sẵn sàng".
5. **Tab "Đang gửi/nhận" | "Lịch sử"**: thẻ mỗi lần truyền: người kia, chiều, thanh tổng + từng file, tốc độ, còn
   lại; nút "Huỷ" (bên gửi), "Gửi tiếp", "Gửi lại file này", "Mở thư mục", "Đóng".

## Hộp thoại offer (bên nhận)

"An (MAY-AN) muốn gửi bạn 3 file (120 MB)", danh sách tên file (cuộn nếu > 5), "Chấp nhận" (chính), "Từ chối",
đếm ngược "Tự từ chối sau 42 giây". Gửi tiếp: "An muốn gửi tiếp 3 file (còn 60 MB)". Nhiều offer: xếp chồng, mỗi
offer một thẻ.

## Trang chủ

- Thẻ hộp thư: "Bạn có 3 file từ An" (mỗi người gửi một dòng) — "Lưu về máy", "Bỏ qua".
- Công tắc "Nhận file" dưới "Chạy nền khi đóng cửa sổ".

## Câu thông báo

| Mã / trạng thái | Câu | "Thử lại" |
|---|---|---|
| chờ | "Đang chờ Bình chấp nhận…" | không |
| chuẩn bị | "Đang chuẩn bị file…" | không |
| xong (gửi) | "Đã gửi xong" | không |
| xong (nhận) | toast "Đã nhận 3 file từ An" (không có nút); thẻ lần nhận có "Mở thư mục" | không |
| hộp thư xong | "Đã gửi vào hộp thư của Bình" | không |
| `P2P_DECLINED` | "Bình đã từ chối" | không |
| `P2P_TIMEOUT` | "Bình không phản hồi" | có (gửi lại offer) |
| `P2P_UNREACHABLE` / `P2P_NOT_RECEIVING` | "Không gửi trực tiếp được cho Bình. Bạn có thể gửi vào hộp thư." + "Gửi vào hộp thư" | có |
| `P2P_NO_SPACE` | "Máy của Bình không đủ chỗ trống" | có |
| `P2P_HASH_MISMATCH` | "File <tên> bị lỗi khi truyền" + "Gửi lại file này" | "Gửi lại file này" |
| `P2P_INTERRUPTED` | "Gửi bị gián đoạn" + "Gửi tiếp" | "Gửi tiếp" |
| huỷ | bên nhận "An đã huỷ"; bên gửi "Đã huỷ" | không |
| `P2P_FILE_CHANGED` | "File <tên> bị thay đổi trong lúc gửi" | có (băm lại, gửi lại file đó) |
| `P2P_FILE_READ` | "Không đọc được file <tên>. File có thể đang mở trong chương trình khác." | có (gửi lại file đó) |
| `P2P_PORT_BUSY` | "Không bật được Nhận file vì một chương trình khác đang dùng cổng nhận." | có |
| `P2P_OLD_VERSION` | "Máy của Bình cần cập nhật Polym" | không |
| `P2P_BUSY` | "Máy của Bình đang có nhiều lời mời gửi. Thử lại sau ít phút." | có |
| `INBOX_NOT_READY` | "Ổ chung chưa sẵn sàng" | có |
| `INBOX_WRITE` | "Không chép được vào hộp thư. Ổ chung có thể đã đầy." | có |
| `INBOX_HASH_MISMATCH` | "File <tên> trong hộp thư bị lỗi; file vẫn được giữ lại" | có (lưu lại batch) |
| thư mục | "Hãy nén thư mục thành file .zip rồi gửi" | không |
| `FILE_GONE` | "File không còn ở vị trí cũ" | không |

Mọi lỗi có "Thử lại" theo cột trên và "Copy thông tin gửi admin" (`ErrorPanel` có sẵn).
