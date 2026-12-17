# Contract: Màn hình và câu chữ

Câu chữ ở đây là chuẩn cho test (SC-004). Đổi câu MUST sửa file này và test cùng lúc. Nguyên tắc giao diện
theo `docs/design.md` 5.1: mỗi màn một hành động chính, nút cao ≥ 40 px, chữ ≥ 14 px, cửa sổ 960×640, tối
thiểu 800×560, theme theo hệ thống.

## Thanh trạng thái (luôn ở trên cùng)

| Tone | Ví dụ |
|---|---|
| `ok` (xanh) | "Đã kết nối · may-cua-an · 12 máy online" |
| `warning` (vàng) | "Chờ duyệt", "Đang kết nối…", "Đang chờ đăng nhập…" |
| `error` (đỏ) | "Có lỗi", kèm nút "Sửa giúp tôi" (= lệnh `retry`) |
| `neutral` (xám) | "Chưa đăng nhập" |

## Màn

| Màn | Hành động chính | Nội dung |
|---|---|---|
| Đang kiểm tra | — | "Đang kiểm tra…" |
| Chưa cài NetBird | "Thử lại" | "Máy chưa cài NetBird. Hãy tải và cài NetBird rồi bấm Thử lại"; nút "Tải NetBird" mở `https://<domain>/polym/download/` |
| Chào | "Đăng nhập" | Nút phụ "Đăng ký bằng link mời". `notice`: "Phiên đăng nhập đã hết. Hãy đăng nhập lại" / "Đăng nhập chưa xong. Hãy thử lại" |
| Đăng ký – nhập mã | "Tiếp tục" | Ô "Dán link mời hoặc mã mời"; nút phụ "Quay lại" |
| Đăng ký – đặt mật khẩu | "Tạo tài khoản" | Email, tên, "Người mời: …", "Hạn dùng: dd/MM/yyyy HH:mm"; hai ô "Mật khẩu", "Nhập lại mật khẩu"; danh sách điều kiện |
| Đăng ký – xong | — | "Đã tạo tài khoản", rồi tự chuyển |
| Chờ đăng nhập | "Mở lại trình duyệt" | "Hãy đăng nhập trong cửa sổ trình duyệt bằng email <email> và mật khẩu bạn vừa đặt" (sau đăng ký) hoặc "Hãy đăng nhập trong cửa sổ trình duyệt vừa mở" |
| Đang kết nối | — | "Đang kết nối…" |
| Duyệt tài khoản | "Đây là tôi" trên từng thẻ | Nút "Làm mới"; thẻ: tên, email, nhãn nguồn, "tạo X phút trước" |
| Duyệt – trống | "Đăng nhập lại" | "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước"; nút phụ "Làm mới" |
| Hộp xác nhận duyệt | "Duyệt" | "Duyệt tài khoản <email>? Chỉ bấm nếu đây đúng là bạn."; nút "Huỷ" |
| Bị khoá | "Copy thông tin gửi admin" | "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin"; nút phụ "Thử lại" |
| Panel chính tối thiểu | — | Thanh trạng thái; menu trái có "Trang chủ" và "Duyệt TK" (khi `approve_menu`); Trang chủ có thẻ "Đã kết nối mạng công ty" với "Tên máy: <name>" và "Địa chỉ trong mạng: <ip>" (FR-033) |
| Trang chủ – công tắc | — | Ô chọn "Chạy nền khi đóng cửa sổ" (mặc định bật), dòng phụ "Tắt thì đóng cửa sổ là thoát hẳn Polym" (FR-036) |
| Menu khay hệ thống | — | "Mở Polym", "Thoát"; bấm trái icon = "Mở Polym"; tooltip "Polym" |
| Lỗi | theo cột "Nút chính" bảng dưới | Câu theo bảng dưới; luôn có "Thử lại" và "Copy thông tin gửi admin" |

## Điều kiện mật khẩu

| Khoá | Câu | Hiện khi |
|---|---|---|
| `min_len` | "Ít nhất 8 ký tự" | luôn |
| `upper` | "Có chữ hoa" | luôn |
| `digit` | "Có chữ số" | luôn |
| `special` | "Có ký tự đặc biệt (ví dụ ! @ # hoặc dấu cách)" | luôn |
| `matches` | "Hai ô mật khẩu khớp nhau" | luôn |
| `max_len` | "Tối đa 128 ký tự" | khi sai |
| `no_control` | "Không chứa ký tự xuống dòng" | khi sai |

