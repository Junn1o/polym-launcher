# Quickstart: kiểm chứng 003

## 1. Kiểm tra tự động (mọi máy dev)

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix launcher run check
npm --prefix launcher test
```

Kỳ vọng: test mới `private_client`, `recovery_store`, `password_flow` và `redaction` mở rộng đều xanh.

## 2. Kho bí mật trên máy thật

Windows:
1. Chạy launcher, kết nối bằng tài khoản local test.
2. `cmdkey /list | Select-String Polym` → có mục chứa `Polym/recovery`.
3. Không thấy khoá trong `%LOCALAPPDATA%\Polym\logs\*.log` và `settings.json` (chỉ có `device_id`, `last_account`).

Cài lại (FR-001, Edge Cases): ghi lại `device_id` trong `settings.json`, gỡ launcher (kể cả tick "xoá dữ liệu
ứng dụng" nếu có), cài lại, mở launcher → `device_id` không đổi, mục `Polym/recovery` vẫn còn, kết nối lại không
đăng ký khoá mới (log không có dòng đăng ký).

Fedora cần một dịch vụ Secret Service (GNOME Keyring hoặc KWallet) chạy trong phiên đăng nhập; gói rpm không kéo theo
nó vì máy desktop đã có sẵn. Thiếu dịch vụ thì chỉ mất tính năng tự đặt lại, launcher vẫn chạy.

Fedora (có GNOME Keyring): `secret-tool search --all service Polym` (hoặc Seahorse) thấy một mục. Tắt dịch vụ
Secret Service → launcher vẫn kết nối được, log có cảnh báo, "Quên mật khẩu?" ra "Không thể tự đặt lại…".

## 3. E2E trên server thật (Clarify Q2; đóng S4)

Chuẩn bị: admin tạo tài khoản local test (không dùng tài khoản nhân viên). Xong E2E, admin xoá hoặc khoá tài
khoản đó. Không sửa gì trên server.

| # | Bước | Kỳ vọng | Ghi lại |
|---|---|---|---|
| 1 | Kết nối lần đầu bằng tài khoản test | Kho có khoá; `polym-admin` không cần thao tác | thời gian tới khi có khoá |
| 2 | Panel → Tài khoản → Đổi/Đặt lại mật khẩu, đặt mật khẩu A | "Đã đổi mật khẩu"; launcher chạy `down` rồi `up` | `up` có mở trình duyệt không (S4) |
| 3 | Ngắt mạng VPN (`netbird down`), Chào → "Quên mật khẩu?" → mật khẩu B | Email điền sẵn; "Đã đổi mật khẩu"; trình duyệt mở, đăng nhập bằng B được, A bị từ chối | SC-001 (< 2 phút) |
| 4 | Admin `polym-admin revoke-recovery <email test>`, lặp bước 3 | `INVALID_KEY` → câu "Máy này không còn quyền…"; lần kết nối sau tự có khoá mới | |
| 5 | Tài khoản Google và tài khoản admin mở mục Tài khoản | Câu đúng theo `contracts/ui-screens.md`, không có nút | |
| 6 | Đang ở màn Chờ đăng nhập, bấm "Quên mật khẩu?" | `up` bị huỷ, mở màn Đặt lại | |

Ghi kết quả vào `docs/spikes.md` (S4: lệnh đổi mật khẩu thật, phiên cũ có bị huỷ không, `up` sau khi đổi có
cần trình duyệt không). Không có số thì ghi "pass, không ghi số"; không bịa số.

## 4. Kích thước và RAM

- Bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`; so với 3,98 MiB
  của 002, ghi chênh lệch do `keyring` + `uuid`.
- RAM: đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4, đo ở màn đã kết nối sau khi mở
  mục Tài khoản. Ghi cả hai số (constitution I): `polym-launcher.exe` (cổng chặn 80 MB) và tổng
  `msedgewebview2.exe` (chỉ ghi lại), vào mô tả PR và `docs/handoff.md`.
