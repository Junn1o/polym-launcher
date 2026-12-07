---

description: "Task list for 002-register-and-approve"
---

# Tasks: Đăng ký bằng lời mời và tự duyệt tài khoản

**Input**: Design documents from `specs/002-register-and-approve/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Có. Constitution X bắt buộc test-first cho parser `netbird status --json` và lỗi `netbird up`.
Spec yêu cầu kiểm SC-004 và SC-006 bằng bộ test. Test trong từng story viết trước và phải FAIL trước khi
implement.

**Organization**: Tasks gom theo user story của spec.md (US1–US3). Khung launcher và luồng kết nối tối thiểu
(FR-030–FR-035, Clarify Q1) nằm ở Foundational vì cả ba story đều cần.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (khác file, không phụ thuộc task chưa xong)
- **[Story]**: US1–US3 theo spec.md
- Đường dẫn theo plan.md: `crates/polym-core/`, `crates/polym-pwpolicy/`, `launcher/` (frontend `launcher/src`,
  Rust `launcher/src-tauri`), `gateway/` ở gốc repo

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Tạo crate, app Tauri và CI

- [X] T001 Thêm `crates/polym-core`, `crates/polym-pwpolicy`, `launcher/src-tauri` vào members của `Cargo.toml` gốc; thêm profile release cho crate `polym-launcher` (`opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`) theo research R13; thêm `launcher/node_modules/`, `launcher/dist/`, `launcher/src-tauri/capabilities/main.json` (file sinh) vào `.gitignore`
- [X] T002 [P] Tạo crate `crates/polym-pwpolicy/Cargo.toml` (không dependency) với `src/lib.rs` khai báo `PolicyReport` và `evaluate(password, confirm)` trả `todo!()`
- [X] T003 [P] Tạo crate `crates/polym-core/Cargo.toml` với dependencies theo plan.md Technical Context (tokio process/time/sync/macros, reqwest rustls-tls + json, serde, serde_json, url, time, zeroize, thiserror, tracing, async-trait, `polym-toolcfg` path) và dev-dependencies (wiremock, tokio test-util, tempfile); `src/lib.rs` khai báo các module rỗng theo cây thư mục trong plan.md
- [X] T004 Khởi tạo frontend `launcher/package.json`, `launcher/vite.config.ts`, `launcher/svelte.config.js`, `launcher/tsconfig.json`, `launcher/index.html`, `launcher/src/main.ts`, `launcher/src/App.svelte` (Svelte 5, TypeScript, `@tauri-apps/api` 2, `@lucide/svelte`; dev: vite, vitest, svelte-check, `@tauri-apps/cli` 2); script `dev`, `build`, `check`, `test`, `tauri`
- [X] T005 Khởi tạo `launcher/src-tauri/Cargo.toml` (crate `polym-launcher`: tauri 2, `tauri-plugin-single-instance`, `tauri-plugin-opener`, `tauri-plugin-clipboard-manager`, `polym-core`, tracing, tracing-appender), `launcher/src-tauri/build.rs` (sinh `capabilities/main.json` từ `capabilities/main.json.in` bằng cách thay `{{POLYM_DOMAIN}}` theo biến môi trường `POLYM_DOMAIN`, mặc định `vpn.junnio.online`, có `cargo:rerun-if-env-changed=POLYM_DOMAIN`, rồi gọi `tauri_build::build()`), `launcher/src-tauri/src/main.rs` mở một cửa sổ rỗng; `launcher/src-tauri/icons/` từ `npm --prefix launcher run tauri icon`
- [X] T006 Viết `launcher/src-tauri/tauri.conf.json`: cửa sổ `main` 960×640, tối thiểu 800×560, tiêu đề "Polym"; bundle NSIS `installMode: "currentUser"`, WebView2 `embedBootstrapper`; bundle RPM phụ thuộc `webkit2gtk4.1`; CSP theo `contracts/tauri-ipc.md` §Capabilities
- [X] T007 [P] Viết mẫu `launcher/src-tauri/capabilities/main.json.in` theo `contracts/tauri-ipc.md` §Capabilities (`opener:allow-open-url` scope `https://{{POLYM_DOMAIN}}/*`, `clipboard-manager:allow-write-text`, `core:event:default`)
- [X] T008 [P] Tạo `.github/workflows/launcher.yml`: job `windows-latest` (fmt, clippy `-D warnings`, `cargo test -p polym-pwpolicy -p polym-core`, `npm ci`, `npm run check`, `npm test`, `npm --prefix launcher run tauri build -- --bundles nsis`, fail nếu file `.exe` NSIS > 15 MB, upload artifact); job Fedora container (`fedora:41`, cài `webkit2gtk4.1-devel libsoup3-devel openssl-devel`, `cargo test`, `npm ci` và `npm --prefix launcher run tauri build -- --bundles rpm`); thêm `crates/polym-pwpolicy/**` vào `paths` của `.github/workflows/gateway.yml`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Khung launcher, luồng kết nối tối thiểu (FR-030–FR-035), log và lỗi dùng chung

