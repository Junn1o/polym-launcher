# Tasks: Launcher tự cập nhật

**Input**: Design documents from `specs/008-launcher-self-update/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Bắt buộc. Plan áp dụng test-first (hiến chương X) cho manifest, quyết định cập nhật, chữ ký và tải tiếp, vì
gói cài lên mọi máy. Test UI bằng vitest cho câu chữ.

**Organization**: Theo user story của spec. US1, US2, US3 cùng P1; US1 là MVP (cập nhật tuỳ chọn trọn vẹn trên
Windows). Kiểm chữ ký (cốt lõi của US3) nằm ở Foundational vì US1 không được cài gói chưa kiểm.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (file khác, không phụ thuộc task chưa xong)
- **[Story]**: US1–US3 theo spec.md

## Path Conventions

- Core: `crates/polym-core/src/update/`, test ở `crates/polym-core/tests/`
- Tauri: `launcher/src-tauri/src/`
- UI: `launcher/src/`, test ở `launcher/tests/`
- Script: `scripts/`

---

## Phase 1: Setup

**Purpose**: dependency, khung module, khoá

- [X] T001 Thêm `semver = "1"` và `minisign-verify = "0.2"` vào `crates/polym-core/Cargo.toml`; thêm `tauri-plugin-updater = { version = "2", default-features = false, features = ["rustls-tls"] }` dưới `[target.'cfg(windows)'.dependencies]` trong `launcher/src-tauri/Cargo.toml` (R1, R13); `cargo tree -p polym-launcher -i zip` không còn `zip`
- [X] T002 [P] Tạo khung `crates/polym-core/src/update/{mod.rs,manifest.rs,verify.rs,download.rs,worker.rs}` và `pub mod update;` trong `crates/polym-core/src/lib.rs`
- [X] T003 [P] Sinh cặp khoá **chỉ cho test** bằng `npm --prefix launcher run tauri signer generate -- -w <scratchpad>\test.key` (không mật khẩu), ký một file mẫu 1 KiB bằng `tauri signer sign`; commit `crates/polym-core/tests/fixtures/update/{test.pub,sample.bin,sample.bin.sig}` và ghi trong `README` của thư mục rằng khoá riêng test đã huỷ (R6)
- [X] T004 Nhờ người dùng sinh khoá thật có mật khẩu (`-w $HOME\.polym\updater.key`) và gửi khoá công khai; đặt vào `plugins.updater.pubkey` trong `launcher/src-tauri/tauri.conf.json` cùng `endpoints: ["http://100.89.253.110:7000/release"]`, `windows.installMode: "passive"`; giữ `bundle.createUpdaterArtifacts` không bật (R11).

---

## Phase 2: Foundational (chặn mọi user story)

**Purpose**: manifest, quyết định, chữ ký, nguồn tải, lỗi, cài đặt

### Tests (viết trước, phải fail)

- [X] T005 [P] Viết `crates/polym-core/tests/update_manifest.rs` theo mục Test của `contracts/update-manifest.md`: parse manifest ví dụ, thiếu trường bắt buộc, semver sai, tiền tố `v`, `signature` rỗng, `url` không tuyệt đối, tên file chứa `..`, trường lạ bỏ qua, `build` rồi `parse` cho lại cùng giá trị (data-model.md `Manifest.version`, `Manifest.min_supported`, `Manifest.notes`, `Manifest.platforms["windows-x86_64"]`, `Manifest.fedora`)
- [X] T006 [P] Viết `crates/polym-core/tests/update_decide.rs` theo bảng ca `decide` trong `contracts/update-core.md` (9 dòng), gồm `Target::Windows` và `Target::Fedora` (data-model.md `Decision`)
- [X] T007 [P] Viết `crates/polym-core/tests/update_verify.rs` theo bảng ca `verify` trong `contracts/update-core.md` với fixture T003; thêm test đọc `launcher/src-tauri/tauri.conf.json` và so `plugins.updater.pubkey` với `UPDATE_PUBKEY`

### Implementation

- [X] T008 Cài `Manifest`, `ManifestError`, `parse`, `build` trong `crates/polym-core/src/update/manifest.rs` (data-model.md `Manifest.*`; kiểm tên file bằng quy tắc của `valid_file_name` trong `gateway/src/private/release.rs`, chép logic sang core, không thêm phụ thuộc vào gateway) cho T005 xanh
- [X] T009 Cài `Target`, `Decision`, `decide` trong `crates/polym-core/src/update/manifest.rs` theo research R3 (log cảnh báo khi `min_supported > version` và khi `current < min_supported` nhưng `version <= current`) cho T006 xanh
- [X] T010 Cài `verify` và `UPDATE_PUBKEY` trong `crates/polym-core/src/update/verify.rs` bằng `minisign-verify` (base64 → văn bản minisign → `PublicKey::decode`/`Signature::decode`), không panic với đầu vào hỏng, cho T007 xanh
- [X] T011 [P] Thêm 5 mã `UPDATE_DOWNLOAD` (retryable), `UPDATE_DISK_FULL { needed }`, `UPDATE_SIGNATURE`, `UPDATE_INSTALL`, `UPDATE_REQUIRED` vào `crates/polym-core/src/error.rs` (cập nhật `ALL`), câu tiếng Việt theo bảng "Mã lỗi mới" ở data-model.md; cập nhật `launcher/src/lib/messages.ts` và kiểu ở `launcher/src/lib/ipc.ts`
- [X] T012 Định nghĩa trong `crates/polym-core/src/update/mod.rs`: `UpdateView` (data-model.md `UpdateView.current`, `.phase`, `.available`, `.progress`, `.error`, `.fedora_url`, `.just_updated`, `.checked_at`), trait `UpdateSource`, `UpdateOs`, `Installer`, `UpdateConfig`, `UpdateDeps` theo `contracts/update-core.md`
- [X] T013 Cài `UpdateSource` cho `PrivateClient` trong `crates/polym-core/src/private.rs`: `GET /release`, `HEAD` lấy `Content-Length`, `GET` với `Range: bytes=<from>-` phân biệt 206 / 200 / 416, timeout 30 s cho manifest, lỗi qua `without_url()`; test wiremock trong `crates/polym-core/tests/private_release.rs`
- [X] T014 [P] Thêm `FakeUpdateSource` (manifest tuỳ chỉnh, gói trong bộ nhớ, ngắt sau n byte, trả 200 thay 206, ghi lại `from`), `FakeUpdateOs` (dung lượng trống đặt được), `FakeInstaller` (ghi lại lời gọi) vào `crates/polym-core/tests/support/update.rs`
- [X] T015 [P] Thêm khoá `updated_from: Option<String>` vào `launcher/src-tauri/src/settings.rs` (data-model.md `settings.json.updated_from`) kèm test đọc/ghi như các khoá hiện có

**Checkpoint**: core parse, quyết định và kiểm chữ ký đúng; chưa có task, chưa có UI.

---

## Phase 3: User Story 1 - Cập nhật khi có bản mới (Priority: P1) 🎯 MVP

**Goal**: máy Windows thấy bản tuỳ chọn, tải nền, bấm "Cập nhật ngay" thì cài không UAC và tự mở lại ở bản mới.

**Independent Test**: quickstart.md kịch bản 1–5.

### Tests (viết trước, phải fail)

- [X] T016 [P] [US1] Viết `crates/polym-core/tests/update_worker.rs` phần lịch: chưa `Connected` không gọi `manifest`; `Connected` lần đầu gọi đúng một lần; hết `period` kiểm lại; lỗi mạng thử lại sau `retry`; lỗi lần tự động không đổi `phase` sang `error`; `check_now` trả lỗi rõ khi manifest hỏng (research R4)
- [X] T017 [P] [US1] Viết phần tải trong `crates/polym-core/tests/update_worker.rs`: `Optional` tải nền tới `ready`; ngắt rồi kiểm lại thì tải tiếp với `from` > 0; nguồn trả 200 thì ghi lại từ đầu; thư mục phiên bản cũ bị xoá khi tải bản mới; `install` khi chưa `ready` chờ tải xong; `FakeInstaller` nhận đúng đường dẫn và phiên bản (research R5)
- [X] T018 [P] [US1] Viết `launcher/tests/update.test.ts`: câu "Có bản mới <x>", "Đã cập nhật lên <x>", "Bạn đang dùng bản mới nhất (<x>)", "Không có ghi chú" khi ghi chú rỗng, định dạng "<n> MB / <m> MB"

### Implementation

- [X] T019 [US1] Cài tải tiếp trong `crates/polym-core/src/update/download.rs`: `updates\<version>\<file_name>.part`, `rename` khi đủ byte, `verify` ngay sau khi đủ, dọn thư mục phiên bản khác lúc khởi động và khi bắt đầu tải bản mới (data-model.md "Gói đã tải"; research R5)
- [X] T020 [US1] Cài task trong `crates/polym-core/src/update/worker.rs`: theo dõi `watch::Receiver<Snapshot>`, lịch R4, gọi `decide`, tải nền khi `Optional`/`Required` trên `Target::Windows`, cập nhật `UpdateView` (tối đa 4 lần/giây khi tải), `UpdateHandle::{view, check_now, install, required}`; log mỗi lần kiểm/tải/kiểm chữ ký/cài (FR-041) cho T016, T017 xanh
- [X] T021 [US1] Cài `Installer` trong `launcher/src-tauri/src/update_win.rs` mới: `app.updater_builder().endpoints([<private_base>/release]).timeout(30 s).build()?.check()`, đối chiếu `update.version` với bản đã tải, đọc bytes gói, `update.install(bytes)`; lỗi trước khi thoát → `UPDATE_INSTALL` (research R1, R7)
- [X] T022 [US1] Cài `UpdateOs` trong `launcher/src-tauri/src/update_win.rs` bằng `GetDiskFreeSpaceExW` (dùng lại hàm của `transfer_win.rs` nếu có, không chép)
- [X] T023 [US1] Trong `launcher/src-tauri/src/main.rs`: đăng ký `tauri_plugin_updater::Builder::new().build()` chỉ trên Windows; spawn task update với `current = app.package_info().version`, `dir = %LOCALAPPDATA%\Polym\updates`; lúc khởi động so `updated_from` với bản đang chạy để đặt `just_updated` rồi xoá khoá (research R7)
- [X] T024 [US1] Thêm lệnh `update_get`, `update_check`, `update_install`, `update_seen` và forward sự kiện `update-changed` trong `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md`; `update_install` ghi `updated_from` và đóng gọn task gửi file trước khi gọi `UpdateHandle::install`
- [X] T025 [P] [US1] Tạo `launcher/src/lib/update.svelte.ts` (store `UpdateView`, nghe `update-changed`) và thêm kiểu/lệnh vào `launcher/src/lib/ipc.ts`
- [X] T026 [P] [US1] Tạo `launcher/src/components/UpdateDialog.svelte` theo `contracts/ui-screens.md` mục "Hộp thoại Có bản mới": ghi chú cuộn được, "Cập nhật ngay" / "Để sau", thanh tiến trình khi đang tải, lỗi qua `ErrorPanel`
- [X] T027 [US1] Trong `launcher/src/App.svelte`: hiện `UpdateDialog` khi lần kiểm lúc mở hoặc nút kiểm thấy `available.required = false`; "Để sau" ẩn tới lần mở sau; toast trong app "Đã cập nhật lên <x>" một lần rồi `update_seen` (FR-010, FR-011, FR-034)
- [X] T028 [P] [US1] Sửa `launcher/src/components/StatusBar.svelte`: số phiên bản nhỏ `v<x>` luôn hiện; nút "Có bản mới" mở hộp thoại khi có bản tuỳ chọn (FR-011, FR-042)
- [X] T029 [US1] Thêm khối "Phiên bản <x>" + nút "Kiểm tra cập nhật" vào màn Tài khoản trong `launcher/src/screens/Home.svelte` theo `contracts/ui-screens.md` mục "Màn Tài khoản" (US1 #6)
- [X] T030 [US1] Kiểm tra định kỳ thấy bản tuỳ chọn: toast hệ thống "Có bản mới <x>" một lần cho mỗi phiên bản, không popup (FR-012), trong `launcher/src-tauri/src/main.rs` theo dõi `UpdateView` như toast tool ẩn của 005

**Checkpoint**: US1 chạy được với manifest và gói đặt tay; chưa khoá, chưa có script phát hành.

---

## Phase 4: User Story 2 - Cập nhật bắt buộc (Priority: P1)

**Goal**: máy dưới `min_supported` chỉ thấy màn khoá, không chạy công cụ hay gửi file được, cập nhật xong dùng lại.

**Independent Test**: quickstart.md kịch bản 6–7.

### Tests (viết trước, phải fail)

- [X] T031 [P] [US2] Thêm vào `crates/polym-core/tests/update_worker.rs`: `Required` đặt `required() = true` và `available.required = true`; khởi động lại khi chưa `Connected` thì `required() = false` (research R8)
- [X] T032 [P] [US2] Thêm test chặn lệnh: khi `required()` thì `ReceiveSettings` của task gửi file trả tắt (listener dừng) trong `crates/polym-core/tests/transfer_settings.rs` hoặc test tương đương hiện có của 006

### Implementation

- [X] T033 [US2] Chặn `tool_run`, `transfer_send`, `transfer_send_inbox`, `transfer_resume`, `inbox_save` bằng `UPDATE_REQUIRED` khi `UpdateHandle::required()` trong `launcher/src-tauri/src/commands.rs`; "Nhận file" coi như tắt qua `ReceiveSettings` (không đổi `settings.json`) cho T032 xanh
- [X] T034 [US2] Thêm lệnh `update_blockers` trong `launcher/src-tauri/src/commands.rs`: lần gửi/nhận đang chạy từ `TransferHandle`, công cụ console đang chạy từ `RunRegistry` (research R9)
- [X] T035 [P] [US2] Tạo `launcher/src/screens/UpdateRequired.svelte` theo `contracts/ui-screens.md` mục "Màn Cần cập nhật": phiên bản hiện tại → mới, ghi chú, một nút "Cập nhật", lỗi qua `ErrorPanel` với "Thử lại" và "Copy thông tin gửi admin", màn vẫn khoá (FR-020, FR-021)
- [X] T036 [US2] Trong `launcher/src/App.svelte`: `available.required` thì chỉ vẽ `UpdateRequired` (ẩn điều hướng, mọi trạng thái kết nối), StatusBar vàng "Cần cập nhật" (US2 #2)
- [X] T037 [US2] Trước khi gọi `update_install` (cả hộp thoại và màn khoá): gọi `update_blockers`, không rỗng thì `ConfirmDialog` liệt kê, "Vẫn cập nhật" / "Huỷ" (FR-033), trong `launcher/src/lib/update.svelte.ts` dùng chung
- [X] T038 [US2] `diagnostics_copy` nhận ngữ cảnh `update`: dòng `Cập nhật: <bản hiện tại> → <bản đích> — Mã: <mã>` trong `crates/polym-core/src/diag.rs` (`update_line`) và `launcher/src-tauri/src/commands.rs`; test trong `crates/polym-core/tests/redaction.rs` (FR-040)

**Checkpoint**: màn khoá và chặn lệnh kiểm được bằng test; E2E kịch bản 6–7.

---

## Phase 5: User Story 3 - Từ chối gói không đáng tin (Priority: P1)

**Goal**: gói sai chữ ký, tải hỏng hay manifest hỏng không bao giờ được cài và không khoá nhầm người dùng.

**Independent Test**: quickstart.md kịch bản 8–10.

### Tests (viết trước, phải fail)

- [X] T039 [P] [US3] Thêm vào `crates/polym-core/tests/update_worker.rs`: chữ ký sai → xoá thư mục, `UPDATE_SIGNATURE`, không tải lại cùng phiên bản trong phiên; thiếu chỗ trống → `UPDATE_DISK_FULL { needed }` và không tạo `.part`; manifest không có gói cho target → `NoPackage`, không khoá kể cả dưới `min_supported`; Fedora: `fedora_url` có, không gọi `fetch`

### Implementation

- [X] T040 [US3] Hoàn thiện nhánh lỗi trong `crates/polym-core/src/update/download.rs` và `worker.rs`: kiểm dung lượng (kích thước + 50 MiB) trước khi tải, xoá gói sai chữ ký, nhớ phiên bản bị từ chối trong phiên, `NoPackage` chỉ log (FR-002, FR-031, research R5) cho T039 xanh
- [X] T041 [US3] Fedora: `Target::Fedora` không tải; lệnh `update_open_download` mở `fedora_url` bằng `tauri-plugin-opener` trong `launcher/src-tauri/src/commands.rs`; `UpdateDialog` và `UpdateRequired` đổi nút thành "Tải bản mới" kèm "Cài xong hãy mở lại Polym" (FR-050, research R10)

**Checkpoint**: mọi đường lỗi có test; Fedora chỉ thông báo.

---

## Phase 6: Phát hành và cài đặt (cross-cutting, cần cho E2E)

**Purpose**: script phát hành, hook NSIS, xác minh các điểm "chưa xác minh" của research

- [X] T042 Sửa `launcher/src-tauri/windows/hooks.nsh`: `NSIS_HOOK_PREUNINSTALL` bỏ qua `--cleanup-drives` khi đang cập nhật (biến `$UpdateMode` của template NSIS Tauri; tra template trong `@tauri-apps/cli` đã cài hoặc repo `tauri-apps/tauri` đúng version để lấy tên biến) (research R7)
- [X] T043 Tạo `crates/polym-core/examples/release_manifest.rs`: tham số `--version --min --notes <file> --exe <path> --sig <path> [--rpm-name <tên>] [--base http://100.89.253.110:7000/release]`, gọi `verify(UPDATE_PUBKEY, sig, exe)`, `build`, `parse` lại, in JSON; lỗi → mã thoát khác 0 (contracts/release-script.md bước 4)
- [X] T044 Tạo `scripts/release.ps1` theo `contracts/release-script.md` (7 bước, `-DryRun`, mật khẩu chỉ trong biến môi trường của tiến trình và xoá trong `finally`, giữ `manifest.<thời điểm>.json` trên server, manifest chép sau cùng qua tên tạm + `mv`); chạy thử `-DryRun` với khoá test
- [X] T045 Test tích hợp (Windows, `#[ignore]`, `launcher/src-tauri/src/update_win.rs`): server HTTP cục bộ phục vụ manifest có trường `fedora`; `updater_builder().endpoints(...).check()` nhận đúng `version` và `signature` (xác minh R2 "plugin bỏ qua trường lạ"); nếu fail thì làm fallback `manifest-tauri.json` (script sinh thêm file, `Installer` trỏ endpoint `/release/manifest-tauri.json`) — Thay bằng đọc mã nguồn plugin 2.14.1 (không có `deny_unknown_fields`); không cần fallback.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T046 [P] Cập nhật `docs/design.md` mục 3.11 (manifest thật, tải nền 6 giờ, Fedora chỉ thông báo, script phát hành) và mục bảng màn (bỏ màn Cài đặt, "Kiểm tra cập nhật" ở Tài khoản)
- [X] T047 Kiểm cục bộ: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (chạy nền, log ra scratchpad), `npm --prefix launcher run check`, `npm --prefix launcher test`; đảm bảo `UPDATE_PUBKEY` là khoá thật (T004)
- [ ] T048 E2E theo `specs/008-launcher-self-update/quickstart.md` mục 2–4 (12 kịch bản): xác minh relaunch sau cài (`/R`, research R7; fallback `installer_args(["/R"])`), ổ và credential còn sau cập nhật (hook T042), không UAC, thời gian < 2 phút; đo bộ cài và RAM
- [ ] T049 Ghi kết quả vào `docs/spikes.md` mục "E2E của 008", cập nhật `docs/handoff.md`, đánh dấu task; hỏi người dùng trước khi mở PR `008-launcher-self-update` → `master`

---

## Dependencies & Execution Order

### Phase Dependencies

- Setup (T001–T004) → Foundational (T005–T015) → US1 (T016–T030).
- US2 (T031–T038) và US3 (T039–T041) cần task của US1 (T020 worker, T024 lệnh, T025 store); hai story này độc lập
  với nhau.
- Phát hành (T042–T045) chỉ cần Foundational; làm song song với US2/US3.
- Polish (T046–T049) sau tất cả. T048 cần khoá thật (T004) và script (T044).

### Within Each User Story

- Test viết trước và fail, rồi mới cài.
- Core (`polym-core`) trước Tauri (`src-tauri`), Tauri trước UI.
- Mỗi task xong thì commit.

### Parallel Opportunities

- T002, T003 song song sau T001.
- T005, T006, T007 song song; T011, T014, T015 song song với T008–T010.
- Trong US1: T016, T017, T018 song song; T025, T026, T028 song song sau T024.
- US2 và US3 song song sau US1; T042–T045 song song với cả hai.

---

## Parallel Example: User Story 1

```text
Task: "T016 update_worker.rs phần lịch"
Task: "T017 update_worker.rs phần tải"      # cùng file với T016: viết nối tiếp nếu một người làm
Task: "T018 launcher/tests/update.test.ts"
Sau T024:
Task: "T025 lib/update.svelte.ts"
Task: "T026 components/UpdateDialog.svelte"
Task: "T028 components/StatusBar.svelte"
```

## Parallel Example: User Story 2 + Phát hành

```text
Task: "T035 screens/UpdateRequired.svelte"
Task: "T042 windows/hooks.nsh"
Task: "T043 examples/release_manifest.rs"
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Setup + Foundational (manifest, quyết định, chữ ký có test).
2. US1: tải nền, cài qua plugin, hộp thoại, màn Tài khoản.
3. Dừng, kiểm bằng manifest và gói đặt tay trên server (quickstart kịch bản 1–5).

### Incremental Delivery

1. MVP (US1) → 2. US2 màn khoá → 3. US3 đường lỗi + Fedora → 4. Script phát hành → 5. E2E và PR.

### Ghi chú

- Bản đầu tiên có 008 phải cài tay trên mỗi máy (0.1.0 không có updater).
- Khoá riêng thật không bao giờ vào repo, log, scratchpad hay chat; chỉ khoá công khai được commit.
- Chưa xác minh (research): plugin bỏ qua trường `fedora` (T045), plugin truyền `/R` (T048), biến `$UpdateMode`
  trong hook (T042, T048).
