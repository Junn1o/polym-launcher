---

description: "Task list for 004-network-drives"
---

# Tasks: Ổ mạng tự động

**Input**: Design documents from `specs/004-network-drives/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Có. Constitution X và plan yêu cầu test-first cho client `smb_credential`, reconcile, bảng lỗi Win32,
worker và dọn khi gỡ. SC-004, SC-006 kiểm bằng bộ test. Test trong từng phase viết trước và phải FAIL trước khi
implement.

**Organization**: Tasks gom theo user story của spec.md (US1, US2 là P1; US3, US4 là P2). Kiểu dữ liệu, trait
`DriveOs`/`DriveConfig`, client gateway, mã lỗi và fake nằm ở Foundational. Dọn khi gỡ cài đặt (FR-018) không
thuộc story nào, nằm ở Polish.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (khác file, không phụ thuộc task chưa xong)
- **[Story]**: US1–US4 theo spec.md
- Đường dẫn theo plan.md: `crates/polym-core/`, `launcher/src-tauri/`, `launcher/src/`

---

## Phase 1: Setup

**Purpose**: Dependency Win32 và khung module

- [X] T001 Thêm `windows-sys` vào `[target.'cfg(windows)'.dependencies]` của `launcher/src-tauri/Cargo.toml` với đúng các feature ở plan.md (Technical Context), dùng version đã có trong `Cargo.lock` để không kéo bản thứ hai; build `cargo build -p polym-launcher` xanh
- [X] T002 Tạo khung `crates/polym-core/src/drives/{mod.rs,reconcile.rs,errors.rs,worker.rs,cleanup.rs}` (rỗng, `pub mod drives` trong `crates/polym-core/src/lib.rs`) và `launcher/src-tauri/src/drives_win.rs` (`#[cfg(windows)] mod drives_win` trong `main.rs`)

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Kiểu dữ liệu, trait, client gateway, mã lỗi, fake. Chặn mọi user story.

### Tests (viết trước, phải FAIL)

- [X] T003 [P] Thêm test `smb_credential` vào `crates/polym-core/tests/private_client.rs` (wiremock): 200 đầy đủ → `SmbCredential` đúng `host`, `ip`, `user`, mật khẩu chỉ đọc qua `expose()`; `ip` sai định dạng hoặc thiếu trường → `SERVER_ERROR`; 403 `UNKNOWN_PEER` và lỗi mạng đi qua `error_from` như `me` (contracts/drive-os.md "Gateway")
- [X] T004 [P] Viết `crates/polym-core/tests/drive_errors.rs`: mỗi mã Win32 trong bảng research.md R8 ra đúng mã launcher; mã lạ → `SMB_OTHER`; mã gốc giữ nguyên trong lỗi trả về
- [X] T005 [P] Thêm 9 mã mới vào `launcher/tests/messages.test.ts`: mỗi mã có câu đúng contracts/ui-screens.md "Câu lỗi", `{L}` được thay bằng ký tự ổ, không câu nào chứa mã số thô (SC-004)

### Implementation

- [X] T006 Thêm 9 mã `SMB_UNREACHABLE`, `SMB_AUTH`, `DRIVE_LETTER_TAKEN`, `SMB_CONFLICT`, `DRIVE_IN_USE`, `SMB_DENIED`, `SMB_SECURITY`, `SMB_OTHER`, `DRIVE_ELEVATED` vào `crates/polym-core/src/error.rs` (`code()` và serialize như các mã hiện có); thêm cùng 9 mã vào kiểu `ErrorCode` của `launcher/src/lib/ipc.ts` và 9 câu vào `launcher/src/lib/messages.ts` theo contracts/ui-screens.md "Câu lỗi" (cùng task để `npm run check` không đỏ vì `ERRORS` phủ mọi mã); test messages ở trên xanh
- [X] T007 Định nghĩa trong `crates/polym-core/src/drives/mod.rs` theo data-model.md: `DriveKind` (bảng share/ký tự mặc định/quyền/nhãn), `LetterState`, `DriveStatus` (`DriveStatus.state`, `DriveStatus.error` với `code` và `win32`), `DrivesSnapshot`, `Letters` (ràng buộc `DriveSettings.letters`: `D`–`Z`, ba chữ khác nhau, hỏng thì về mặc định), trait `DriveOs` và `DriveConfig` đúng contracts/drive-os.md
- [X] T008 Thêm `SmbCredential` (`SmbCredential.ip` là `Ipv4Addr`, `SmbCredential.password` là `Secret` — data-model.md) và `Private::smb_credential` vào `crates/polym-core/src/private.rs`; cài cho `PrivateClient` theo contracts/drive-os.md; T003 xanh
- [X] T009 Cài `drives::errors::from_win32(code: u32) -> LauncherError` (kèm mã gốc) trong `crates/polym-core/src/drives/errors.rs` theo research.md R8; T004 xanh
- [X] T010 [P] Thêm vào `crates/polym-core/tests/support/mod.rs`: `FakePrivate::smb_credential` (cấu hình được kết quả theo từng lần gọi, đếm số lần gọi), `FakeDriveOs` (bảng ký tự trong bộ nhớ, mã lỗi cấu hình theo lần gọi, ghi lại thứ tự lời gọi — contracts/drive-os.md), `FakeConfig`
- [X] T011 [P] Thêm `drives.letters` và `drives.server_ip` vào `launcher/src-tauri/src/settings.rs` (data-model.md `DriveSettings.letters`, `DriveSettings.server_ip`; file cũ không có khoá `drives` vẫn đọc được) và cài `DriveConfig` cho `Settings`; thêm unit test đọc file thiếu/hỏng khoá

