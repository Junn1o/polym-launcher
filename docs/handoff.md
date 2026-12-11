# Bàn giao phiên làm việc — 2026-12-11 (005 và PR #8 đã merge, 006 đã plan)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- 001–004 đã merge vào `master` (`946f00f`, PR #6).
- 005 đã merge vào `master` (`dc38988`, PR #7). `master` không bật branch protection.
  `.specify/feature.json` (bị gitignore) trỏ `specs/006-p2p-file-transfer`.
- `tasks.md`: T001–T052 xong. Kết quả E2E ở `docs/spikes.md` mục "E2E của 005" và S5 "Kết quả bước 5".
- E2E tìm và sửa 3 lỗi: icon Lucide alias (`7dd9855`), CSP thiếu `blob:` cho icon ảnh (`bf7ee04`), log tool console
  chạy lâu không cập nhật (`b8b0365`). Bản đang cài trên máy dev có `b8b0365`.
- `launcher.toml` trên server vẫn là bản E2E (21 tool, mục 4); trả về bản gọn nếu cần.

- PR #8 (`fix-welcome-poll-and-remap`, 2 lỗi ngoài 005) đã merge vào `master` (`5cc61fe`).

Việc tiếp theo:
1. Nhánh `006-p2p-file-transfer` (từ `master` `5cc61fe`), chưa push. Đã clarify, plan, tasks, analyze và implement
   T001–T065 (`specs/006-…/tasks.md`). Kiểm cục bộ xanh (fmt, clippy, `cargo test --workspace`, npm check/test).
   Còn: T052 cập nhật gateway trên server (cần người dùng chạy sudo, ghi backup/rollback trước), T066 build bộ cài,
   T067 E2E hai máy theo `quickstart.md`, T068 ghi `docs/spikes.md` và hỏi trước khi mở PR.
   - Khác plan: dải IP cố định `100.64.0.0/10` (R2); `GET /peers` thêm `user_id`; hộp thoại chọn file/thư mục gọi
     từ Rust, không thêm gói npm.
   - Quyết định chính: không làm `polym-helper`, không UAC: NetBird tự tạo quy tắc tường lửa `Netbird` cho IP
     NetBird (kiểm trên máy dev). Fedora ẩn cả mục. "Nhận file" mặc định tắt. Hộp thư theo `user_id` NetBird,
     gateway thêm `GET /users`. Trạng thái lần truyền lưu đĩa để "Gửi tiếp" sau khi launcher thoát.
   - Hộp thư tự xoá sau 30 ngày (cron `_inbox` của 001), spec cũ ghi 7 đã sửa.
2. Việc còn mở của 004 (mục 4b: `1219`, R4, đổi ký tự ổ, cài/gỡ NSIS thật). 007, 008 mới có `spec.md`.
- Comment nhắc lại code đã dọn (`649d42a`, theo skill `no-comment`); các comment còn lại đã đọc và giữ.
- Máy dev: launcher đã thoát; `app.exe` (tool ẩn của E2E) có thể còn chạy. `launcher.toml` server vẫn bản E2E.
- Kiểm tra cục bộ đều xanh: `cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings`,
  `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`.
- Thư mục build đã chuyển khỏi ổ `E:` (từng đầy, link lỗi `os error 112`) sang
  `G:\DATA\Project\ProjectCache\polym-launcher\target`, đặt bằng `.cargo/config.toml` (`build.target-dir`) chỉ có
  trên máy dev, bỏ qua qua `.git/info/exclude`. Bộ cài: `<target>\release-launcher\bundle\nsis\`. Clone mới cần tạo lại
  file đó.
- Server NetBird 0.85.0. 005 không đổi gì phía server; `launcher.toml` mẫu ở `docs/design.md` 5.2.
- `gh` chỉ có trên server. Mở PR qua
  `ssh local 'cd /disk/polym-launcher && gh pr create … --body-file -' < body.md` (cần push nhánh trước).

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước, tự tạo nhánh feature, **tự push nhánh feature khi cần**. Hỏi trước khi mở PR hoặc
  merge. Không force-push.
- Commit và PR: không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài. Không commit PAT, mật khẩu Samba, fixture có email thật.
- **Server thật:** cấu hình hệ thống chỉ đổi qua `server/install.sh`. Từ 2026-12-10 người dùng cho Claude ghi qua
  SSH (không sudo) để dựng dữ liệu E2E, vd. `/disk/polym/tool/`. Lệnh `sudo` bị chế độ auto chặn.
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
  src/diag.rs            gói "Copy thông tin gửi admin", che nbi_…, dòng ổ (drive_line)
  src/drives/            ổ mạng 004: DriveOs/DriveConfig, reconcile, worker, cleanup
  tests/support/         FakeCli, FakeOnboard, FakeInvites, Harness (tokio time pause)
launcher/                app Tauri 2 + Svelte 5 (TypeScript 5)
  src-tauri/src/main.rs  khay "Mở Polym"/"Thoát"; giữ app khi đóng cửa sổ nếu chạy nền bật
  src-tauri/src/settings.rs  settings.json (run_in_background, device_id, last_account) cạnh thư mục log
  src-tauri/src/keystore.rs  OsStore: khoá trong Credential Manager / Secret Service
  src-tauri/src/drives_win.rs  WinDriveOs (Win32), test #[ignore] cần VPN
  src/screens/           Checking, NotInstalled, Welcome, Register, ResetPassword, LoggingIn, Connecting, Pending, Blocked, Home, Drives, ErrorScreen
  src/components/        StatusBar, ErrorPanel, PolicyList, NewPasswordForm, PendingCard, ConfirmDialog, DriveCard
.github/workflows/       gateway.yml (giới hạn -p), launcher.yml
```

Build bộ cài: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`.

## 4. 005-tool-panel-runner: đã làm và việc còn lại

Thiết kế: `docs/design.md` 3.8, chi tiết `specs/005-tool-panel-runner/research.md`. Fedora ẩn bảng công cụ.

Đã có:
- `crates/polym-toolcfg`: `parse` trả `LineError { line, message, unsupported_schema }`; `order` là `Option`.
- `crates/polym-core/src/tools/`: `view.rs` (dựng nhóm, ghim), `launch.rs` (lệnh chạy python/exe/bat, env
  `POLYM_*`), `runs.rs` (`RunRegistry`, 10.000 dòng, giữ 10 lần đã xong, không xoá lỗi ẩn chưa xem, `decode`),
  `worker.rs` (đọc `T:\launcher.toml` khi ổ `Connected`, 10 s timeout, một lần đọc một lúc, cache
  `%LOCALAPPDATA%\Polym\tools\launcher.toml`, nạp lại 300 s/Làm mới/đổi ổ, icon ≤ 512 KB png/svg/ico).
  `features.rs`: `SharedFeatures`; supervisor có `Command::FeaturesChanged`.
- `launcher/src-tauri/src/tools_win.rs`: job object (suspended → assign → resume), dừng = `TerminateJobObject`,
  pipe đọc bằng thread, giải mã OEM khi không phải UTF-8, tool ẩn ghi stderr ra `runs\<id>.err` (giữ 19 file).
  Test `#[ignore]` chạy thật: `cargo test -p polym-launcher -- --ignored`.
- `commands.rs`: `tools_get/refresh`, `tool_run/stop/icon`, `tool_runs`, `run_log/close/seen`; `diagnostics_copy`
  nhận `tool` và `tool_config`; toast khi tool ẩn lỗi lúc cửa sổ ẩn; tiêu đề cửa sổ theo `ui.title`.
- UI: `screens/Tools.svelte` (nhóm, tìm không dấu, dải lỗi cấu hình), `screens/Runs.svelte` (tab "Đang chạy"),
  `components/ToolGrid.svelte`/`ToolCard.svelte`/`ToolIcon.svelte`, `lib/runs.svelte.ts`, `lib/search.ts`,
  `lib/icons.ts` (Lucide tải lười); Trang chủ có thông báo, thẻ ghim, lỗi tool ẩn chưa xem.

Trạng thái ổ tool trên server (`/disk/polym/tool/`, dựng cho E2E):
- `_runtime/python-3.12/` (embeddable 3.12.10 + `requests`, `Pillow`, đã compileall), `demo/` (`hello.py`,
  `fail.py`, `fail_late.py` chờ 5 s rồi lỗi, `spam.py`, `s5.py`, `child.bat`, `data.txt`, `app/app.exe` của người
  dùng, `chmod 755`), `icons/hello.png`, `icons/fail.svg`.
- `launcher.toml` hiện có 21 tool (12 tool giả để thử tìm kiếm), `foo = 1` trong `[ui]`, `approve_pending = false`,
  `announcement = ""`. Bản trước từng bước: `/tmp/launcher.toml.orig`, `.good`, `.pre-search` trên server.
- Kiểm cấu hình không cần sudo: `scp` file về rồi
  `cargo run -q -p polym-gateway --bin polym-admin -- --config server/templates/gateway.toml.example validate-tools <file>`.

Đã xác minh ở E2E: bấm toast không mở cửa sổ (R9), lỗi chưa xem hiện khi mở lại. Chưa xác minh: pipe của tool
console gãy khi launcher thoát hẳn (comment `shortcut:` trong `tools_win.rs`).
- `diagnostics_copy` cho lỗi cấu hình dùng mã `TOOL_CONFIG` (chỉ là chuỗi trong bản copy, không có trong `ALL`).

## 4b. 004-network-drives: đã làm và việc còn lại

Quyết định clarify: Fedora ẩn phần ổ mạng (làm ở feature sau); gỡ cài đặt dọn ổ, credential, mục Intranet; mục
"Ổ mạng" trên thanh điều hướng, không có màn Cài đặt; launcher chạy elevated thì báo mở lại bình thường
(`DRIVE_ELEVATED`). Thiết kế: `docs/design.md` 3.7, chi tiết `specs/004-network-drives/research.md` R1–R11.

Đã có:
- `crates/polym-core/src/drives/`: `mod.rs` (DriveKind, Letters, trait `DriveOs`/`DriveConfig`), `errors.rs`
  (Win32 → 9 mã lỗi mới), `reconcile.rs` (Keep/Map/Remap/Taken; chỉ đụng ổ `\\<ip>\polym-*`), `worker.rs` (task
  theo dõi Snapshot, thử lại 2/4/8/16 s khi `SMB_UNREACHABLE`, lấy lại credential một lần khi `SMB_AUTH`, đổi ký tự
  ổ, gỡ kết nối cũ), `cleanup.rs` (gỡ cài đặt). `private.rs` thêm `smb_credential()`.
- `launcher/src-tauri/src/drives_win.rs`: `WinDriveOs` bằng `windows-sys` (WNetAddConnection2W/CancelConnection2W,
  CredWriteW kiểu domain target `<ip>`, ZoneMap `Ranges\Polym`, nhãn `MountPoints2\##<ip>#<share>`).
  `--cleanup-drives` chạy trước single-instance; hook NSIS `launcher/src-tauri/windows/hooks.nsh`.
- UI: `screens/Drives.svelte`, `components/DriveCard.svelte`, thẻ ở Trang chủ, chữ trên StatusBar, lỗi qua
  `ErrorPanel` (nút phụ "Đổi ký tự ổ", "Gỡ kết nối cũ và thử lại"). Gói admin có dòng
  `Ổ: T: (polym-tool) — Máy chủ: <ip> — Mã Windows: <n>`.

E2E trên máy thật (2026-12-09, bản release):
- Đạt: P:/R:/T: tự gắn trong 0,4 s sau Connected; credential `Domain Password` user `polym` LOCAL_MACHINE; ZoneMap
  `:Range=100.89.253.110`, `file=1`; Explorer hiện "Polym Share (P:)", "Polym Release (R:)", "Polym Tool (T:)" (R5);
  ghi P: được, R: bị từ chối; test `#[ignore]` thật của `drives_win.rs` đạt (chạy khi máy đã có credential, không
  thì ra 86). Bộ cài NSIS 4,19 MiB; `polym-launcher.exe` 8,6 MB private working set sau 137 s (cổng 80 MB),
  WebView2 ~174 MB.
- `smb-rotate`: ổ đang gắn vẫn chạy (phiên SMB cũ còn sống). Sau khi gắn mới (`action=Map`) đăng nhập được bằng
  mật khẩu mới.
- **Vấn đề mở 1 — `1219` sau khi VPN nối lại.** Launcher thấy ổ không tới được nên `Remap` (gỡ rồi gắn với user +
  mật khẩu ghi rõ) và gặp `SMB_CONFLICT` (1219); phải bấm "Gỡ kết nối cũ và thử lại". Giả thuyết: Windows đã tự nối
  lại bằng phiên của nó. Hướng sửa chưa làm: gặp 1219 thì gắn lại một lần không truyền user/mật khẩu. Kiểm lại
  trước: `netbird down`, chờ 15 s, `netbird up`, xem log.
- **Vấn đề mở 2 — tự gỡ ổ khi mất mạng (FR-015a, T042) đã TẮT.** Code giữ trong worker (`drop_ours`, test
  `losing_the_network_puts_every_drive_on_hold_then_drops_ours`); app truyền `offline_grace: None` trong
  `launcher/src-tauri/src/main.rs`. Lý do: gỡ ổ T: còn cửa sổ/file mở khi server mất làm `WNetCancelConnection2W`
  chờ ~45 s và Explorer treo theo. Bật lại: `Some(OFFLINE_GRACE)` (10 s), sau khi tìm cách gỡ không khoá Explorer.
- Chưa kiểm: R4 (mở file trên T: có hiện "Open File – Security Warning" không), R8 mã nhóm bảo mật, đổi ký tự ổ
  trên máy thật, cài/gỡ bằng bộ cài NSIS thật (mới chạy `--cleanup-drives` trên bản debug, thoát 0).

Bước tiếp theo:
1. Kiểm lại 1219 (xem trên), sửa nếu còn.
2. Phần chưa kiểm ở trên, theo `specs/004-network-drives/quickstart.md` §2–§7.
3. T041: ghi kết quả vào `docs/spikes.md` (mục "E2E của 004") và cập nhật file này; đánh dấu T040, T041.
4. Hỏi người dùng trước khi push và mở PR `004-network-drives` → `master`.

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

- Máy dev còn ổ P:/R:/T:, credential `100.89.253.110`, ZoneMap `Ranges\Polym` và nhãn MountPoints2 của E2E 004;
  dọn bằng `<target>\release-launcher\polym-launcher.exe --cleanup-drives` nếu cần.

Số đo 003 (bản release, Windows): bộ cài NSIS 4,15 MiB; `polym-launcher.exe` 8,3 MB private working set ở màn
đã kết nối (cổng 80 MB); WebView2 tổng ~178 MB private bytes. E2E 003: `docs/spikes.md` mục "E2E của 003".

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX. Python trên Windows ghi CRLF khi mở file
  text mặc định: dùng `newline=''`, hoặc `sed -i 's/\r$//'` sau đó.
- Log launcher: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log` (UTF-8, PowerShell 5.1 cần `-Encoding UTF8`).
  Cài đặt: `%LOCALAPPDATA%\Polym\settings.json`.
- Đo RAM: đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4. Script `.ps1` bị execution
  policy chặn: chạy `powershell -NoProfile -ExecutionPolicy Bypass -File <script>`.
- **Tự test UI không cần người dùng bấm:** mở launcher với
  `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"; Start-Process <exe>` (cài ở
  `%LOCALAPPDATA%\Polym\polym-launcher.exe`), `npm i playwright-core` trong scratchpad, `chromium.connectOverCDP
  ("http://127.0.0.1:9222")`, trang đầu của context đầu. Không gọi `browser.close()` (có thể đóng webview); thoát
  bằng `process.exit`. Gọi thẳng backend: `window.__TAURI_INTERNALS__.invoke("tool_runs")`, `run_log`. Nav dùng
  `getByRole("button", { name: "Công cụ", exact: true })`. Toast và menu khay vẫn cần người dùng. Cổng 9222 mở cho
  mọi tiến trình local khi chạy kiểu này: chỉ dùng lúc test.
- Ép relay: người dùng chạy (admin) `netbird service reconfigure --service-env NB_FORCE_RELAY=true` / `=false`;
  sau đó daemon Idle, launcher về Welcome, bấm "Đăng nhập".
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
- Test tools dùng thời gian thật, thời lượng ngắn; `tokio::time::pause` cộng `spawn_blocking` gây timeout giả.
- Git Bash đổi `/v`, `/delete`, `/c` thành đường dẫn khi gọi `reg`, `net`, `cmd`: dùng `//v` hoặc PowerShell.
  Heredoc bash nuốt `\\` trong raw string Rust: sửa chuỗi có backslash bằng công cụ Edit/Write.
- Ổ mạng: phiên SMB đã đăng nhập sống qua `smb-rotate`; gắn lại với user + mật khẩu ghi rõ khi Windows còn phiên
  khác ra 1219. `GetFileAttributesW` trên ổ chết treo tới timeout SMB: đừng dò ổ chết trên luồng chính hay trước
  khi gỡ (`DriveOs::remote` chỉ đọc đích, không chạm mạng).
- Không `sleep` dài trong lệnh chạy trước mặt (bị chặn): chạy nền rồi chờ thông báo.
