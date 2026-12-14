# Tasks: Đổi tên máy

**Input**: Design documents from `specs/007-rename-device/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Có. Plan yêu cầu test viết trước cho quy tắc tên, orchestration, client gateway và helper (hiến chương X,
SC-002, SC-003). Test task đứng trước task cài đặt tương ứng và phải fail trước khi cài.

**Organization**: Theo user story của spec (US1 P1 tên trong mạng, US2 P2 tên máy Windows, US3 P3 Fedora).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (file khác nhau, không phụ thuộc task chưa xong)
- **[Story]**: US1, US2, US3

## Path Conventions

Theo `plan.md` mục Project Structure: `crates/polym-names/`, `helper/`, `crates/polym-core/`, `launcher/src-tauri/`,
`launcher/src/`.

---

## Phase 1: Setup

- [X] T001 Tạo crate `crates/polym-names` (không dependency, `edition.workspace`, `version.workspace`) với `src/lib.rs` rỗng; thêm vào `members` của `Cargo.toml` gốc; thêm `polym-names = { path = "../polym-names" }` vào `crates/polym-core/Cargo.toml` và `launcher/src-tauri/Cargo.toml`
- [X] T002 [P] Tạo crate `helper/` (package `polym-helper`, bin `polym-helper`) với `src/main.rs` in usage và thoát 2; `build.rs` chỉ trên target MSVC Windows in `cargo:rustc-link-arg-bins=/MANIFEST:EMBED` và `cargo:rustc-link-arg-bins=/MANIFESTUAC:level='requireAdministrator' uiAccess='false'` (research R4); dependency `windows-sys` (cùng version workspace đang dùng) dưới `cfg(windows)` và `polym-names`; thêm vào `members`. Kiểm bằng `cargo build -p polym-helper` rồi `mt.exe -inputresource:<exe>;#1 -out:con` hoặc chạy thử: Windows phải hỏi UAC
- [X] T003 [P] Tạo khung `crates/polym-core/src/rename/mod.rs` và `pub mod rename;` trong `crates/polym-core/src/lib.rs`
- [X] T004 Thêm script `helper` vào `launcher/package.json`: `cargo build -p polym-helper --profile release-launcher` rồi chép `<target>/release-launcher/polym-helper.exe` sang `launcher/src-tauri/binaries/polym-helper-x86_64-pc-windows-msvc.exe` (đọc thư mục target bằng `cargo metadata --format-version 1 --no-deps`, vì máy dev dùng `target-dir` riêng); viết bằng một file `launcher/scripts/helper.mjs` chạy bằng node. Thêm `launcher/src-tauri/binaries/` vào `.gitignore` (research R10)
- [X] T005 Tạo `launcher/src-tauri/tauri.windows.conf.json` với `bundle.externalBin: ["binaries/polym-helper"]`, `build.beforeBuildCommand: "npm run helper && npm run build"`, `build.beforeDevCommand: "npm run helper && npm run dev"`. Kiểm hai điểm của research R10 và ghi kết quả vào `research.md` R10: (a) `cargo build -p polym-launcher` có báo lỗi khi thiếu file trong `binaries/` không; (b) sau `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher` và cài, file nằm ở `%LOCALAPPDATA%\Polym\polym-helper.exe`
- [X] T006 Sửa `.github/workflows/launcher.yml`: job Windows chạy `npm --prefix launcher run helper` trước `cargo clippy`; thêm `-p polym-names -p polym-helper` vào `cargo clippy` và `cargo test` của job Windows, `-p polym-names` vào `cargo test` của job Fedora; nếu T005(a) cho thấy build launcher trên Windows cần file helper ở mọi nơi, ghi vào `docs/handoff.md` mục 6

---

## Phase 2: Foundational (chặn mọi user story)

