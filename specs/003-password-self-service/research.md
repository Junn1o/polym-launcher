# Research: Tự đổi và đặt lại mật khẩu

Nguồn: `docs/design.md` 3.6, 4.1, 4.2; `specs/001-polym-gateway-server/contracts/{private-api,onboard-api}.md`;
code gateway (`gateway/src/recovery.rs`, `gateway/migrations/0001_init.sql`); `docs/spikes.md` S4.

## R1. Launcher tìm gateway private ở đâu

- **Decision**: hằng số lúc build `POLYM_PRIVATE_BASE`, mặc định `http://100.89.253.110:7000`, đặt trong
  `Site` cạnh `POLYM_DOMAIN`.
- **Rationale**: `/polym/onboard/health` chỉ trả `vpn_ip: "ok" | "mismatch"`, không trả IP. DNS NetBird có thể
  tắt trên client (private-api.md, kiểm 2026-12-06). IP NetBird của peer server ổn định chừng nào peer
  không đăng ký lại. Cách này giống cách 002 cố định domain.
- **Alternatives**: tìm peer server trong `netbird status --json` (phải mở rộng parser và quy ước tên peer;
  để dành khi IP server đổi); thêm trường IP vào `/health` (phải sửa gateway và cài lại server, ngoài phạm vi);
  dùng tên DNS (hỏng khi DNS tắt).
- Ghi chú code: `shortcut: IP private cố định lúc build, đổi IP server thì phải build lại; chuyển sang đọc peer
  trong status --json khi điều đó xảy ra`.

## R2. Thư viện kho bí mật

- **Decision**: `keyring` 4.2 với feature mặc định `v1`, cộng `keyring-core` 1 để đặt target.
- **Rationale**: một API cho Credential Manager và Secret Service. Store Windows gọi Win32 Credential API (không
  tiến trình phụ). zbus thuần Rust, nên CI Fedora không cần `dbus-devel`.
- **Đã thử (T001, 2026-12-07)**: feature `v1` đã gắn store theo target (`windows-native-keyring-store` chỉ trên
  Windows, `zbus-secret-service-keyring-store` chỉ trên Unix không phải Apple). `keyring::Entry::store_status()`
  khởi tạo store mặc định một lần; sau đó `keyring_core::Entry::new_with_modifiers(.., {"target": "Polym/recovery"})`
  đặt đúng target trên Windows (mặc định sẽ là `user.service`). Trên Unix dùng `Entry::new("Polym/recovery",
  "Polym")`. Ghi/đọc/ghi đè/xoá chạy được trên Windows 11 (`cargo test -p polym-launcher keystore -- --ignored`).
  Fedora: máy dev không có container; CI job `fedora` chạy cùng test dưới `dbus-run-session` + `gnome-keyring-daemon`.
- **Ảnh hưởng kích thước**: T003 (2026-12-07) bộ cài NSIS 4 171 991 byte (3,98 MiB), bằng 002; lúc đó code
  kho khoá chưa được gọi nên LTO có thể đã bỏ, phải đo lại ở T031. Ngưỡng CI 15 MB giữ nguyên.
- **Alternatives**: gọi `CredWriteW`/`CredReadW` trực tiếp và `secret-tool` trên Fedora (hai đường code,
  `secret-tool` không có sẵn); lưu file mã hoá DPAPI (không có tương đương trên Fedora, design chỉ định
  Credential Manager).

## R3. Hình dạng dữ liệu trong kho bí mật

- **Decision**: một mục, target `Polym/recovery` (đúng design 3.6), giá trị JSON
  `{"v":1,"accounts":[{"email":"…","key":"…"}]}`, tối đa 10 tài khoản (bỏ tài khoản cũ nhất khi thêm mới).
- **Rationale**: gateway khoá theo `(user_id, device_id)`, nên một máy giữ được khoá của nhiều người (US1 kịch
  bản 3). Một mục duy nhất thì đọc danh sách không cần liệt kê kho (keyring không có API liệt kê). Windows giới
  hạn blob 2560 byte; 10 × (email ≤ 100 + khoá 43 + JSON) < 2000 byte.
- **Alternatives**: một mục mỗi email (`Polym/recovery/<email>`) cộng chỉ mục email trong `settings.json` (hai
  nơi phải đồng bộ).

## R4. Mã máy (`device_id`)

- **Decision**: UUID v4 dạng có gạch (36 ký tự, đúng `parse_device_id` của gateway), sinh lần đầu cần dùng, lưu
  trong `%LOCALAPPDATA%\Polym\settings.json` (Fedora `~/.local/share/polym/settings.json`), cùng file với công
  tắc chạy nền của 002.