**⚠️ CRITICAL**: Không story nào bắt đầu trước khi phase này xong

### Hạ tầng core

- [X] T009 [P] Implement `crates/polym-core/src/site.rs`: `DOMAIN` từ `option_env!("POLYM_DOMAIN")` mặc định `vpn.junnio.online`; hàm `management_url()` = `https://{domain}:443`, `api_base()`, `onboard_base()` theo research R15
- [X] T010 [P] Implement `crates/polym-core/src/secret.rs`: `Secret` (bọc `Zeroizing<String>`, Debug/Display in `***`, `expose()`), `InviteToken` theo `data-model.md` `InviteToken.value` (Display/Debug rút gọn `nbi_ab…`, `expose()` chỉ dùng khi dựng URL); unit test trong cùng file kiểm `format!("{:?}")` không lộ giá trị
- [X] T011 [P] Implement `crates/polym-core/src/error.rs`: enum `LauncherError` với đủ mã trong `data-model.md` §LauncherError, `code() -> &'static str`, serialize thành `{ "code" }` (`contracts/tauri-ipc.md`)
- [X] T012 [P] Implement `crates/polym-core/src/diag.rs`: `DiagnosticBundle` theo `data-model.md` `DiagnosticBundle.code`, `DiagnosticBundle.launcher_version`, `DiagnosticBundle.os`, `DiagnosticBundle.netbird_version`, `DiagnosticBundle.log_tail` (đọc 50 dòng cuối file log), che mọi chuỗi khớp `nbi_[A-Za-z0-9]{8,}` thành dạng rút gọn; unit test che mã
- [X] T013 [P] Implement `launcher/src-tauri/src/logging.rs`: `tracing-appender` xoay theo ngày, giữ 7 file, thư mục `%LOCALAPPDATA%\Polym\logs\` hoặc `~/.local/share/polym/logs/`, file `launcher.log` (research R11); trả đường dẫn file cho `diag.rs`

### NetBird CLI (test-first, constitution X)

- [X] T014 [P] Tạo fixture `crates/polym-core/tests/fixtures/status-0.84.1-idle.json` (output thật trong `docs/spikes.md` S3) và biến thể dựng từ nó: `status-0.84.1-connected.json`, `-connecting.json`, `-needslogin.json`, `-loginfailed.json`, `-sessionexpired.json`, `-mgmt-error-pending.json`, `-wrong-mgmt-url.json`; fixture text `up-0.84.1-pending-src.txt` (`user is pending approval by owner a***@gmail.com`) và `up-0.84.1-blocked-src.txt` (`user is blocked`) ghi rõ nguồn là source v0.84.1, chưa phải output thật
- [X] T015 [P] Viết test-first `crates/polym-core/tests/status_parse.rs`: parse đủ field `data-model.md` `NetbirdStatus.daemonStatus`, `NetbirdStatus.management.url`, `NetbirdStatus.management.connected`, `NetbirdStatus.management.error`, `NetbirdStatus.netbirdIp`, `NetbirdStatus.fqdn`, `NetbirdStatus.peers.connected`, `NetbirdStatus.peers.total`; field thiếu → rỗng; `daemonStatus` lạ → `Unknown`; JSON hỏng → lỗi `NETBIRD_CLI_FAILED`
- [X] T016 [P] Viết test-first `crates/polym-core/tests/classify.rs` theo research R7 và `contracts/netbird-upstream.md` §Chuỗi phân loại: mỗi fixture T014 ra đúng `Signal`; `pending approval` thắng `user is blocked`; match không phân biệt hoa thường; `up` lỗi + `NeedsLogin` không có chuỗi → `Ambiguous`
- [X] T017 Implement `crates/polym-core/src/netbird/mod.rs` (trait `NetbirdCli`: `locate`, `status`, `up`, `down`, `version`; kiểu `UpOutcome` theo `data-model.md` `UpOutcome.login_url`, `UpOutcome.exit`, `UpOutcome.output_tail`) và `crates/polym-core/src/netbird/status.rs` (struct theo `data-model.md` `NetbirdStatus.daemonStatus`, `NetbirdStatus.management.url`, `NetbirdStatus.management.connected`, `NetbirdStatus.management.error`, `NetbirdStatus.netbirdIp`, `NetbirdStatus.fqdn`, `NetbirdStatus.peers.connected`, `NetbirdStatus.peers.total`) để T015 xanh
- [X] T018 Implement `crates/polym-core/src/netbird/classify.rs` (`classify(up, status) -> Signal` theo `data-model.md` §Signal) để T016 xanh
- [X] T019 Implement `crates/polym-core/src/netbird/process.rs`: `ProcessNetbirdCli` dùng `tokio::process` theo `contracts/netbird-upstream.md` §2 (đường dẫn Windows/Linux, `CREATE_NO_WINDOW` trên Windows qua `creation_flags`, `status --json` timeout 5 s, `up --management-url` đọc stdout/stderr theo dòng, lấy URL `https://{domain}/…` đầu tiên làm `login_url`, giữ 4 KiB cuối output, `kill_on_drop`)

