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
| Chưa cài NetBird | "Copy thông tin gửi admin" | "Máy chưa cài NetBird. Hãy liên hệ admin" |
| Chào | "Đăng nhập" | Nút phụ "Đăng ký bằng link mời". `notice`: "Phiên đăng nhập đã hết. Hãy đăng nhập lại" / "Đăng nhập chưa xong. Hãy thử lại" |
| Đăng ký – nhập mã | "Tiếp tục" | Ô "Dán link mời hoặc mã mời"; nút phụ "Quay lại" |
| Đăng ký – đặt mật khẩu | "Tạo tài khoản" | Email, tên, "Người mời: …", "Hạn dùng: dd/MM/yyyy HH:mm"; hai ô "Mật khẩu", "Nhập lại mật khẩu"; danh sách điều kiện |
| Đăng ký – xong | — | "Đã tạo tài khoản", rồi tự chuyển |
| Chờ đăng nhập | "Mở lại trình duyệt" | "Hãy đăng nhập trong cửa sổ trình duyệt bằng email <email> và mật khẩu bạn vừa đặt" (sau đăng ký) hoặc "Hãy đăng nhập trong cửa sổ trình duyệt vừa mở" |
| Đang kết nối | — | "Đang kết nối…" |
| Duyệt tài khoản | "Đây là tôi – Duyệt" trên từng thẻ | Nút "Làm mới"; thẻ: tên, email, nhãn nguồn, "tạo X phút trước" |
| Duyệt – trống | "Đăng nhập lại" | "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước"; nút phụ "Làm mới" |
| Hộp xác nhận duyệt | "Duyệt" | "Duyệt tài khoản <email>? Chỉ bấm nếu đây đúng là bạn."; nút "Huỷ" |
| Bị khoá | "Copy thông tin gửi admin" | "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin" |
| Panel chính tối thiểu | — | Thanh trạng thái; menu trái có "Trang chủ" và "Duyệt TK" (khi `approve_menu`) |
| Lỗi | "Thử lại" | Câu theo bảng dưới; liên kết "Copy thông tin gửi admin" |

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

| Mã | Câu | "Thử lại" |
|---|---|---|
| `NOT_INVITE` | "Đây không phải link mời" | không (sửa ô nhập) |
| `INVITE_EXPIRED` | "Link mời đã hết hạn. Hãy xin admin gửi link mới" | không |
| `INVITE_INVALID` | "Link mời không hợp lệ hoặc đã được dùng. Hãy kiểm tra lại hoặc xin admin link mới" | không |
| `EMAIL_TAKEN` | "Email này đã có tài khoản. Hãy dùng Đăng nhập" (nút "Đăng nhập") | không |
| `WEAK_PASSWORD` | "Mật khẩu chưa đạt yêu cầu của máy chủ. Hãy đổi mật khẩu khác" | không |
| `NO_NETWORK` | "Không kết nối được tới máy chủ. Hãy kiểm tra mạng Internet" | có |
| `SERVER_ERROR` | "Máy chủ đang gặp lỗi. Hãy thử lại sau ít phút" | có |
| `UPSTREAM_UNAVAILABLE` | "Máy chủ đang bận. Hãy thử lại sau ít phút" | có |
| `NETBIRD_NOT_INSTALLED` | "Máy chưa cài NetBird. Hãy liên hệ admin" | có |
| `NETBIRD_CLI_FAILED` | "Không chạy được NetBird trên máy này" | có |
| `LOGIN_TIMEOUT` | "Quá 5 phút mà chưa đăng nhập xong" | có |
| `LOGIN_FAILED` | "Đăng nhập không thành công. Hãy kiểm tra email và mật khẩu" | có |
| `ACCOUNT_BLOCKED` | "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin" | không |
| `ONBOARD_UNREACHABLE` | "Không kiểm tra được trạng thái tài khoản" | có |
| `APPROVE_NOT_FOUND` | "Không tìm thấy tài khoản này. Có thể tài khoản đã bị xoá" | — (tự làm mới) |
| `APPROVE_NOT_PENDING` | "Tài khoản này đã được duyệt" | — (tự làm mới) |
| `APPROVED_STILL_PENDING` | "Đã duyệt nhưng chưa vào được mạng" | có |
| `BUSY` | không hiện (nút đã khoá) | — |

Dữ liệu đã nhập (mật khẩu) giữ nguyên khi bấm "Thử lại" trên màn đăng ký.
