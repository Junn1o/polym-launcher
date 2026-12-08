# Bàn giao phiên làm việc — 2026-12-08 (chuyển sang 004-network-drives)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- 001 (gateway + server), 002 (đăng ký, duyệt), 003 (tự đổi/đặt lại mật khẩu) đều đã merge vào `master`
  (PR #1–#4). PR #5 (`fix/watch-connected-status`): khi Connected, launcher hỏi `netbird status` mỗi 10 giây
  (`CONNECTED_POLL_INTERVAL`) nên biết `netbird down` hay hết phiên từ ngoài; đã merge.
- Nhánh hiện tại: `004-network-drives`, tạo từ `master` (`17d3a40`), chưa có commit. `.specify/feature.json`
  (gitignore) đã trỏ `specs/004-network-drives`.
- Server NetBird đã tự lên **0.85.0** (image `latest`). `install.sh` chấp nhận `0.84.0 0.85.0`.
- Unit `polym-gateway.service` đã sửa lỗi NoNewPrivileges (xem §7) và đã cài lên server. Repo trên server
  (`/disk/polym-launcher`) đang ở nhánh `fix/samba-bind-all` cộng một cherry-pick `f5d095b`, có thư mục
  `server/bin/` chưa track. Lần cài tới nên chuyển repo server về `master` trước (`git switch master && git pull`),
  để `install.sh` không cài lại unit cũ.
- Máy cài sẵn: `gh` chỉ có trên server (đã đăng nhập). Mở PR qua
  `ssh local 'cd /disk/polym-launcher && gh pr create … --body-file -' < body.md`.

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

## 4. Chuẩn bị cho 004-network-drives

Bước tiếp theo: `/speckit-specify` (sửa spec có sẵn cho khớp thực tế, không viết lại) → clarify → plan → tasks →
analyze → implement, như 002 và 003.

`specs/004-network-drives/spec.md` (và `checklists/requirements.md`) có từ commit `1bb10fa`, viết trước spike.
Ba chỗ lệch với thực tế cần sửa trong specify:
1. **FR-010 "gắn theo tên máy chủ, không theo IP"** mâu thuẫn với contract
   `specs/001-polym-gateway-server/contracts/private-api.md` `GET /smb-credential`:
   `{host, ip, user:"polym", password}`, client map bằng `ip`. Lý do (S5): tên NetBird không phân giải được trên
   máy dev (`wt0` không có DNS server, có thể do DNS management tắt hoặc Cloudflare WARP).
2. **FR-013 vùng Intranet**: map bằng IP thì phải đưa IP vào zone (ZoneMap `Ranges`), không phải domain. Cần
   chốt cách và kiểm không hiện "Open File – Security Warning" (SC-005).
3. **Assumptions "S5 chưa xong"** đã cũ. Phần 004 cần đã kiểm (`docs/spikes.md` S5, lần chạy 2026-12-06):
   smbd nghe `0.0.0.0:445` (`bind interfaces only = no`), nftables chặn 445/7000 từ LAN; `net use
   \\100.89.253.110\polym-tool` bằng user `polym` chạy được; SMB 3.1.1, mã hoá AES-128-GCM (Windows báo
   `Signed=False` vì phiên mã hoá); ghi vào `polym-tool`, `polym-release` bị từ chối, `polym-share` được.
   Chưa làm: đo import Python P2P/relay và Win10 22H2 / Win11 24H2 (thuộc 005, không chặn 004).

Đã có ở server (001): ba share `polym-share` (rw), `polym-release`, `polym-tool` (ro) dưới `/disk/polym`, user
`polym`, `polym-admin smb-rotate` đổi mật khẩu. Thiết kế: `docs/design.md` 3.1, 3.7 (D10), 5.2. Gateway private
gọi được từ launcher qua `PrivateClient` (`crates/polym-core/src/private.rs`); 004 thêm `smb_credential()` vào
trait `Private`. Mật khẩu Samba là secret: kiểu `Secret`, lưu Credential Manager (`cmdkey /add:<ip>`), thêm vào
test quét log như `redaction.rs`.

## 5. Việc còn nợ từ 002 và 003

- Trình duyệt còn phiên Google thì link đăng nhập của `netbird up` nhảy thẳng sang Google, người dùng local không
  chọn được email/mật khẩu. Cách tạm: log out dashboard trước. Gợi ý: nút "Copy link" ở màn đăng nhập.
- Có lần thấy một `up` thừa ngay sau khi vào Connected (Connected → LoggingIn → Connected trong 0,2 giây). Chưa rõ
  do bấm nút hay do supervisor.
- Lỗi gateway private được log dưới target `polym_core::onboard` (dùng chung `error_from`); dễ đọc nhầm.
- Chưa kiểm: mật khẩu cũ bị từ chối sau khi đổi; khoá `Polym/recovery` còn qua cài lại; câu Google/admin trên
  màn Tài khoản (logic đã kiểm qua `/me`); khay "Thoát" bằng tay; kho bí mật trên máy Fedora thật.
- 002: chưa có fixture thật (`invite-*.json`, chuỗi `netbird up` khi pending/blocked); lần E2E kế tiếp nên lưu.
- Admin cần xoá hoặc khoá tài khoản local test của E2E 003. Máy dev còn profile NetBird `test`, `test1` và mục
  `Polym/recovery` của tài khoản test (`cmdkey /delete:Polym/recovery`).

Số đo 003 (bản release, Windows): bộ cài NSIS 4,15 MiB; `polym-launcher.exe` 8,3 MB private working set ở màn
đã kết nối (cổng 80 MB); WebView2 tổng ~178 MB private bytes. E2E 003: `docs/spikes.md` mục "E2E của 003".

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX. Python trên Windows ghi CRLF khi mở file
  text mặc định: dùng `newline=''`, hoặc `sed -i 's/\r$//'` sau đó.
- Log launcher: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log` (UTF-8, PowerShell 5.1 cần `-Encoding UTF8`).
  Cài đặt: `%LOCALAPPDATA%\Polym\settings.json`.
- Đo RAM: đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4.
- bats local: `npm i bats@1.11.0` vào scratchpad rồi `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối>`.
- Bit thực thi: `git update-index --chmod=+x <file>`.
- Skill `netbird-docs` tra docs NetBird ở `../docs/netbird-docs` (không có `Claude.md` trong skill; đọc
  `CLAUDE.md` của repo docs rồi grep `src/pages/`). Server 0.85.0, client máy dev 0.85.0.
- SSH vào server: `/c/Windows/System32/OpenSSH/ssh.exe -o BatchMode=yes local '<lệnh>'`. Báo `Permission denied
  (publickey)` thì người dùng nạp lại khoá bằng `C:\Windows\System32\OpenSSH\ssh-add.exe`. `sudo` và
  `journalctl -u polym-gateway` cần người dùng chạy; lệnh admin trên server thật (kể cả chạy thử) bị chế độ auto
  chặn, nhờ người dùng chạy.
- Test bằng tài khoản khác trên máy dev: `netbird profile add <tên>` / `netbird profile select <tên>`
  (`netbird logout` bị server từ chối `PermissionDenied`). Quay về: `netbird profile select default`.
- Sửa file bằng script: PowerShell có alias `R` (= `Invoke-History`), đừng đặt tên hàm như vậy. File trong repo
  lẫn LF và CRLF (vd. `launcher/src/App.svelte` CRLF trong working tree): script thay chuỗi phải tự nhận kiểu
  xuống dòng.

## 7. Bẫy đã gặp

- systemd tự bật NoNewPrivileges cho service chạy `User=` khác root khi có `RestrictAddressFamilies`,
  `ProtectKernelTunables`, `ProtectKernelModules`, `LockPersonality` (và các mục liệt kê trong comment của unit),
  dù đã ghi `NoNewPrivileges=no`. Khi đó `sudo` trong gateway hỏng. `install.bats` chặn các mục này.
- Test của server/gateway dùng stub cho `sudo`/`docker`: đường đổi mật khẩu chỉ lộ lỗi khi chạy trên server thật.
  Feature nào gọi wrapper hay lệnh hệ thống mới thì E2E phải chạy thật.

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