### Onboard client và state machine

- [X] T020 [P] Viết test `crates/polym-core/tests/onboard_client.rs` (wiremock) cho `GET /pending` theo `contracts/onboard-client.md` §`GET /pending`: mảng giữ thứ tự; `[]`; `idp` lạ → `other` (`data-model.md` `PendingAccount.idp`); dòng thiếu field bị bỏ qua; 503 → `UPSTREAM_UNAVAILABLE`; mất kết nối → `NO_NETWORK`; mã khác → `SERVER_ERROR`
- [X] T021 Implement `crates/polym-core/src/onboard.rs`: `OnboardClient::pending()` trả `Vec<PendingAccount>` theo `data-model.md` `PendingAccount.id`, `PendingAccount.name`, `PendingAccount.email`, `PendingAccount.idp`, `PendingAccount.registered_at_estimate`; reqwest rustls timeout 10 s; để T020 xanh
- [X] T022 Implement `crates/polym-core/src/flow/state.rs`: `AppState` và `Snapshot` theo `data-model.md` §AppState và `contracts/tauri-ipc.md` §`state-changed` (gồm `status_bar.tone`, `approve_menu`, `notice`, `login_url`, `email`, `connected`, `error`)
- [X] T023 Viết test `crates/polym-core/tests/supervisor.rs` với `NetbirdCli` giả, `OnboardClient` mock và `tokio::time::pause`: khởi động ra `NotInstalled`, `Welcome`, `Welcome{session_expired}`, `Connected`; khởi động với `NeedsLogin` + `management.error` chứa `pending approval` → `Pending`, chứa `user is blocked` → `Blocked`, không có chuỗi → `Welcome` và mock `/pending` không nhận request nào; mgmt URL sai → gọi `down` rồi `up`; `login_start` khi `up` đang chạy không tạo `up` thứ hai; `Pending`; `Blocked`; `Ambiguous` + `/pending` không rỗng → `Pending`, rỗng → `Welcome{login_incomplete}`, lỗi → `Error{ONBOARD_UNREACHABLE}` (Clarify Q2); quá 5 phút → `Error{LOGIN_TIMEOUT}`; tạo `Supervisor` mới với cùng trạng thái CLI ra đúng màn (edge case đóng launcher giữa chừng)
- [X] T024 Implement `crates/polym-core/src/flow/supervisor.rs`: một task tokio giữ `AppState`, nhận lệnh qua channel, phát `Snapshot` qua `tokio::sync::watch`; luồng khởi động, `login_start`, poll status 1,5 s, timeout 5 phút, chuyển trạng thái theo `data-model.md` §Chuyển trạng thái chính (trừ nhánh đăng ký và sau duyệt); để T023 xanh
- [X] T025 Implement `launcher/src-tauri/src/commands.rs` và nối vào `launcher/src-tauri/src/main.rs`: khởi tạo logging, plugin single-instance (focus cửa sổ cũ), opener, clipboard; tạo `Supervisor` với `ProcessNetbirdCli`; chuyển `watch` thành sự kiện `state-changed`; lệnh `app_ready`, `login_start`, `login_reopen_browser` (opener chỉ mở URL host == domain, không có URL thì chạy lại `up`), `retry`, `diagnostics_copy` theo `contracts/tauri-ipc.md` §Lệnh

### Frontend khung