**Checkpoint**: core có kiểu, trait, client, mã lỗi; `cargo test --workspace` xanh.

---

## Phase 3: User Story 1 - Ổ mạng tự có sau khi kết nối (Priority: P1) 🎯 MVP

**Goal**: Lần đầu vào `Connected`, launcher lấy credential, lưu vào Credential Manager, gắn P:, R:, T: theo IP, có nhãn, đưa IP vào vùng Intranet, không UAC.

**Independent Test**: quickstart.md §2 bước 1–3, 6 và §3.

### Tests (viết trước, phải FAIL)

- [X] T012 [P] [US1] Viết `crates/polym-core/tests/drives_reconcile.rs` phần gắn lần đầu: ba ký tự `Free` → ba `Map` đúng đích `\\<ip>\polym-*`; ký tự đã gắn đúng đích và `available` → `Keep`
- [X] T013 [P] [US1] Viết `crates/polym-core/tests/drives_worker.rs` phần lần đầu (tokio time pause, fake): snapshot chuyển sang `Connected` → gọi `smb_credential` một lần, `save_credential(ip, "polym", pw)`, `set_zone(ip)`, ba `map` với mật khẩu, ba `set_label`, `set_server_ip(ip)`; `DrivesSnapshot` đi `waiting` → `connecting` → `connected` cho cả ba; `is_elevated()` true → không gọi `map`, cả ba ổ lỗi `DRIVE_ELEVATED`
- [X] T014 [P] [US1] Viết test `#[ignore]` trong `launcher/src-tauri/src/drives_win.rs`: khi đang kết nối, gắn một ký tự trống tới `\\100.89.253.110\polym-tool` bằng credential đã lưu, `letter_state` trả `Network { available: true }`, gỡ, `letter_state` trả `Free`; ghi rồi xoá khoá `ZoneMap\Ranges\Polym-selftest`

### Implementation

- [X] T015 [US1] Cài phần gắn lần đầu của `drives::reconcile::plan(letters, ip, states) -> Vec<Action>` trong `crates/polym-core/src/drives/reconcile.rs` (data-model.md "Action"); T012 xanh
- [X] T016 [US1] Cài `drives::spawn` và `Worker` trong `crates/polym-core/src/drives/worker.rs` theo research.md R3, R7, R9 và contracts/drive-os.md: theo dõi `watch::Receiver<Snapshot>`, chạy khi vào `Connected`, lời gọi `DriveOs` qua `spawn_blocking`, phát `DrivesSnapshot` (data-model.md `DriveStatus.state`); log mỗi lần kiểm/gắn/gỡ với kết quả và mã Win32 (FR-032), không log mật khẩu; T013 xanh
- [X] T017 [US1] Cài `WinDriveOs` trong `launcher/src-tauri/src/drives_win.rs` theo contracts/drive-os.md và research.md R1, R2, R4, R5, R9: `is_elevated`, `letter_state` (truy cập gốc ổ timeout 5 s), `free_letters`, `map`, `unmap`, `save_credential`, `delete_credential`, `set_zone`/`clear_zone`, `set_label`/`clear_label`; chuỗi UTF-16 và buffer mật khẩu được xoá sau khi gọi; T014 xanh trên máy dev
- [X] T018 [US1] Nối trong `launcher/src-tauri/src/main.rs` và `commands.rs`: trên Windows tạo `WinDriveOs` + `Settings` làm `DriveConfig`, gọi `drives::spawn` với receiver snapshot của supervisor, forward sự kiện `drives-changed` và phát một lần ở `app_ready` (contracts/tauri-ipc.md); trên Fedora không spawn, `app_ready` phát `null` (FR-040)
- [X] T019 [US1] Thêm kiểu `DrivesSnapshot` và lắng nghe `drives-changed` vào `launcher/src/lib/ipc.ts`; phần ổ trên `launcher/src/components/StatusBar.svelte` theo contracts/ui-screens.md "Thanh trạng thái" (US1.5); ẩn khi snapshot `null`