- **Rationale**: không phải secret. Thư mục `Polym` khác thư mục dữ liệu Tauri (`online.junnio.polym`), nên tuỳ
  chọn "xoá dữ liệu ứng dụng" của bộ gỡ NSIS không đụng tới; cài lại vẫn giữ mã (FR-001). File hỏng thì sinh
  mã mới: khoá cũ trên server thành rác vô hại, lần kết nối sau đăng ký lại.
- **Alternatives**: `MachineGuid` của Windows (dùng chung giữa các người dùng hệ điều hành, trái FR-001);
  lưu trong kho bí mật (mất khi người dùng dọn Credential Manager, kéo theo phải đăng ký lại mọi tài khoản).

## R5. Khi nào đăng ký khoá

- **Decision**: mỗi lần supervisor chuyển sang `Connected`, chạy một task nền: `GET /me` → lưu `last_account`
  → nếu `idp == "local"`, `role == "user"` và kho chưa có email này thì `POST /recovery/enroll` → lưu khoá.
  Chạy tối đa một task cùng lúc. Lỗi ghi log (`warn`), không đổi `AppState`.
- **Rationale**: đúng US2 và FR-005 (tự thử lại ở lần kết nối sau). Kiểm idp/role phía launcher tránh gọi
  enroll vô ích; gateway vẫn từ chối nếu launcher sai (403 `ADMIN_RESET_FORBIDDEN`/`NOT_LOCAL_USER`, chỉ log).
- **Tiền điều kiện**: kho bí mật dùng được. Đọc kho lỗi (Fedora không có Secret Service) thì bỏ qua enroll.

## R6. Chọn đường đặt lại

| Trạng thái lúc gửi | Đường | Lỗi chuyển hướng |
|---|---|---|
| `Connected` | private `POST /password/reset {new_password}` | `UNKNOWN_PEER` hoặc `NO_NETWORK` → nếu kho có khoá của `last_account.email` thì thử đường khoá; không có thì `NO_RECOVERY_KEY` |
| khác | onboard `POST /polym/onboard/password/reset {email, device_id, recovery_key, new_password}` | `INVALID_KEY` → xoá khoá của email đó khỏi kho (FR-006) |

- Đường khoá lấy email từ kho (người dùng chọn khi có nhiều tài khoản), không cho gõ email (FR-013).
- Timeout HTTP 20 s cho hai lệnh reset (gateway có thể chờ 10 s để kiểm khoá rồi mới trả 503).
- Khoá lệnh như `invite_accept` của 002: lệnh thứ hai khi lệnh đầu chưa xong trả `BUSY`.

## R7. Sau khi đổi mật khẩu

- **Decision**: `Handle` gửi `Command::PasswordChanged { email }`. Supervisor: nếu đang `Connected` thì
  `netbird down`; sau đó `start_up(Some(email))` và đặt `notice = password_changed` cho màn chờ đăng nhập.
- **Chưa xác minh (S4)**: admin CLI xoá session local trên Dex, nhưng peer đã đăng nhập có thể `up` lại mà không
  cần trình duyệt (thời hạn đăng nhập của peer do NetBird quản lý). Nếu vậy, `up` trả `Connected` và launcher về
  panel chính như mọi lần; màn chờ chỉ nhắc đăng nhập bằng mật khẩu mới khi `up` đã đưa ra `login_url`; không ép `netbird logout`. E2E ghi lại hành vi thật vào `docs/spikes.md` S4.
- **Alternatives**: `netbird logout` để ép đăng nhập lại (xoá cấu hình peer, rủi ro hơn, không cần cho tính
  năng).

## R8. Giao diện tài khoản bị loại trừ khi mất kết nối

- **Decision**: `settings.json` giữ `last_account {email, idp, role}` từ lần `/me` gần nhất. Màn Đặt lại khi
  không có khoá: `idp == google` → "Mật khẩu do Google quản lý"; role owner/admin → hướng dẫn quản trị; còn lại
  → "Không thể tự đặt lại trên máy này. Hãy liên hệ admin".
- **Rationale**: kho chỉ chứa tài khoản local thường (R5), nên không cần cache vai trò cho từng tài khoản.
  Email là dữ liệu cá nhân nhưng chỉ nằm trên máy người dùng, giống log của 002.

## R9. Lối vào "Quên mật khẩu?" (Clarify Q1)

- **Decision**: `Command::ResetOpen` hợp lệ từ `Welcome`, `LoggingIn`, `Error(LOGIN_FAILED | LOGIN_TIMEOUT)`.
  Từ `LoggingIn` thì `kill_up()` trước. `ResetCancel` về `Welcome`.
- Đang `Connected` thì form nằm trong mục "Tài khoản" của panel, không đổi `AppState`.
