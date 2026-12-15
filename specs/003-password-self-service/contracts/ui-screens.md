# Contract: Màn hình và câu chữ cho 003

Bổ sung `specs/002-register-and-approve/contracts/ui-screens.md`. Câu chữ ở đây là chuẩn cho test.

## Lối vào

| Màn (002) | Thêm |
|---|---|
| Chào | Liên kết "Quên mật khẩu?" dưới nút "Đăng nhập" |
| Chờ đăng nhập | Liên kết "Quên mật khẩu?" dưới "Mở lại trình duyệt" |
| Lỗi `LOGIN_FAILED`, `LOGIN_TIMEOUT` | Liên kết "Quên mật khẩu?" |

Mọi liên kết gọi `reset_open`.

## Màn "Đặt lại mật khẩu" (`state == "Reset"`)

Gọi `reset_options` khi mở.

| `mode` | Nội dung | Hành động chính |
|---|---|---|
| `key`, 1 tài khoản | "Email: <email>" (không sửa được); ô "Mật khẩu mới", "Nhập lại mật khẩu mới"; `PolicyList` | "Đặt lại" |
| `key`, > 1 tài khoản | Bước 1: "Chọn tài khoản của bạn" (danh sách email, chọn một); bước 2 như trên | "Tiếp tục", rồi "Đặt lại" |
| `none`, `blocked_reason == "google"` | "Mật khẩu do Google quản lý. Hãy đổi mật khẩu trong tài khoản Google của bạn" | "Quay lại" |
| `none`, `blocked_reason == "admin"` | câu quản trị (dưới) | "Quay lại" |
| `none`, khác | "Không thể tự đặt lại trên máy này. Hãy liên hệ admin" | "Copy thông tin gửi admin" |

Luôn có nút phụ "Quay lại" (`reset_cancel`). Nút "Đặt lại" khoá khi policy chưa đạt và trong lúc chờ.

## Mục "Tài khoản" trên panel chính (Connected)

Menu trái thêm "Tài khoản". Nội dung:

- "Email: <email>", "Loại tài khoản: Email và mật khẩu" (`local`) / "Google" (`google`).
- `can_reset`: nút "Đổi/Đặt lại mật khẩu" mở form tại chỗ: hai ô mật khẩu mới, `PolicyList`, nút chính "Đổi",
  nút phụ "Huỷ". Không có ô mật khẩu cũ.
- `idp == google`: "Mật khẩu do Google quản lý", không có nút.
- role owner/admin: câu quản trị, không có nút.
- `account == null` (chưa đọc được `/me`): "Chưa đọc được thông tin tài khoản. Launcher sẽ thử lại ở lần kết nối sau." (lỗi `/me` chỉ ghi log, thử lại ở lần kết nối sau); không có nút.

Câu quản trị: "Tài khoản quản trị không tự đặt lại qua launcher. Hãy đổi mật khẩu trên trang quản trị NetBird
(mục Change Password), hoặc nhờ người quản trị server."

## Sau khi đổi thành công

- Thông báo "Đã đổi mật khẩu" (2 s), rồi core chuyển màn.
- Màn Chờ đăng nhập với `notice == "password_changed"`:
  - có `login_url`: "Đã đổi mật khẩu. Bạn cần đăng nhập lại bằng mật khẩu mới trong cửa sổ trình duyệt";
  - chưa có `login_url`: "Đã đổi mật khẩu. Đang kết nối lại…". NetBird tự kết nối được (S4 chưa xác minh) thì
    core chuyển thẳng sang `Connected`, không nhắc đăng nhập.
- Lỗi `WEAK_PASSWORD` sau khi gửi: "Mật khẩu chưa đủ mạnh theo máy chủ" kèm `PolicyList`.

## Câu lỗi theo mã (thêm)

| Mã | Câu | Nút chính | Thử lại làm gì |
|---|---|---|---|
| `INVALID_KEY` | "Máy này không còn quyền tự đặt lại mật khẩu. Hãy liên hệ admin" | "Copy thông tin gửi admin" | `reset_options` lại (khoá đã bị xoá → thường ra `none`) |
| `ADMIN_RESET_FORBIDDEN` | câu quản trị | "Thử lại" | Gửi lại |
| `NOT_LOCAL_USER` | "Tài khoản này không đăng nhập bằng email và mật khẩu, nên không đặt lại được ở đây" | "Copy thông tin gửi admin" | Gửi lại |
| `NO_RECOVERY_KEY` | "Không thể tự đặt lại trên máy này. Hãy liên hệ admin" | "Copy thông tin gửi admin" | `reset_options` lại |

Dùng lại của 002: `WEAK_PASSWORD` (hiện danh sách điều kiện), `NO_NETWORK` ("Không có kết nối Internet"),
`UPSTREAM_UNAVAILABLE` ("Máy chủ đang bận, hãy thử lại sau ít phút"), `SERVER_ERROR`, `BUSY`. Mọi lỗi giữ nguyên
mật khẩu đã nhập (FR-030).

`DiagnosticBundle` không chứa khoá hay mật khẩu (test quét như `redaction.rs`).