**Checkpoint**: MVP — quickstart.md §2 bước 1–3 và §3 chạy được trên máy dev.

---

## Phase 4: User Story 2 - Tự sửa ổ mỗi lần mở (Priority: P1)

**Goal**: Mỗi lần vào `Connected` chỉ sửa ổ mất/ngắt/sai đích; đổi mật khẩu thì lấy lại một lần; chưa kết nối thì chờ.

**Independent Test**: quickstart.md §2 bước 4–5 và §4.

### Tests (viết trước, phải FAIL)

- [X] T020 [P] [US2] Mở rộng `crates/polym-core/tests/drives_reconcile.rs`: ổ do launcher gắn (`\\<server_ip cũ hoặc mới>\polym-*`) sai đích hoặc `available = false` → `Remap`; ký tự `Local` hoặc ổ mạng tới đích khác → `Taken`, không bao giờ `Remap`; ổ Polym gắn tay ở ký tự khác không xuất hiện trong kết quả (FR-016); IP đổi → `Remap` cả ba
- [X] T021 [P] [US2] Mở rộng `crates/polym-core/tests/drives_worker.rs`: (a) `map` trả 1326 → gọi `smb_credential` lần hai, ghi credential, thử lại đúng một lần; lần hai vẫn 1326 → `SMB_AUTH` (FR-003); (b) `smb_credential` lỗi → vẫn `map` với mật khẩu `None`, chỉ báo lỗi nếu `map` lỗi; (c) `map` trả 53 → thử lại sau 2, 4, 8, 16 s rồi `SMB_UNREACHABLE` (FR-017); (d) snapshot rời `Connected` → mọi ổ `waiting`, không gọi `DriveOs` (FR-015); (e) mọi ổ đã đúng → không `map`/`unmap` (US2.5); (f) IP đổi → `clear_label` IP cũ, `set_zone` IP mới, `save_credential` IP mới, `delete_credential` IP cũ

### Implementation

- [X] T022 [US2] Hoàn thiện `crates/polym-core/src/drives/reconcile.rs` cho `Remap`, `Taken`, IP đổi theo research.md R6 (dùng `DriveSettings.server_ip` — data-model.md — để nhận ổ do launcher gắn); T020 xanh
- [X] T023 [US2] Hoàn thiện `crates/polym-core/src/drives/worker.rs`: lấy lại credential một lần khi `SMB_AUTH`, thử lại có backoff khi `SMB_UNREACHABLE`, trạng thái `waiting`, xử lý IP đổi; `unmap` không ép, `DRIVE_IN_USE` giữ ổ cũ và báo lỗi (FR-023); T021 xanh

**Checkpoint**: quickstart.md §2 bước 4–5 và §4 chạy được.

---

## Phase 5: User Story 3 - Màn "Ổ mạng" để xem và xử lý (Priority: P2)

**Goal**: Mục "Ổ mạng" trên thanh điều hướng: thẻ từng ổ, Mở, Kết nối lại (một/tất cả), Đổi ký tự ổ; thẻ ở Trang chủ.

**Independent Test**: spec US3 Independent Test; quickstart.md §5 dòng USB.

### Tests (viết trước, phải FAIL)

- [X] T024 [P] [US3] Mở rộng `crates/polym-core/tests/drives_worker.rs` cho `DrivesHandle`: `reconnect(Some(kind))` chỉ đụng ổ đó; `reconnect(None)` như vào `Connected`; `change_letter` tới ký tự không trống → `DRIVE_LETTER_TAKEN`, không gỡ gì; tới ký tự trống → `unmap` cũ, `map` mới, `set_letter` được gọi; `unmap` trả 2401 → `DRIVE_IN_USE`, ký tự cũ giữ, `set_letter` không gọi; lệnh tới khi `busy` được xếp hàng

### Implementation