- [X] T007 Viết test trong `crates/polym-names/tests/rules.rs` theo bảng test của `contracts/rename-core.md` mục `polym-names` (data-model.md `NameKind`, `NameReport.ok`, `NameReport.rules`, `NameReport.suggestion`), gồm test mọi `suggestion` trong bảng tự qua `check` cùng loại, và `sync_name`; chạy thấy fail
- [X] T008 Cài `NameKind`, `Rule`, `RuleResult`, `NameReport`, `check`, `suggest`, `sync_name` trong `crates/polym-names/src/lib.rs` (research R3: bảng bỏ dấu tĩnh có `đ`/`Đ`, khoảng trắng và `_` thành `-`, gộp `--`, cắt `-` hai đầu, cắt theo `MaxLen` của loại; derive `Serialize` không cần serde → trả struct thường, launcher tự chuyển ở T012) cho T007 xanh; quy tắc `Network` phải khớp `normalize_name` trong `gateway/src/private/peer_name.rs` (thêm test so vài chuỗi với bảng của test `name_rule` ở đó)
- [X] T009 [P] Thêm 6 mã `NameTaken` (`NAME_TAKEN`), `RenameCancelled`, `RenameElevationBlocked`, `RenameDomainJoined`, `RenameFailed`, `RenameHelperMissing` vào `crates/polym-core/src/error.rs`, cập nhật `ALL` (57 → 63) và mọi test đếm mã; thêm câu tiếng Việt theo bảng lỗi của `contracts/ui-screens.md` vào `launcher/src/lib/messages.ts` (kèm cờ có/không "Thử lại" theo bảng)
- [X] T010 [P] Thêm `peer_name` vào `WireMe` (`crates/polym-core/src/private.rs`) và `AccountInfo` (`crates/polym-core/src/recovery.rs`, `#[serde(default)]`) theo data-model.md `AccountInfo.peer_name`; sửa `AccountInfo::new` và chỗ gọi, fixture `/me` trong test hiện có; thêm test đọc `settings.json` cũ không có `peer_name`; thêm trường vào `AccountInfo` trong `launcher/src/lib/ipc.ts`
- [X] T011 [P] Thêm `rename_line(kind, name, code, win32)` vào `crates/polym-core/src/diag.rs` (research R11) cùng test trong file test diag hiện có; và hàm log `rename::log_attempt(kind, old, new, result, win32)` ghi một dòng `info` dạng `rename kind=… old=… new=… result=… win32=…` trong `crates/polym-core/src/rename/mod.rs` (FR-032)
- [X] T012 Thêm lệnh `rename_check(kind, name)` trong `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md` (chọn `Windows`/`Linux` theo `cfg`, `current` lấy từ view lưu trong state ở T018/T026; trước đó dùng `None`), chuyển `NameReport` sang JSON như `PolicyReport`; đăng ký trong `launcher/src-tauri/src/main.rs`; kiểu `NameReport` trong `launcher/src/lib/ipc.ts`
- [X] T013 Tạo `launcher/src/screens/Rename.svelte` (khung hai thẻ, chưa có hành động) và mục điều hướng "Đổi tên" (icon `PenLine`) trong `launcher/src/screens/Home.svelte`, ẩn khi `features.rename_desktop = false` (FR-030, `contracts/ui-screens.md` mục Điều hướng); component hiển thị điều kiện tên dùng lại kiểu của `launcher/src/components/PolicyList.svelte` (tách component chung `RuleList.svelte` nếu `PolicyList` gắn chặt với mật khẩu)

**Checkpoint**: quy tắc tên xanh, màn "Đổi tên" mở được và ẩn theo cờ.

---

## Phase 3: User Story 1 - Đổi tên trong mạng (Priority: P1) 🎯 MVP

**Goal**: đổi tên peer của chính máy qua gateway, không UAC, có hiệu lực ngay.

**Independent Test**: quickstart kịch bản 1–5: đổi tên, dashboard và danh bạ máy khác thấy tên mới ≤ 1 phút, không UAC.

### Tests (viết trước)

- [X] T014 [P] [US1] Viết `crates/polym-core/tests/private_rename.rs` (wiremock, theo mẫu test private hiện có): `PUT /peer-name` body `{name}`; 200 `{ok, name}` → `Ok(name)`; 409 `NAME_TAKEN` → `LauncherError::NameTaken`; 400 → `RenameFailed`; 503 → `UpstreamUnavailable`; lỗi log không chứa URL (`contracts/rename-core.md`)
- [X] T015 [P] [US1] Viết `crates/polym-core/tests/rename.rs` phần `rename_network` theo bảng test của `contracts/rename-core.md` (4 dòng đầu); thêm `rename_peer` vào fake `Private` trong `crates/polym-core/tests/support/` (ghi lại tên đã nhận, trả kết quả cấu hình được)

### Implementation

