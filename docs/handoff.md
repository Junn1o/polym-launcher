# Bàn giao phiên làm việc — 2026-12-08 (003-password-self-service xong, E2E pass)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- Feature 001 (gateway + server) đã merge (PR #1, #2), đã cài lên server thật.
- Feature 002 (`002-register-and-approve`): code xong, đã push, chủ dự án đồng ý mở PR, **chưa merge**.
  Bộ cài NSIS 3,98 MiB. CI `launcher.yml` chưa ai xem kết quả. Máy dev không có `gh`.
- Feature 003 (`003-password-self-service`, nhánh tạo từ 002): 33/33 task `[X]`, E2E pass trên server thật
  (`docs/spikes.md` mục "E2E của 003"). Đã push. PR chưa mở: mở sau khi 002 merge, hoặc mở với base
  `002-register-and-approve`. Nhánh có cả bản sửa unit gateway của 001 (`f5d095b`), đã cài lên server bằng
  `install.sh` (cherry-pick trên nhánh `fix/samba-bind-all` của repo server).
- Server NetBird đã tự lên **0.85.0** (image `latest`). `SUPPORTED_NETBIRD_VERSIONS` mặc định giờ là
  `0.84.0 0.85.0`.

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước, tự tạo nhánh feature, **tự push nhánh feature khi cần**. Hỏi trước khi mở PR hoặc
  merge. Không force-push.
- Commit và PR: không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài. Không commit PAT, mật khẩu Samba, fixture có email thật.
- **Server thật: chỉ đọc.** Mọi thay đổi trên server chỉ qua `server/install.sh`.
- Không thêm user `polym-gw` vào group `docker`.
- Yêu cầu có hai cách hiểu khác nhau về phạm vi thì hỏi trước (như "chạy nền" ở 002).

## 3. Bản đồ repo