- [X] T026 [P] Implement `launcher/src/lib/ipc.ts`: bọc `invoke`/`listen` có kiểu cho mọi lệnh và sự kiện trong `contracts/tauri-ipc.md`
- [X] T027 [P] Implement `launcher/src/lib/messages.ts`: bảng mã lỗi → câu, nút chính và hành động "Thử lại" đúng nguyên văn `contracts/ui-screens.md` §Câu lỗi theo mã; test `launcher/tests/messages.test.ts` kiểm đủ mọi mã trong `data-model.md` §LauncherError và mọi mã hiện cho người dùng đều có hành động "Thử lại" (constitution VIII, FR-040)
- [X] T028 [P] Implement `launcher/src/components/StatusBar.svelte` (4 tone, nút "Sửa giúp tôi" khi `error`) và `launcher/src/components/ErrorPanel.svelte` (câu, luôn có "Thử lại" và "Copy thông tin gửi admin", nút nào là nút chính theo `messages.ts`) theo `contracts/ui-screens.md`
- [X] T029 Implement `launcher/src/App.svelte` chọn màn theo `Snapshot.state`, và các màn `launcher/src/screens/Checking.svelte`, `NotInstalled.svelte`, `Welcome.svelte` (nút "Đăng nhập", nút phụ "Đăng ký bằng link mời", hai `notice`), `LoggingIn.svelte` ("Mở lại trình duyệt"), `Connecting.svelte`, `Blocked.svelte`, `Home.svelte` (panel tối thiểu: thanh trạng thái, menu "Trang chủ", thẻ tên máy và địa chỉ trong mạng từ `Snapshot.connected`) theo `contracts/ui-screens.md` §Màn; style chung `launcher/src/app.css` (nút ≥ 40 px, chữ ≥ 14 px, theme theo `prefers-color-scheme`)

**Checkpoint**: Launcher mở được, về đúng màn theo trạng thái NetBird thật, "Đăng nhập" chạy `up` và tới "Đã kết nối"; Google pending tới được trạng thái `Pending` (màn tạm)

---

## Phase 3: User Story 1 - Đăng ký bằng link mời (Priority: P1) 🎯 MVP

**Goal**: Người mới dán link/mã, xem thông tin lời mời, đặt mật khẩu đúng policy, tạo tài khoản và tự sang bước đăng nhập

**Independent Test**: Admin tạo lời mời; trên máy chưa có tài khoản dán link, kiểm thông tin, đặt mật khẩu hợp lệ, bấm tạo; tài khoản xuất hiện trong NetBird, launcher sang "Hãy đăng nhập… bằng email <email>…" và đăng nhập thành công (quickstart 3.2)

### Tests for User Story 1 ⚠️

- [X] T030 [P] [US1] Viết test `crates/polym-pwpolicy/tests/policy.rs` theo research R3: 7 và 8 ký tự; có/không chữ hoa (gồm `Ă`, `Đ`); chữ số chỉ `0`–`9`; khoảng trắng tính là ký tự đặc biệt; hai ô lệch; 128/129 ký tự; xuống dòng và tab → `no_control` sai; không cắt khoảng trắng; `ok()` chỉ khi đủ mọi điều kiện của `data-model.md` `PolicyReport.min_len`, `PolicyReport.upper`, `PolicyReport.digit`, `PolicyReport.special`, `PolicyReport.matches`, `PolicyReport.max_len`, `PolicyReport.no_control`
- [X] T031 [P] [US1] Viết test `crates/polym-core/tests/invite_input.rs` theo research R4: link đầy đủ; link có `&` thêm tham số; mã trần có khoảng trắng đầu/cuối; ký tự ẩn `U+200B`, `U+FEFF`, `U+00AD` và xuống dòng giữa chuỗi; host khác domain → `NOT_INVITE`; thiếu `token` → `NOT_INVITE`; sai tiền tố/độ dài/ký tự (`data-model.md` `InviteToken.value`) → `NOT_INVITE`; chữ hoa trong host
- [X] T032 [P] [US1] Viết test `crates/polym-core/tests/invite_client.rs` (wiremock) theo `contracts/netbird-upstream.md` §1: request không có header `Authorization`; GET 200 hợp lệ; `valid=false` và `expires_at` đã qua → `INVITE_EXPIRED` (`data-model.md` `Invite.valid`, `Invite.expires_at`); 422 `invalid invite token` và 404 → `INVITE_INVALID`; thông báo `expired`, `already exists`, `password` → đúng mã; 500 và thông báo lạ → `SERVER_ERROR`; timeout → `NO_NETWORK`; accept 200 `{"success":true}`
- [X] T033 [P] [US1] Bổ sung `crates/polym-core/tests/supervisor.rs`: `invite_accept` thành công → `Register(Done)` rồi sau 2 s tự chạy `up` và `LoggingIn` mang email; lệnh `invite_accept` thứ hai trong lúc lệnh đầu chưa xong trả `BUSY` và mock chỉ nhận một request; `EMAIL_TAKEN` giữ `Register`