- [X] T016 [US1] Thêm `async fn rename_peer(&self, name: &str) -> Result<String, LauncherError>` vào trait `Private` và cài cho `PrivateClient` trong `crates/polym-core/src/private.rs` (`PUT /peer-name`, ánh xạ mã như T014, `without_url()`); cập nhật mọi impl `Private` khác (fake hiện có) cho T014 xanh
- [X] T017 [US1] Cài `rename_network` trong `crates/polym-core/src/rename/mod.rs` theo `contracts/rename-core.md` (kiểm `polym_names::check(Network, name, current)` trước, không gọi gateway nếu sai; gọi `log_attempt`) cho phần US1 của T015 xanh
- [X] T018 [US1] Thêm `RenameView` (phần `network`) vào `crates/polym-core/src/rename/mod.rs` (data-model.md `RenameView.network.current`, `RenameView.network.blocked`, `RenameView.network.unsynced`) và lệnh `rename_view`, `rename_network` trong `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md`: `rename_view` gọi `/me` mới khi Connected, `blocked = NotConnected` khi không; `rename_network` thành công thì gửi `Command::AccountLoaded` với `peer_name` mới và xoá `unsynced`; khoá dùng chung chặn hai lệnh rename chạy cùng lúc (`BUSY`); lệnh trả `RenameFailed` khi cờ `rename_desktop` tắt; đăng ký trong `main.rs`; kiểu trong `launcher/src/lib/ipc.ts`
- [X] T019 [US1] Cài thẻ "Tên trong mạng" trong `launcher/src/screens/Rename.svelte` theo `contracts/ui-screens.md`: tên hiện tại, ô nhập gọi `rename_check("network")` mỗi lần gõ, gợi ý + "Dùng tên này", nút "Lưu" khoá khi `!ok` hoặc đang gửi, thông báo thành công, thẻ mờ khi `NotConnected`, dải `unsynced` + "Thử lại", lỗi qua `ErrorPanel` (truyền `rename` vào `diagnostics_copy`)
- [X] T020 [P] [US1] Viết `launcher/tests/rename.test.ts` (vitest): mỗi mã lỗi mới có câu tiếng Việt và cờ "Thử lại" đúng bảng `contracts/ui-screens.md`
- [X] T021 [US1] Nhận `rename: { kind, name, code, win32 }` trong `diagnostics_copy` (`launcher/src-tauri/src/commands.rs`) và nối `rename_line` vào gói admin
- [x] T022 [US1] E2E quickstart kịch bản 1–5 trên bản release; ghi số giây thanh trạng thái đổi tên (research R2). Nếu > 10 s: thêm `Command::PeerRenamed(String)` vào `crates/polym-core/src/flow/supervisor.rs` giữ tên ghi đè cho `ConnectedInfo.name` tới khi `short_name()` khớp hoặc 2 phút, test bằng harness hiện có, gửi lệnh từ `rename_network`

**Checkpoint**: US1 dùng được độc lập (MVP).

---

## Phase 4: User Story 2 - Đổi tên máy Windows (Priority: P2)

**Goal**: đổi tên Windows bằng `polym-helper.exe` với đúng một UAC, hỏi khởi động lại, đồng bộ tên trong mạng.

**Independent Test**: quickstart kịch bản 6–12: đổi thành `KETOAN-TEST`, một UAC, tên mạng thành `ketoan-test`, sau
khởi động lại Windows mang tên mới; huỷ UAC không đổi gì.

### Tests (viết trước)

- [X] T023 [P] [US2] Thêm phần `rename_host` vào `crates/polym-core/tests/rename.rs` theo bảng test của `contracts/rename-core.md` (7 dòng còn lại, data-model.md `HostRenameOutcome.name`, `HostRenameOutcome.needs_restart`, `HostRenameOutcome.network`); thêm `FakeHostOs` vào `crates/polym-core/tests/support/` (platform, current, pending, domain_joined, kết quả `rename` cấu hình được, đếm số lần gọi `rename`)
- [X] T024 [P] [US2] Viết unit test trong `helper/src/main.rs` (`#[cfg(test)]`) cho hàm thuần `parse_args` và `exit_code` theo bảng mã thoát của `contracts/helper-cli.md`: lệnh lạ/thiếu/thừa tham số → 2, tên sai → 3, domain → 4, lỗi Win32 `n` → `1000 + n`

### Implementation