- [X] T025 [US3] Cài `DrivesHandle` (`reconnect`, `change_letter`, `open`) trong `crates/polym-core/src/drives/worker.rs` theo contracts/drive-os.md; T024 xanh
- [X] T026 [US3] Thêm lệnh `drives_reconnect`, `drives_free_letters`, `drives_change_letter`, `drives_open` vào `launcher/src-tauri/src/commands.rs` và `invoke_handler` trong `main.rs` theo contracts/tauri-ipc.md; `drives_open` dùng `tauri-plugin-opener`; thêm hàm gọi tương ứng vào `launcher/src/lib/ipc.ts`
- [X] T027 [P] [US3] Tạo `launcher/src/components/DriveCard.svelte` theo contracts/ui-screens.md "Màn Ổ mạng" (ký tự, tên, quyền, trạng thái, nút Mở/Kết nối lại/Đổi ký tự ổ, danh sách ký tự trống)
- [X] T028 [US3] Tạo `launcher/src/screens/Drives.svelte` (tiêu đề, "Kết nối lại tất cả", ba `DriveCard`); "Kết nối lại tất cả" là nút `primary` duy nhất của màn (hiến chương VIII); thêm mục "Ổ mạng" (icon `HardDrive`) giữa Trang chủ và Tài khoản và thẻ "Ổ mạng" ở Trang chủ trong `launcher/src/screens/Home.svelte`; ẩn cả hai khi snapshot `null`

**Checkpoint**: spec US3 Independent Test đạt.

---

## Phase 6: User Story 4 - Thông báo lỗi dễ hiểu (Priority: P2)

**Goal**: Mỗi nhóm lỗi có câu tiếng Việt, "Thử lại", "Copy thông tin gửi admin" có mã Windows, nút phụ theo lỗi.

**Independent Test**: quickstart.md §5.

### Tests (viết trước, phải FAIL)

- [X] T029 [P] [US4] Mở rộng test `DiagnosticBundle` trong `crates/polym-core/tests/redaction.rs` (nơi đang có test của `DiagnosticBundle`): có dòng ổ thì render `Ổ: T: (polym-tool) — Máy chủ: <ip> — Mã Windows: <n>`; không có thì giữ nguyên định dạng cũ
- [X] T030 [P] [US4] Mở rộng `crates/polym-core/tests/drives_worker.rs` cho `clear_conflict`: gọi `unmap_server(ip)` rồi kết nối lại cả ba; `map` trả 1219 → ổ lỗi `SMB_CONFLICT`

### Implementation

- [X] T031 [US4] Thêm dòng ổ vào `DiagnosticBundle` trong `crates/polym-core/src/diag.rs`; `diagnostics_copy` trong `launcher/src-tauri/src/commands.rs` nhận `drive` theo contracts/tauri-ipc.md; T029 xanh
- [X] T032 [US4] Cài `DrivesHandle::clear_conflict` trong `crates/polym-core/src/drives/worker.rs`, `WinDriveOs::unmap_server` (research.md R8, `WNetOpenEnumW`) trong `launcher/src-tauri/src/drives_win.rs`, lệnh `drives_clear_conflict` trong `commands.rs`; T030 xanh
- [X] T033 [US4] Hiện `ErrorPanel` trong `launcher/src/components/DriveCard.svelte` cho ổ `error`: câu lỗi, "Thử lại", "Copy thông tin gửi admin" (với `drive`), nút phụ "Đổi ký tự ổ" (`DRIVE_LETTER_TAKEN`) và "Gỡ kết nối cũ và thử lại" (`SMB_CONFLICT`)

**Checkpoint**: quickstart.md §5 đạt.

---

## Phase 7: Polish & Cross-Cutting Concerns

