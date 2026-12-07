# Bàn giao phiên làm việc — 2026-12-07

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- Feature 001 (gateway + server) đã merge (PR #1, #2), đã cài lên server thật, S5 đã ghi kết quả.
- Nhánh đang làm: `002-register-and-approve`, đã push lên origin. Chưa có PR.
- `specs/002-register-and-approve/tasks.md`: 64/65 task `[X]`. Còn T064 (xem §4).
- `.specify/feature.json` trỏ `specs/002-register-and-approve` (file này nằm trong `.gitignore`).
- Kiểm tra cuối cùng (Windows, toolchain `windows-gnu`):
  - `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`: sạch.
  - `cargo test --workspace`: toàn bộ qua (gateway, polym-core, polym-pwpolicy, polym-toolcfg).
  - `npm --prefix launcher run check` (svelte-check) và `npm --prefix launcher test` (vitest): sạch.
  - Bộ cài NSIS `Polym_0.1.0_x64-setup.exe`: 3,95 MiB.
  - CI workflow `launcher.yml` (windows-latest + fedora:41) **chưa chạy lần nào** trên GitHub. Xem tab Actions sau
    lần push tới.

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước, tự tạo nhánh feature, **tự push nhánh feature khi cần**. Hỏi trước khi mở PR hoặc
  merge. Không force-push.
- Commit và PR: không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài. Không commit PAT, mật khẩu Samba, fixture có email thật.
- **Server thật: chỉ đọc.** Mọi thay đổi trên server chỉ qua `server/install.sh`.
- Không thêm user `polym-gw` vào group `docker`.

## 3. Bản đồ repo (phần mới của 002)

```
crates/polym-pwpolicy/   policy mật khẩu dùng chung; gateway check_policy đã chuyển sang crate này
crates/polym-core/       logic launcher, không phụ thuộc Tauri
  src/netbird/           trait NetbirdCli, parser status --json, classify (Signal), ProcessNetbirdCli
  src/flow/              AppState/Snapshot, Supervisor (task tokio) và Handle (cửa vào cho UI)
  src/invite/            parse_invite_input, InviteClient (gọi thẳng management, không PAT)
  src/onboard.rs         client /polym/onboard (pending, approve)
  src/features.rs        FileFeatureSource đọc [features] qua polym_toolcfg từ POLYM_LAUNCHER_TOML
  src/diag.rs            gói "Copy thông tin gửi admin", che nbi_…
  tests/support/         FakeCli, FakeOnboard, FakeInvites, Harness (tokio time pause)
launcher/                app Tauri 2 + Svelte 5 (TypeScript 5; svelte-check chưa chạy với TS 7)
  src-tauri/build.rs     sinh capabilities/main.json từ main.json.in theo POLYM_DOMAIN
  src/screens/           Checking, NotInstalled, Welcome, Register, LoggingIn, Connecting, Pending, Blocked, Home, ErrorScreen
.github/workflows/launcher.yml   CI launcher; gateway.yml đã giới hạn -p để không phải cài WebKitGTK
```

Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`
(profile `release-launcher` trong `Cargo.toml` gốc: `opt-level="s"`, `lto`, `panic="abort"`; không đổi
profile `release` của gateway).

## 4. Việc còn lại của 002

### T062 — đã qua (constitution 1.0.1)

Chủ dự án chọn sửa constitution: ngưỡng 80 MB chỉ tính `polym-launcher.exe`, WebView2 đo và ghi riêng.
Thêm chế độ chạy nền (FR-036, T065): đóng cửa sổ thì huỷ WebView, launcher còn icon khay; tắt được ở
Trang chủ, lưu ở `%LOCALAPPDATA%\Polym\settings.json`.

Đo ngày 2026-12-07, bản `release-launcher`, sau 2 phút không thao tác, màn Chào (NetBird đang chưa đăng nhập,
chưa đo lại ở màn đã kết nối):

| Đo | `polym-launcher.exe` | Tổng kể cả WebView2 |
|---|---|---|
| Cửa sổ mở | 9,5 MB | 166,0 MB (8 tiến trình) |
| Đóng cửa sổ, chạy nền | 9,4 MB | 9,4 MB (không còn WebView2) |

Đã thử: chạy lại exe khi đang chạy nền thì mở lại cửa sổ; tắt chạy nền thì đóng cửa sổ là thoát. Chưa thử
bằng tay: bấm icon khay và mục "Thoát".

### T063 — E2E trên server thật: chủ dự án báo đã pass (2026-12-07), chưa có số đo và fixture thật

Theo `specs/002-register-and-approve/quickstart.md` mục 3. Cần admin tạo một lời mời và một tài khoản Google
test. Lưu fixture thật (`invite-0.84.0-*.json`, `up-0.84.1-pending.txt`, `status-0.84.1-pending.json`,
`up-0.84.1-blocked.txt`), sửa bảng dịch lỗi nếu khác. Lúc chạy thử ngày 2026-12-07 thấy server đang có
1 tài khoản chờ duyệt.

### T064 — ghi kết quả E2E vào `docs/spikes.md` (S1, S3), sửa `docs/design.md` 3.2 nếu cần.

## 5. Điểm chưa xác minh (kiểm trong T063)

- Response 200 thật và mã lỗi khi mã mời hết hạn, đã dùng, email đã có tài khoản.
- Bộ ký tự của 36 ký tự trong mã mời (đang nhận `[A-Za-z0-9]`).
- Output thật của `netbird up` và `management.error` khi pending/blocked.
- Dòng stdout chứa URL đăng nhập của `netbird up` (fallback: chạy lại `up`).
- Fedora: user thường có gọi được daemon NetBird không.

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX.
- Đọc log launcher: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log` (UTF-8, PowerShell 5.1 cần
  `Get-Content -Encoding UTF8`).
- bats local: `npm i bats@1.11.0` vào scratchpad rồi `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối>`.
- Bit thực thi: `git update-index --chmod=+x <file>`.
- Skill `netbird-docs` tra API NetBird; management 0.84.0, client 0.84.1.

## 7. Bẫy đã gặp

- reqwest đưa URL vào thông báo lỗi; URL lời mời chứa mã đầy đủ → luôn `e.without_url()` trước khi log
  (test `redaction.rs` bắt được).
- `tokio::time::pause` + wiremock dễ làm timeout reqwest tự chạy; test supervisor dùng fake trait, không dùng
  wiremock.
- TypeScript 7 làm hỏng svelte-check → giữ `typescript@^5`.
- Cargo không cho đặt `lto`/`panic` theo package → dùng profile riêng `release-launcher`.
- `tmpfile` trong `$(...)` mất mảng dọn dẹp; `[ -f x ] && …` cuối hàm dưới `set -e`; SIGPIPE với `pipefail`
  (từ 001, vẫn đúng cho `server/`).