- [X] T025 [US2] Cài `polym-helper` trong `helper/src/main.rs` theo `contracts/helper-cli.md` và research R4: `parse_args`, kiểm `polym_names::check(Windows, name, None)`, `NetGetJoinInformation` (+ `NetApiBufferFree`) → `NetSetupDomainName` thì thoát 4, `SetComputerNameExW(ComputerNamePhysicalDnsHostname)`; không ghi file, không đọc stdin; cho T024 xanh; trên non-Windows `main` chỉ thoát 2
- [X] T026 [US2] Thêm `Platform`, trait `HostOs`, phần `host` của `RenameView` (data-model.md `RenameView.host.platform`, `RenameView.host.current`, `RenameView.host.pending`, `RenameView.host.blocked`), `HostRenameOutcome` và `rename_host` vào `crates/polym-core/src/rename/mod.rs` theo `contracts/rename-core.md` và research R8 (domain → `RenameDomainJoined` không gọi `rename`; lỗi `rename` không gọi gateway; chỉ đồng bộ khi `connected`, gửi `sync_name`; gọi `log_attempt` cho cả hai bước) cho T023 xanh
- [X] T027 [US2] Tạo `launcher/src-tauri/src/rename_win.rs`: `WinHostOs` cài `HostOs` theo research R5–R7: `current` bằng `GetComputerNameExW(ComputerNamePhysicalDnsHostname)`; `pending` so `NV Hostname` với `Hostname` ở `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters`; `domain_joined` bằng `NetGetJoinInformation`; `rename` tìm `polym-helper.exe` cạnh `current_exe()` (thiếu → `RenameHelperMissing`), `ShellExecuteExW` verb `runas` với `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI`, `SW_HIDE`, chờ trong `spawn_blocking`, ánh xạ 1223 → `RenameCancelled`, lỗi khác → `RenameElevationBlocked`, mã thoát theo `contracts/helper-cli.md` (giữ mã Win32 để đưa vào `rename_line`); `restart` chạy `shutdown.exe /r /t 0 /d p:2:4` với `CREATE_NO_WINDOW`. Bật feature `windows-sys` còn thiếu trong `launcher/src-tauri/Cargo.toml`. Thêm test `#[ignore]` đọc `current`/`pending`/`domain_joined` (không đổi tên)
- [X] T028 [US2] Thêm lệnh `rename_host`, `rename_restart` vào `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md`; `rename_view` điền phần `host`; `rename_host` đặt `unsynced` khi `network = Failed`, cập nhật `AccountInfo.peer_name` khi `Synced`; dùng chung khoá `BUSY` và chặn theo cờ như T018; đăng ký trong `main.rs`, khởi tạo `WinHostOs` dưới `cfg(windows)`; kiểu trong `launcher/src/lib/ipc.ts`
- [X] T029 [US2] Cài thẻ "Tên máy Windows" trong `launcher/src/screens/Rename.svelte` theo `contracts/ui-screens.md`: icon `ShieldCheck`, câu cảnh báo, tên hiện tại, dòng tên đang chờ, ô nhập + `rename_check("host")`, nút "Đổi tên máy" có trạng thái chờ UAC, thẻ mờ khi `DomainJoined`, sau thành công hai `ConfirmDialog` (hỏi khởi động lại, rồi xác nhận lưu file) gọi `rename_restart`, hiện kết quả đồng bộ tên trong mạng
- [ ] T030 [US2] E2E quickstart kịch bản 6–12 (cần người dùng bấm UAC và cho khởi động lại máy); ghi hành vi R8 (NetBird có đổi tên peer theo hostname sau khởi động lại không) vào `docs/spikes.md`

**Checkpoint**: US1 và US2 chạy độc lập trên Windows.

---

## Phase 5: User Story 3 - Đổi tên máy trên Fedora (Priority: P3)

**Goal**: đổi hostname Fedora qua polkit, có hiệu lực ngay, đồng bộ tên trong mạng.

**Independent Test**: quickstart kịch bản 16 trên máy Fedora.