### Implementation for User Story 1

- [X] T034 [US1] Implement `crates/polym-pwpolicy/src/lib.rs` (`evaluate`, `PolicyReport::ok`) với các field `data-model.md` `PolicyReport.min_len`, `PolicyReport.upper`, `PolicyReport.digit`, `PolicyReport.special`, `PolicyReport.matches`, `PolicyReport.max_len`, `PolicyReport.no_control` (research R3); để T030 xanh
- [X] T035 [US1] Chuyển `gateway/src/password.rs` `check_policy` sang dùng `polym_pwpolicy::evaluate(p, p)`, giữ nguyên thứ tự kiểm và câu `WEAK_PASSWORD` hiện có; thêm dependency trong `gateway/Cargo.toml`; `cargo test -p polym-gateway` phải còn xanh
- [X] T036 [P] [US1] Implement `crates/polym-core/src/invite/input.rs` (`parse_invite_input`) để T031 xanh
- [X] T037 [US1] Implement `crates/polym-core/src/invite/client.rs`: `lookup(token) -> Invite` theo `data-model.md` `Invite.email`, `Invite.name`, `Invite.invited_by`, `Invite.expires_at`, `Invite.valid`; `accept(token, Secret)`; bảng dịch lỗi theo thứ tự trong `contracts/netbird-upstream.md` §Dịch lỗi; timeout 15 s, không retry; log chỉ ghi `TokenRef` và kết quả (FR-042); để T032 xanh
- [X] T038 [US1] Mở rộng `crates/polym-core/src/flow/supervisor.rs`: trạng thái `Register(RegisterStep)` theo `data-model.md` §AppState (`Editing` → `Done`; bước con do frontend giữ), khoá chống gửi trùng, sau `Done` chờ 2 s rồi `login_start` và mang email sang `LoggingIn`; `EMAIL_TAKEN` có hành động chuyển về `Welcome`; để T033 xanh
- [X] T039 [US1] Thêm lệnh `register_open`, `register_cancel`, `invite_lookup`, `password_check`, `invite_accept` vào `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md` §Lệnh (`password_check` không log tham số; `invite_accept` nhận `input` và tự tách lại mã, đổi `password`/`confirm` thành `Secret` của `data-model.md` `PasswordDraft.password`, `PasswordDraft.confirm`)
- [X] T040 [P] [US1] Implement `launcher/src/lib/time.ts` hàm `formatLocal(iso)` ra `dd/MM/yyyy HH:mm` giờ địa phương cho `data-model.md` `Invite.expires_at`; test `launcher/tests/time.test.ts`
- [X] T041 [P] [US1] Implement `launcher/src/components/PolicyList.svelte`: hiện điều kiện theo `contracts/ui-screens.md` §Điều kiện mật khẩu (5 dòng luôn hiện, `max_len`/`no_control` chỉ khi sai, ✓ xanh / ○ xám)
- [X] T042 [US1] Implement `launcher/src/screens/Register.svelte`: bước nhập mã (ô dán, "Tiếp tục", "Quay lại", lỗi `NOT_INVITE` hiện ngay không gọi mạng), bước đặt mật khẩu (thông tin lời mời, hai ô `type="password"`, gọi `password_check` mỗi lần đổi, "Tạo tài khoản" chỉ bật khi `ok()` và không đang gửi), bước "Đã tạo tài khoản"; `INVITE_EXPIRED`/`INVITE_INVALID` ẩn ô mật khẩu; lỗi có "Thử lại" giữ nguyên mật khẩu; xoá giá trị ô khi rời màn (FR-007)
- [X] T043 [US1] Cập nhật `launcher/src/screens/LoggingIn.svelte`: khi snapshot mang email sau đăng ký, hiện "Hãy đăng nhập trong cửa sổ trình duyệt bằng email <email> và mật khẩu bạn vừa đặt" (US1 kịch bản 4)

**Checkpoint**: US1 chạy được với mock và với server thật (quickstart 3.2)

---

## Phase 4: User Story 2 - Tự duyệt tài khoản Google đang chờ (Priority: P1)