Đạt: dấu ✓ màu xanh; chưa đạt: dấu ○ màu xám (không dùng màu đỏ khi người dùng chưa gõ gì).

## Câu lỗi theo mã

Theo constitution VIII và FR-040, mọi lỗi hiện cho người dùng đều có câu giải thích, nút "Thử lại" và
liên kết "Copy thông tin gửi admin". Cột "Nút chính" cho biết nút nào to nhất trên màn (mỗi màn một hành
động chính); nút còn lại vẫn hiện dạng nút phụ. Cột "Thử lại làm gì" là hành động của nút "Thử lại".

| Mã | Câu | Nút chính | Thử lại làm gì |
|---|---|---|---|
| `NOT_INVITE` | "Đây không phải link mời" | "Thử lại" | Xoá ô nhập, đặt con trỏ vào ô |
| `INVITE_EXPIRED` | "Link mời đã hết hạn. Hãy xin admin gửi link mới" | "Copy thông tin gửi admin" | Tra lại mã (admin có thể đã gia hạn) |
| `INVITE_INVALID` | "Link mời không hợp lệ hoặc đã được dùng. Hãy kiểm tra lại hoặc xin admin link mới" | "Thử lại" | Xoá ô nhập để dán lại |
| `EMAIL_TAKEN` | "Email này đã có tài khoản. Hãy dùng Đăng nhập" | "Đăng nhập" | Gửi lại yêu cầu tạo tài khoản |
| `WEAK_PASSWORD` | "Mật khẩu chưa đạt yêu cầu của máy chủ. Hãy đổi mật khẩu khác" | "Thử lại" | Đưa con trỏ về ô mật khẩu, giữ nguyên nội dung |
| `NO_NETWORK` | "Không kết nối được tới máy chủ. Hãy kiểm tra mạng Internet" | "Thử lại" | Lặp lại thao tác lỗi |
| `SERVER_ERROR` | "Máy chủ đang gặp lỗi. Hãy thử lại sau ít phút" | "Thử lại" | Lặp lại thao tác lỗi |
| `UPSTREAM_UNAVAILABLE` | "Máy chủ đang bận. Hãy thử lại sau ít phút" | "Thử lại" | Lặp lại thao tác lỗi |
| `NETBIRD_NOT_INSTALLED` | "Máy chưa cài NetBird. Hãy tải và cài NetBird rồi bấm Thử lại" | "Thử lại" | Kiểm tra lại từ đầu (`Starting`) |
| `NETBIRD_CLI_FAILED` | "Không chạy được NetBird trên máy này" | "Thử lại" | Kiểm tra lại từ đầu |
| `LOGIN_TIMEOUT` | "Quá 5 phút mà chưa đăng nhập xong" | "Thử lại" | Chạy lại đăng nhập |
| `LOGIN_FAILED` | "Đăng nhập không thành công. Hãy kiểm tra email và mật khẩu" | "Thử lại" | Chạy lại đăng nhập |
| `ACCOUNT_BLOCKED` | "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin" | "Copy thông tin gửi admin" | Kiểm tra lại từ đầu (admin có thể đã mở khoá) |
| `ONBOARD_UNREACHABLE` | "Không kiểm tra được trạng thái tài khoản" | "Thử lại" | Hỏi lại danh sách chờ duyệt |
| `APPROVE_NOT_FOUND` | "Không tìm thấy tài khoản này. Có thể tài khoản đã bị xoá" | "Thử lại" | Làm mới danh sách (danh sách cũng tự làm mới ngay) |
| `APPROVED_STILL_PENDING` | "Đã duyệt nhưng chưa vào được mạng" | "Thử lại" | Chạy lại đăng nhập |

Hai mã không phải lỗi hiện cho người dùng:

| Mã | Cách hiện |
|---|---|
| `APPROVE_NOT_PENDING` | Thông báo "Tài khoản này đã được duyệt", rồi xử lý như duyệt thành công |
| `BUSY` | Không hiện (nút đã khoá) |

Dữ liệu đã nhập (mật khẩu) giữ nguyên khi bấm "Thử lại" trên màn đăng ký.