- [X] T034 [P] Viết `crates/polym-core/tests/drives_cleanup.rs` (test-first, FR-018): chỉ `unmap` ký tự trong `DriveSettings.letters` (data-model.md) đang trỏ tới `\\<server_ip>\polym-*`; ổ khác không đụng; xoá credential, zone, ba nhãn; mọi lỗi bị nuốt, hàm vẫn chạy hết; `server_ip` trống → không gọi gì
- [X] T035 Cài `drives::cleanup` trong `crates/polym-core/src/drives/cleanup.rs` (T034 xanh); xử lý `--cleanup-drives` đầu `main()` trong `launcher/src-tauri/src/main.rs`, trước plugin single-instance, không mở cửa sổ, thoát mã 0 (research.md R10)
- [X] T036 Tạo `launcher/src-tauri/windows/hooks.nsh` với `NSIS_HOOK_PREUNINSTALL` chạy `ExecWait '"$INSTDIR\polym-launcher.exe" --cleanup-drives'`; khai báo ở `bundle.windows.nsis.installerHooks` trong `launcher/src-tauri/tauri.conf.json`; kiểm tên macro và khoá cấu hình với tài liệu Tauri 2 đang dùng
- [X] T037 [P] Mở rộng `crates/polym-core/tests/redaction.rs` (SC-006): chạy worker với mật khẩu Samba mẫu dễ nhận qua các nhánh gắn, lỗi 1326, lấy lại; quét log, `DrivesSnapshot` serialize, `DiagnosticBundle` không chứa mật khẩu; `SmbCredential` không lộ mật khẩu qua `Debug`
- [X] T038 Cập nhật `docs/design.md` 3.7 theo research.md (Win32 thay `net use`/`cmdkey`, credential domain theo IP, `ZoneMap\Ranges\Polym`, nhãn `MountPoints2`, không có màn Cài đặt, Fedora ẩn)
- [X] T039 Chạy quickstart.md §1 và §8 (fmt, clippy `-D warnings`, test, `npm run check`, `npm test`, kích thước bộ cài, RAM `polym-launcher.exe` ở màn Ổ mạng ≤ 80 MB); ghi số vào mô tả PR và `docs/handoff.md`
- [ ] T040 E2E trên server thật theo quickstart.md §2–§7 (constitution TODO(STAGING_SERVER), ghi rõ trong PR); `smb-rotate` nhờ admin chạy; không sửa gì trên server
- [ ] T041 Ghi kết quả E2E vào `docs/spikes.md` (R4 vùng Intranet theo IP, R5 nhãn, R8 mã nhóm bảo mật nếu thử được; bỏ "chưa xác minh" ở research.md cho mục đã thử, hoặc ghi fallback đã áp); cập nhật `docs/handoff.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: không phụ thuộc
- **Foundational (Phase 2)**: sau Setup; chặn mọi user story
- **US1 (Phase 3)**: sau Foundational
- **US2 (Phase 4)**: sau US1 (mở rộng cùng `reconcile.rs`, `worker.rs`)
- **US3 (Phase 5)**: sau US1 (cần `Worker`, sự kiện `drives-changed`); không cần US2
- **US4 (Phase 6)**: sau US3 (`DriveCard`, `DrivesHandle`); T029, T031 làm được ngay sau Foundational
- **Polish (Phase 7)**: T034–T036 sau US1 (`WinDriveOs`, settings); T039 sau mọi story; T040 sau T039; T041 sau T040

### Within Each Phase

- Test viết trước và FAIL, rồi mới implement
- `crates/polym-core` trước `launcher/src-tauri` trước `launcher/src`
- Commit sau mỗi task hoặc nhóm task nhỏ

### Parallel Opportunities

- Phase 2: T003, T004, T005 song song; T010, T011 song song sau T007, T008
- Phase 3: T012, T013, T014 song song
- Phase 4: T020, T021 song song
- Phase 5: T027 song song với T025, T026
- Phase 6: T029, T030 song song
- Phase 7: T034, T037 song song

---

## Parallel Example: Phase 3

```text
Task: "drives_reconcile.rs phần gắn lần đầu (T012)"
Task: "drives_worker.rs phần lần đầu (T013)"
Task: "test #[ignore] trong drives_win.rs (T014)"
```

---

## Implementation Strategy

### MVP

1. Setup + Foundational
2. US1: ba ổ tự có sau khi kết nối
3. Dừng, chạy quickstart.md §2 bước 1–3 và §3 trên máy dev (vùng Intranet là rủi ro lớn nhất, kiểm sớm)

### Incremental Delivery

1. MVP như trên
2. US2: tự sửa, đổi mật khẩu
3. US3: màn Ổ mạng
4. US4: câu lỗi, gỡ kết nối cũ
5. Polish: dọn khi gỡ, quét secret, đo, E2E → hỏi chủ dự án trước khi mở PR

---

## Notes

- Mật khẩu Samba luôn là `Secret`; không `Debug`, không log, không argv, không file ngoài Credential Manager
- Không bao giờ ép gỡ ổ; không đụng ổ, credential, khoá zone không do launcher thêm
- Không sửa gateway hay server; lỗi hợp đồng thì ghi lại và hỏi
- `reqwest` lỗi: `e.without_url()` trước khi log

## Phase 8: Bổ sung sau E2E

- [X] T042 [US2] Tạm gỡ ổ của launcher sau 10 giây mất mạng (FR-015a): test trong `crates/polym-core/tests/drives_worker.rs`, hẹn giờ và `drop_ours` trong `crates/polym-core/src/drives/worker.rs`, `OFFLINE_GRACE` trong `launcher/src-tauri/src/main.rs`