- [X] T031 [US3] Tạo `launcher/src-tauri/src/rename_linux.rs`: `LinuxHostOs` cài `HostOs` theo research R9: `current` đọc `/proc/sys/kernel/hostname` (trim), `pending` → `None`, `domain_joined` → `false`, `rename` chạy `pkexec hostnamectl set-hostname <name>` bằng `tokio::process::Command` (argv riêng, không shell), ánh xạ 126 → `RenameCancelled`, 127 hoặc `NotFound` → `RenameElevationBlocked`, khác 0 → `RenameFailed`; `restart` không dùng (trả `RenameFailed`). Khởi tạo dưới `cfg(target_os = "linux")` trong `main.rs`; thêm unit test cho hàm ánh xạ mã thoát
- [X] T032 [US3] Trong `launcher/src/screens/Rename.svelte`: khi `host.platform = Linux` đổi tiêu đề thành "Tên máy", bỏ câu khởi động lại và icon khiên, thành công thì báo "Đã đổi tên máy" không hỏi khởi động lại (`contracts/ui-screens.md`)
- [ ] T033 [US3] E2E quickstart kịch bản 16 nếu có máy Fedora; không có thì ghi "chưa kiểm" vào `docs/spikes.md` mục "E2E của 007" và chỉ dựa vào build RPM của CI

---

## Phase 6: Polish & Cross-Cutting

- [X] T034 [P] Sửa `docs/design.md` 3.10 (helper gọi `SetComputerNameExW` thay `Rename-Computer`; tên chờ đọc từ `NV Hostname`) và D2 (helper hiện chỉ có `rename-computer`; 006 bỏ `firewall-p2p`, `install-netbird` chưa làm)
- [ ] T035 E2E quickstart kịch bản 13–15 (cờ tắt, gói admin, log), đo bộ cài và RAM theo quickstart mục 4, ghi mọi kết quả vào `docs/spikes.md` mục "E2E của 007"; trả tên máy và tên trong mạng về như cũ (quickstart mục 5)
- [X] T036 `cargo fmt --all -- --check`, `cargo clippy -p polym-names -p polym-helper -p polym-pwpolicy -p polym-core -p polym-launcher --all-targets -- -D warnings`, `cargo test -p polym-names -p polym-helper -p polym-core` (chạy nền, log ra scratchpad), `npm --prefix launcher run check`, `npm --prefix launcher test`; sửa đến khi xanh
- [ ] T037 Cập nhật `docs/handoff.md` (trạng thái 007, bước `npm run helper` trước khi build launcher trên Windows, việc còn lại); đánh dấu task; hỏi người dùng trước khi mở PR `007-rename-device` → `master`

---

## Dependencies & Execution Order

- Setup (T001–T006) → Foundational (T007–T013) → US1 (T014–T022) → US2 (T023–T030) → US3 (T031–T033) → Polish.
- T002 phải xong trước T004/T005 (cần crate helper). T005 trước T006 (CI dựa vào kết quả kiểm R10).
- T007 trước T008 (test-first). T008 trước T012, T017, T025, T026.
- US1: T014, T015 trước T016, T017; T016 → T017 → T018 → T019; T021 sau T018.
- US2 cần `Private::rename_peer` (T016) và `rename_network` view (T018) của US1. T023 trước T026; T024 trước T025;
  T025 trước T027 (E2E cần helper thật); T026 → T027 → T028 → T029 → T030.
- US3 cần T026 (trait `HostOs`, `rename_host`) và T028 (lệnh); độc lập với T027.

## Parallel Opportunities

- Setup: T002 và T003 song song sau T001.
- Foundational: T009, T010, T011 song song (file khác nhau) trong lúc làm T007/T008.
- US1: T014, T015, T020 song song.
- US2: T023, T024 song song; T025 (helper) song song với T026 (core).
- Polish: T034 song song với E2E.

### Ví dụ US1

```text
T014 private_rename.rs (wiremock)  ┐
T015 rename.rs phần network        ├─ song song
T020 rename.test.ts                ┘
→ T016 rename_peer → T017 rename_network → T018 lệnh IPC → T019 UI → T022 E2E
```

### Ví dụ US2

```text
T023 rename.rs phần host  ┐     T024 test helper
                          │            ↓
T026 rename_host (core) ←─┘     T025 helper main
          └────────→ T027 rename_win.rs ←──┘ → T028 lệnh → T029 UI → T030 E2E
```

## Implementation Strategy

1. **MVP = US1**: Setup + Foundational + Phase 3. Giải quyết "không nhận ra máy ai", không cần helper hay UAC; phát
   hành được riêng (helper đã nằm trong bộ cài nhưng chưa được gọi).
2. **US2**: helper và đồng bộ tên; cần người dùng bấm UAC và khởi động lại máy dev khi E2E.
3. **US3**: Fedora, phần nhỏ dựa trên trait có sẵn.
4. Commit sau mỗi task hoặc nhóm task nhỏ; push nhánh khi cần CI.
