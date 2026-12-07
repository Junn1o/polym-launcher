# Bàn giao phiên làm việc — 2026-12-07 (chuyển sang 003-password-self-service)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- Feature 001 (gateway + server) đã merge (PR #1, #2), đã cài lên server thật.
- Feature 002 (`002-register-and-approve`): code xong, đã push, **chưa có PR, chưa merge**.
  - `specs/002-register-and-approve/tasks.md`: 64/65 task `[X]`. Còn T064 (xem §4).
  - Kiểm tra cuối (Windows, toolchain `windows-gnu`): `cargo fmt`, `cargo clippy --workspace --all-targets
    -- -D warnings`, `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`
    đều sạch. Bộ cài NSIS 3,98 MiB.
  - CI `launcher.yml` (windows-latest + fedora:41) chưa ai xem kết quả. Máy dev không có `gh`.
- Feature 003 (`003-password-self-service`): **chưa bắt đầu**. Chưa có nhánh, chưa có `specs/003-*`.

Thứ tự đề xuất trước khi làm 003:
1. Hỏi chủ dự án có mở PR cho 002 không (không tự mở). Nếu 002 chưa merge, tạo nhánh 003 từ
   `002-register-and-approve`, vì 003 dùng khung launcher của 002.
2. Chạy `/speckit-specify` với mô tả 003 ở §5, rồi clarify → plan → tasks → analyze → implement như 002.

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
  src/onboard.rs         client /polym/onboard (pending, approve); 003 thêm password/reset vào đây
  src/features.rs        FileFeatureSource đọc [features] từ POLYM_LAUNCHER_TOML
  src/diag.rs            gói "Copy thông tin gửi admin", che nbi_…
  tests/support/         FakeCli, FakeOnboard, FakeInvites, Harness (tokio time pause)
launcher/                app Tauri 2 + Svelte 5 (TypeScript 5)
  src-tauri/src/main.rs  khay "Mở Polym"/"Thoát"; giữ app khi đóng cửa sổ nếu chạy nền bật
  src-tauri/src/settings.rs  settings.json (run_in_background) cạnh thư mục log
  src/screens/           Checking, NotInstalled, Welcome, Register, LoggingIn, Connecting, Pending, Blocked, Home, ErrorScreen
  src/components/        StatusBar, ErrorPanel, PolicyList, PendingCard, ConfirmDialog
.github/workflows/       gateway.yml (giới hạn -p), launcher.yml
```

Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`.

## 4. Việc còn lại của 002

- **T064**: ghi kết quả E2E vào `docs/spikes.md` (đóng S1, S3 cho 002), sửa `docs/design.md` 3.2 nếu chuỗi
  lỗi thật khác. Chủ dự án báo T063 (E2E trên server thật) đã pass ngày 2026-12-07, nhưng chưa đưa số đo
  SC-001/SC-002/SC-005, câu lỗi thật, bộ ký tự mã mời, và chưa có fixture thật. Hỏi lại; mục nào không có
  thì ghi "pass, không ghi số". Không bịa số.
- Chưa thử bằng tay: bấm icon khay, mục "Thoát". Đo RAM (T062) làm ở màn Chào, chưa đo ở màn đã kết nối.
- Fedora: icon khay cần `libayatana-appindicator-gtk3` lúc chạy; `tauri.conf.json` `bundle.linux.rpm.depends`
  chưa khai báo.
- Constitution đã lên 1.0.1 (nguyên tắc I: 80 MB chỉ tính `polym-launcher.exe`, WebView2 ghi riêng).
  Số đo: cửa sổ mở 9,5 MB / tổng 166 MB; chạy nền 9,4 MB, không còn WebView2.

## 5. Chuẩn bị cho 003-password-self-service

Mô tả feature (từ danh sách feature cuối `docs/design.md`), dùng cho `/speckit-specify`:

> Lần đầu kết nối, launcher đăng ký recovery key gắn máy và lưu an toàn (Credential Manager / keyring).
> Người dùng đổi hoặc đặt lại mật khẩu mà không cần admin: nếu đang kết nối thì xác thực qua mạng, nếu mất
> kết nối thì dùng recovery key của máy. Tài khoản admin/owner bị từ chối kèm hướng dẫn. Tài khoản Google
> không có chức năng này. Máy không có key mà đang offline thì hướng dẫn liên hệ admin. Sau khi đổi, launcher
> tự kết nối lại.

Thiết kế chi tiết: `docs/design.md` 3.6 (D9), 4.1, 4.2. Gateway đã làm xong phía server ở 001, launcher chỉ là
client. Hợp đồng: `specs/001-polym-gateway-server/contracts/private-api.md` và `onboard-api.md`.

| Gọi | Ở đâu | Ghi chú |
|---|---|---|
| `GET /me` | private `http://<IP wt0 server>:7000` (hiện `100.89.253.110`) | `{user_id,email,name,role,idp,…}`: biết Google hay local, có phải admin/owner không |
| `POST /recovery/enroll {device_id}` | private | Trả `recovery_key` (43 ký tự) **một lần**; enroll lại thì thay key cũ của máy. Từ chối owner/admin và user không phải local |
| `POST /password/reset {new_password}` | private | Khi đang kết nối; danh tính theo IP peer, không hỏi mật khẩu cũ |
| `POST /polym/onboard/password/reset {email,device_id,recovery_key,new_password}` | onboard (public qua Traefik) | Khi mất kết nối |

Điểm cần biết trước khi plan:
- `device_id` phải là UUID **v4** dạng có gạch, đúng 36 ký tự (`gateway/src/recovery.rs` `parse_device_id`).
  Launcher sinh một lần và lưu cố định cho máy.
- Mã lỗi gateway: `BAD_REQUEST`, `WEAK_PASSWORD`, `INVALID_KEY` (401), `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`,
  `UNKNOWN_PEER` (403), `UPSTREAM_UNAVAILABLE` (503, kể cả chờ kiểm key quá 10 giây). Dạng
  `{"error":{"code","message"}}`. Cần thêm mã vào `LauncherError` và bảng câu chữ trong contract UI của 003.
- Policy mật khẩu: dùng lại `polym-pwpolicy` và component `PolicyList`.
- Lưu key: Windows Credential Manager target `Polym/recovery`; Fedora Secret Service. Phải chọn crate (ví dụ
  `keyring`) và đánh giá ảnh hưởng kích thước bộ cài (constitution I). Key là secret: dùng kiểu `Secret`,
  không log, thêm vào test quét log như `redaction.rs`.
- Đổi mật khẩu xoá session local đang active (S4): sau khi đổi, launcher chạy lại luồng đăng nhập (design 3.2),
  tương tự lệnh `RestartLogin` của supervisor.
- **S4 chưa chạy đổi mật khẩu thật**, mới xác minh cú pháp `--help`. E2E của 003 phải đóng S4, dùng tài khoản test.
- Panel chính cần mục "Tài khoản" (`docs/design.md` bảng mục panel, dòng "Tài khoản"): email, loại tài khoản,
  nút "Đổi/Đặt lại mật khẩu"; Google thì hiện "Mật khẩu do Google quản lý". Màn Chào (chưa kết nối) cần lối
  vào đặt lại mật khẩu bằng recovery key.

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