**Goal**: Launcher tự vào màn "Duyệt tài khoản" khi chờ duyệt; người dùng chọn thẻ của mình, xác nhận, và launcher tự kết nối lại

**Independent Test**: Đăng nhập Google bằng tài khoản mới; launcher tự vào màn duyệt, thẻ ở đầu; duyệt, xác nhận; kết nối thành công và tài khoản hết pending trên dashboard (quickstart 3.3)

### Tests for User Story 2 ⚠️

- [X] T044 [P] [US2] Bổ sung `crates/polym-core/tests/onboard_client.rs` cho `POST /approve` theo `contracts/onboard-client.md` §`POST /approve`: body `{"user_id"}`; 200; 409 `NOT_PENDING` → `APPROVE_NOT_PENDING`; 404 → `APPROVE_NOT_FOUND`; 503; lỗi mạng
- [X] T045 [P] [US2] Bổ sung `crates/polym-core/tests/supervisor.rs` theo research R9: duyệt `origin=auto` thành công → chạy lại `up`; `up` vẫn `Pending` → chờ 5 s rồi thử lại, hết 30 s → `Error{APPROVED_STILL_PENDING}`; `Pending` rồi `Connected` trong 30 s → `Connected`; `APPROVE_NOT_PENDING` xử lý như thành công; `APPROVE_NOT_FOUND` giữ `Pending`; "Đăng nhập lại" từ `Pending` chạy `up`
- [X] T046 [P] [US2] Viết `launcher/tests/time.test.ts` (bổ sung) và `launcher/tests/idp.test.ts`: `relativeVi(iso, now)` ra "tạo 3 phút trước", "tạo 2 giờ trước", "tạo vừa xong"; `idp` `google`/`local`/`other` → nhãn Google/Email/Khác (`data-model.md` `PendingAccount.idp`)

### Implementation for User Story 2

- [X] T047 [US2] Thêm `OnboardClient::approve(user_id)` vào `crates/polym-core/src/onboard.rs` (`data-model.md` `PendingAccount.id`) để T044 xanh
- [X] T048 [US2] Mở rộng `crates/polym-core/src/flow/supervisor.rs`: lệnh approve với `origin`, trường `approved_at` của `Pending`, vòng retry 5 s trong 30 s sau duyệt, nhánh `APPROVE_NOT_PENDING`/`APPROVE_NOT_FOUND` theo research R9; để T045 xanh
- [X] T049 [US2] Thêm lệnh `pending_list`, `pending_approve` vào `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md` §Lệnh; log bước tải danh sách và duyệt kèm kết quả (FR-042)
- [X] T050 [P] [US2] Implement `launcher/src/lib/time.ts` hàm `relativeVi` (dùng `Intl.RelativeTimeFormat("vi")`) cho `data-model.md` `PendingAccount.registered_at_estimate`, và `launcher/src/lib/idp.ts` (icon Lucide + nhãn) để T046 xanh
- [X] T051 [P] [US2] Implement `launcher/src/components/PendingCard.svelte` (tên hoặc email làm tiêu đề khi `name` rỗng, email đầy đủ, icon + nhãn nguồn, "tạo X phút trước", nút "Đây là tôi – Duyệt" có trạng thái khoá) và `launcher/src/components/ConfirmDialog.svelte` (câu "Duyệt tài khoản <email>? Chỉ bấm nếu đây đúng là bạn.", nút "Duyệt", "Huỷ") theo `contracts/ui-screens.md`
- [X] T052 [US2] Implement `launcher/src/screens/Pending.svelte` nhận prop `origin` (`auto`|`menu`): tải danh sách khi mở; nút "Làm mới"; tự làm mới 15 s và tính lại thời gian tương đối 30 s, huỷ timer khi rời màn; danh sách cuộn được, giữ thứ tự gateway; khoá mọi nút duyệt khi đang gửi; trạng thái trống với "Đăng nhập lại" (gọi `login_start`) và "Làm mới"; thông báo "Đã duyệt", "Tài khoản này đã được duyệt", `APPROVE_NOT_FOUND` rồi tự làm mới; lỗi dùng `ErrorPanel`
- [X] T053 [US2] Nối `Pending` (origin `auto`) vào `launcher/src/App.svelte` cho `Snapshot.state == "Pending"`, thanh trạng thái vàng "Chờ duyệt" (FR-041)

**Checkpoint**: US1 và US2 đều chạy độc lập; Google pending tự duyệt được trên server thật

---