```
gateway/                 polym-gateway (axum, SQLite) + bin polym-admin; đã có recovery/enroll, password/reset
crates/polym-toolcfg/    parser launcher.toml
crates/polym-pwpolicy/   policy mật khẩu dùng chung (gateway check_policy + launcher PolicyList)
crates/polym-core/       logic launcher, không phụ thuộc Tauri
  src/netbird/           trait NetbirdCli, parser status --json, classify, ProcessNetbirdCli
  src/flow/              AppState/Snapshot, Supervisor (task tokio) và Handle (cửa vào cho UI)
  src/invite/            parse_invite_input, InviteClient (gọi thẳng management, không PAT)
  src/onboard.rs         client /polym/onboard (pending, approve, password/reset)
  src/private.rs         client gateway private (/me, /recovery/enroll, /password/reset)
  src/recovery.rs        RecoveryEntries, AccountInfo, trait MachineStore, ResetOptions
  src/features.rs        FileFeatureSource đọc [features] từ POLYM_LAUNCHER_TOML
  src/diag.rs            gói "Copy thông tin gửi admin", che nbi_…
  tests/support/         FakeCli, FakeOnboard, FakeInvites, Harness (tokio time pause)
launcher/                app Tauri 2 + Svelte 5 (TypeScript 5)
  src-tauri/src/main.rs  khay "Mở Polym"/"Thoát"; giữ app khi đóng cửa sổ nếu chạy nền bật
  src-tauri/src/settings.rs  settings.json (run_in_background, device_id, last_account) cạnh thư mục log
  src-tauri/src/keystore.rs  OsStore: khoá trong Credential Manager / Secret Service
  src/screens/           Checking, NotInstalled, Welcome, Register, ResetPassword, LoggingIn, Connecting, Pending, Blocked, Home, ErrorScreen
  src/components/        StatusBar, ErrorPanel, PolicyList, NewPasswordForm, PendingCard, ConfirmDialog
.github/workflows/       gateway.yml (giới hạn -p), launcher.yml
```

Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`.

## 4. Việc còn lại của 002

- T064 xong: `docs/spikes.md` mục "E2E của 002" ghi "pass, không ghi số". Chủ dự án không có số đo
  SC-001/SC-002/SC-005, câu lỗi thật, bộ ký tự mã mời; chưa có fixture thật. Lần E2E kế tiếp nên lưu fixture.
- Chưa thử bằng tay: bấm icon khay, mục "Thoát". Đo RAM (T062) làm ở màn Chào, chưa đo ở màn đã kết nối.
- Fedora: icon khay cần `libayatana-appindicator-gtk3` lúc chạy; đã thêm vào `bundle.linux.rpm.depends` ở 003.
- Constitution đã lên 1.0.1 (nguyên tắc I: 80 MB chỉ tính `polym-launcher.exe`, WebView2 ghi riêng).
  Số đo: cửa sổ mở 9,5 MB / tổng 166 MB; chạy nền 9,4 MB, không còn WebView2.

## 5. Việc còn lại của 003

Kiểm tra đã chạy (2026-12-08, Windows): `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D
warnings`, `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test` đều sạch.

| Mục | Kết quả |
|---|---|
| Bộ cài NSIS | 4,15 MiB (002: 3,98; tăng do `keyring`) |
| RAM màn đã kết nối, bản release | `polym-launcher.exe` private working set 8,3 MB (cổng 80 MB: đạt). `msedgewebview2.exe` 6 tiến trình, tổng private bytes ~178 MB (đo bằng `Get-Process`, không cùng thước với 231,7 MB của 002) |
| Cài lại (FR-001) | Cài `/S` → chạy → gỡ `/S` → cài lại: `device_id` giữ nguyên. Bộ gỡ chỉ xoá file của app; `settings.json` và `logs` ở lại. Dữ liệu WebView nằm ở `%LOCALAPPDATA%\online.junnio.polym`, tách khỏi `settings.json`. Chưa kiểm khoá `Polym/recovery` qua cài lại vì tài khoản máy dev là `owner`, không có khoá |

Lỗi và việc còn mở tìm thấy khi chạy E2E (chưa sửa, chờ chủ dự án quyết):
- Đã sửa trên nhánh `fix/watch-connected-status`: khi Connected, launcher hỏi `netbird status` mỗi 10 giây
  (`CONNECTED_POLL_INTERVAL`), trừ lúc giữ màn "Đã đổi mật khẩu". Trước đó `netbird down` từ ngoài thì launcher
  vẫn hiện "đã kết nối" tới khi mở lại (lỗi có từ 002).
- **Trình duyệt còn phiên Google** thì link đăng nhập nhảy thẳng sang Google, người dùng local không chọn được
  email/mật khẩu. Cách tạm: log out dashboard trước. Gợi ý: thêm nút "Copy link" ở màn đăng nhập.
- Có lần thấy một `up` thừa ngay sau khi vào Connected (Connected → LoggingIn → Connected trong 0,2 giây,
  15:23:38). Chưa rõ do bấm nút hay do supervisor.
- Lỗi của gateway private được log dưới target `polym_core::onboard` vì dùng chung `error_from`; dễ đọc nhầm.
- Chưa kiểm: mật khẩu cũ bị từ chối sau khi đổi; khoá `Polym/recovery` còn qua cài lại (lúc đó tài khoản là
  `owner`); câu Google/admin trên màn Tài khoản (logic đã kiểm qua `/me`).
- Kho bí mật Fedora mới chạy trong CI, chưa thử trên máy Fedora thật.
- Máy dev đang ở profile NetBird `test1` (tài khoản test). Quay về: `netbird profile select default`. Admin
  xoá hoặc khoá tài khoản test.

Điểm thiết kế cần nhớ của 003:
- Khoá lưu ở Credential Manager target `Polym/recovery` (Fedora: Secret Service, service `Polym`), JSON
  `{"v":1,"accounts":[{"email","key"}]}`, tối đa 10 tài khoản. `settings.json` giữ `device_id` và `last_account`.
- Đang kết nối: `POST /password/reset` qua gateway private; lỗi `UNKNOWN_PEER` hoặc `NO_NETWORK` thì chuyển sang
  khoá của máy. Chưa kết nối: đường khoá qua onboard. `INVALID_KEY` xoá khoá cục bộ.
- Đổi xong: giữ màn "Đã đổi mật khẩu" 2 giây, `netbird down` nếu đang kết nối, rồi `up` với notice
  `password_changed`.
- `POLYM_PRIVATE_BASE` cố định lúc build (mặc định `http://100.89.253.110:7000`, có comment `shortcut:`).

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX. Python trên Windows ghi CRLF khi mở file
  text mặc định: dùng `newline=''`, hoặc `sed -i 's/\r$//'` sau đó.
- Log launcher: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log` (UTF-8, PowerShell 5.1 cần `-Encoding UTF8`).
  Cài đặt: `%LOCALAPPDATA%\Polym\settings.json`.
- Đo RAM: đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4.
- bats local: `npm i bats@1.11.0` vào scratchpad rồi `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối>`.
- Bit thực thi: `git update-index --chmod=+x <file>`.
- Skill `netbird-docs` tra API NetBird; management 0.84.0, client 0.84.1.

## 7. Bẫy đã gặp

- reqwest đưa URL vào thông báo lỗi → luôn `e.without_url()` trước khi log (test `redaction.rs` bắt được).
- `tokio::time::pause` + wiremock dễ làm timeout reqwest tự chạy; test supervisor dùng fake trait.
- TypeScript 7 làm hỏng svelte-check → giữ `typescript@^5`.
- Cargo không cho đặt `lto`/`panic` theo package → profile riêng `release-launcher`.
- Supervisor của 002 viết code trước test (lệch constitution X). Ở 003 viết test trước cho client gateway,
  sinh `device_id`, và nhánh supervisor mới.
- Chạy nền bật thì đóng cửa sổ không thoát app. Muốn dừng hẳn khi test: "Thoát" trên khay hoặc
  `Stop-Process -Name polym-launcher`.
- `tmpfile` trong `$(...)` mất mảng dọn dẹp; `[ -f x ] && …` cuối hàm dưới `set -e`; SIGPIPE với `pipefail`
  (từ 001, vẫn đúng cho `server/`).