## Phase 5: User Story 3 - Mở màn duyệt từ menu (Priority: P2)

**Goal**: Mục "Duyệt TK" trong panel, hiện theo cờ `approve_pending`; duyệt từ menu không ngắt kết nối

**Independent Test**: Không có file cấu hình → mục hiện; file có `approve_pending = false` → mục ẩn; duyệt từ menu khi đang kết nối → kết nối giữ nguyên (quickstart 3.5)

### Tests for User Story 3 ⚠️

- [X] T054 [P] [US3] Viết test `crates/polym-core/tests/features.rs` theo research R12: không đặt `POLYM_LAUNCHER_TOML` → `true`; file không tồn tại → `true`; file lỗi cú pháp → `true`; thiếu khoá → `true`; `approve_pending = false` → `false` (`data-model.md` `FeatureFlags.approve_pending`)
- [X] T055 [P] [US3] Bổ sung `crates/polym-core/tests/supervisor.rs`: `pending_approve` `origin=menu` khi `Connected` không gọi `up`/`down` và `AppState` giữ `Connected` (FR-029); `Snapshot.approve_menu` phản ánh `FeatureSource`

### Implementation for User Story 3

- [X] T056 [US3] Implement `crates/polym-core/src/features.rs`: trait `FeatureSource`, `FileFeatureSource` đọc đường dẫn từ `POLYM_LAUNCHER_TOML` và gọi `polym_toolcfg::parse`, trả `data-model.md` `FeatureFlags.approve_pending` (mặc định `true`); để T054 xanh
- [X] T057 [US3] Truyền `FeatureSource` vào `Supervisor` (`crates/polym-core/src/flow/supervisor.rs`) để điền `Snapshot.approve_menu`; nhánh `origin=menu` không đụng kết nối; khởi tạo `FileFeatureSource` trong `launcher/src-tauri/src/main.rs`; để T055 xanh
- [X] T058 [US3] Cập nhật `launcher/src/screens/Home.svelte`: menu trái thêm "Duyệt TK" (icon Lucide) khi `approve_menu`, mở `Pending.svelte` với `origin="menu"`; sau duyệt chỉ báo "Đã duyệt"

**Checkpoint**: Cả ba story chạy độc lập

---

## Phase 6: Polish & Cross-Cutting Concerns

- [X] T059 [P] Viết test `crates/polym-core/tests/redaction.rs` (SC-006): chạy luồng đăng ký (mock) với mật khẩu mẫu và mã mời mẫu, luồng duyệt, và một lỗi; ghi log qua subscriber vào file tạm; quét file log và `DiagnosticBundle` không chứa mật khẩu mẫu và không chứa mã mời đầy đủ
- [X] T060 [P] Rà `launcher/src` để mọi màn lỗi dùng `ErrorPanel` (FR-040) và mọi câu hiển thị khớp `contracts/ui-screens.md`; không còn chuỗi tiếng Anh hay lỗi thô
- [X] T061 Chạy `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`; sửa đến khi sạch
- [X] T062 Build bộ cài `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`, kiểm ≤ 15 MB, cài không UAC vào `%LOCALAPPDATA%`; đo RAM theo plan.md ghi chú nguyên tắc I (constitution 1.0.1: private working set của `polym-launcher.exe`, màn đã kết nối, sau 2 phút không thao tác; tổng kể cả WebView2 chỉ ghi lại) và đo lúc chạy nền sau khi đóng cửa sổ, bằng quickstart 4; ghi số đo vào PR. Cổng chặn: `polym-launcher.exe` > 80 MB thì không mở PR
- [X] T063 E2E trên server thật theo `quickstart.md` mục 3 (cần admin tạo lời mời và tài khoản Google test; chạy trên server thật vì constitution còn TODO(STAGING_SERVER), ghi rõ điều này trong PR): đo và ghi SC-001 (< 3 phút), SC-002 (< 2 phút), SC-005 (< 3 giây); lưu fixture thật `crates/polym-core/tests/fixtures/invite-0.84.0-*.json`, `up-0.84.1-pending.txt`, `status-0.84.1-pending.json`, `up-0.84.1-blocked.txt`; chỉnh `crates/polym-core/src/invite/client.rs` và `contracts/netbird-upstream.md` nếu mã lỗi thật khác; kiểm bộ ký tự mã mời (research R4)
- [ ] T064 Ghi kết quả E2E vào `docs/spikes.md` (đóng việc còn mở S1 và S3 cho feature 002), cập nhật `docs/design.md` 3.2 nếu chuỗi lỗi thật khác, cập nhật `docs/handoff.md` cho trạng thái mới
- [X] T065 Chế độ chạy nền (FR-036): `launcher/src-tauri/src/settings.rs` (`settings.json`, mặc định bật, file lỗi thì mặc định; test round-trip), lệnh `background_get`/`background_set` trong `commands.rs`, icon khay với "Mở Polym"/"Thoát" và giữ app khi đóng cửa sổ trong `main.rs` (feature `tray-icon`), công tắc trên `launcher/src/screens/Home.svelte`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: không phụ thuộc. T005 sau T004; T006, T007 sau T005
- **Foundational (Phase 2)**: sau Setup; chặn mọi story
- **US1 (Phase 3)**, **US2 (Phase 4)**, **US3 (Phase 5)**: sau Foundational; độc lập với nhau về logic. Đều sửa `supervisor.rs`, `commands.rs`, `tests/supervisor.rs` nên làm tuần tự nếu một người
- **US3** dùng `Pending.svelte` của US2 (T052)
- **Polish**: T059 sau US1, US2; T065 sau T061; T062 sau T065; T063 sau US1, US2, US3; T064 sau T063

### Within Each Phase

- Test viết trước và phải FAIL trước khi implement (T015/T016 trước T017/T018; T020 trước T021; T023 trước T024; T030–T033 trước T034–T038; T044–T046 trước T047–T050; T054–T055 trước T056–T057)
- Core (`polym-core`) trước lệnh Tauri; lệnh Tauri trước màn Svelte

### Parallel Opportunities

- Setup: T002, T003 song song; T007, T008 song song sau T006
- Foundational: T009–T016 song song; T020 song song với T017–T019; T026–T028 song song với phần core
- US1: T030, T031, T032, T033 song song; T036, T040, T041 song song
- US2: T044, T045, T046 song song; T050, T051 song song
- US3: T054, T055 song song

---

## Parallel Example: Foundational

```bash
Task: "Tạo fixture status-0.84.1-*.json và up-0.84.1-*-src.txt"
Task: "Viết test-first crates/polym-core/tests/status_parse.rs"
Task: "Viết test-first crates/polym-core/tests/classify.rs"
Task: "Implement crates/polym-core/src/secret.rs"
Task: "Implement crates/polym-core/src/error.rs"
Task: "Implement launcher/src/lib/messages.ts"
```

## Parallel Example: User Story 1

```bash
Task: "Viết crates/polym-pwpolicy/tests/policy.rs"
Task: "Viết crates/polym-core/tests/invite_input.rs"
Task: "Viết crates/polym-core/tests/invite_client.rs"
# sau khi test FAIL:
Task: "Implement crates/polym-core/src/invite/input.rs"
Task: "Implement launcher/src/components/PolicyList.svelte"
Task: "Implement launcher/src/lib/time.ts formatLocal"
```

## Parallel Example: User Story 2

```bash
Task: "Bổ sung test POST /approve trong crates/polym-core/tests/onboard_client.rs"
Task: "Viết launcher/tests/idp.test.ts và relativeVi test"
# sau khi test FAIL:
Task: "Implement launcher/src/lib/idp.ts và relativeVi"
Task: "Implement PendingCard.svelte và ConfirmDialog.svelte"
```

---

## Implementation Strategy

### MVP First (Foundational + US1 + US2)

1. Phase 1 + Phase 2 → launcher đăng nhập được và nhận diện chờ duyệt
2. Phase 3 (US1) → test với mock, rồi quickstart 3.2 trên server thật
3. Phase 4 (US2) → quickstart 3.3 với tài khoản Google mới
4. **STOP và VALIDATE**: người mới vào mạng không cần admin thao tác trên dashboard (SC-001, SC-002)

US1 và US2 cùng P1: thiếu một trong hai thì một nhóm người dùng vẫn bị kẹt, nên MVP gồm cả hai.

### Incremental Delivery

1. MVP → E2E (T063) để đóng S1, S3
2. US3 (menu, P2)
3. Polish: kích thước, RAM, CI xanh trên Windows và Fedora → mở PR

---

## Notes

- [P] = khác file, không phụ thuộc task chưa xong
- Commit sau mỗi nhóm task hoặc checkpoint; push nhánh `002-register-and-approve` để CI chạy
- Fixture dựng từ source (`*-src.txt`) phải được thay hoặc bổ sung bằng output thật ở T063
- Không ghi email thật vào fixture; ẩn dạng `a***@gmail.com`
