---

description: "Task list for 003-password-self-service"
---

# Tasks: Tự đổi và đặt lại mật khẩu

**Input**: Design documents from `specs/003-password-self-service/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Có. Handoff 002 yêu cầu test-first cho client gateway, sinh `device_id` và nhánh supervisor mới (002 đã
lệch constitution X ở supervisor). SC-003, SC-004 kiểm bằng bộ test. Test trong từng phase viết trước và phải
FAIL trước khi implement.

**Organization**: Tasks gom theo user story của spec.md. US2 (đăng ký khoá) làm trước US1 vì US1 cần khoá có
thật trên máy; cả hai P1. Client gateway, kho khoá, mã lỗi và trạng thái mới nằm ở Foundational.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (khác file, không phụ thuộc task chưa xong)
- **[Story]**: US1–US4 theo spec.md
- Đường dẫn theo plan.md: `crates/polym-core/`, `launcher/src-tauri/`, `launcher/src/`

---

## Phase 1: Setup

**Purpose**: Chốt crate kho bí mật (research R2 còn "chưa xác minh") và cấu hình build

- [X] T001 Thêm `keyring = { version = "4.2", default-features = false, features = ["windows-native-keyring-store", "zbus-secret-service-keyring-store"] }` vào `launcher/src-tauri/Cargo.toml`; viết test `#[ignore]` trong `launcher/src-tauri/src/keystore.rs` ghi/đọc/xoá một mục target `Polym/recovery-selftest`; chạy trên Windows (`cargo test -p polym-launcher -- --ignored`) và trong container `fedora:41` có GNOME Keyring; chốt cách chọn store mặc định của API 4.x và ghi kết quả vào `specs/003-password-self-service/research.md` R2 (bỏ "chưa xác minh" nếu đã thử). Nếu một store không build được trên target kia thì gắn feature theo `[target.'cfg(...)'.dependencies]`
- [X] T002 Thêm `uuid = { version = "1", features = ["v4"] }` vào `crates/polym-core/Cargo.toml`; thêm `private_base` vào `Site` trong `crates/polym-core/src/site.rs` đọc `option_env!("POLYM_PRIVATE_BASE")`, mặc định `http://100.89.253.110:7000`, kèm comment `shortcut:` theo research R1; `Site::with_bases` nhận thêm private base cho test
- [X] T003 Build bộ cài NSIS (`npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`) sau T001, T002; ghi kích thước so với 3,98 MiB vào `specs/003-password-self-service/research.md` R2

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Mã lỗi, kho khoá, client gateway, trạng thái mới, fake cho test

**⚠️ CRITICAL**: Không làm user story trước khi phase này xong

### Tests (viết trước, phải FAIL)

- [X] T004 [P] Test `crates/polym-core/tests/recovery_store.rs`: `RecoveryEntries` round-trip JSON, `v != 1` hoặc JSON hỏng → rỗng, email so khớp không phân biệt hoa thường, `put` thay khoá cũ, quá 10 tài khoản bỏ cái cũ nhất (data-model.md `RecoveryEntries.v`, `RecoveryEntries.accounts[].email`, `RecoveryEntries.accounts[].key`, số phần tử); `Debug` không in khoá; `new_device_id()` ra UUID v4 chữ thường 36 ký tự và `is_valid_device_id` từ chối v1, không gạch, rỗng (data-model.md `DeviceId`)
- [X] T005 [P] Test wiremock `crates/polym-core/tests/private_client.rs` theo `contracts/gateway-client.md`: `GET /me` 200 → `AccountInfo` (data-model.md `AccountInfo.idp`, `AccountInfo.role`, `AccountInfo.can_reset`), thiếu trường → `SERVER_ERROR`; `POST /recovery/enroll` gửi đúng `device_id`, 200 → khoá; `POST /password/reset` 200; bảng dịch lỗi (`WEAK_PASSWORD`, `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`, `UNKNOWN_PEER` → lỗi nội bộ, 503, body hỏng, server tắt → `NO_NETWORK`)
- [X] T006 [P] Mở rộng `crates/polym-core/tests/onboard_client.rs`: `POST /password/reset` gửi `{email, device_id, recovery_key, new_password}`, 200 → `Ok`; `INVALID_KEY` 401, `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`, `WEAK_PASSWORD`, `UPSTREAM_UNAVAILABLE` 503 dịch đúng

### Implementation

- [X] T007 Thêm `InvalidKey`, `AdminResetForbidden`, `NotLocalUser`, `NoRecoveryKey` vào `LauncherError` và `ALL` trong `crates/polym-core/src/error.rs` (data-model.md §LauncherError)
- [X] T008 [P] Tạo `crates/polym-core/src/recovery.rs`: `RecoveryEntries` theo data-model.md `RecoveryEntries.v`, `RecoveryEntries.accounts[].email`, `RecoveryEntries.accounts[].key` (là `Secret`) và giới hạn số phần tử của `RecoveryEntries.accounts`; `new_device_id`, `is_valid_device_id` theo data-model.md `DeviceId`; trait `MachineStore` (data-model.md §Trait `MachineStore`); `AccountInfo` theo data-model.md `AccountInfo.idp`, `AccountInfo.role`, `AccountInfo.can_reset`; khai báo module trong `crates/polym-core/src/lib.rs`
- [X] T009 [P] Tạo `crates/polym-core/src/private.rs`: trait `Private` (`me`, `enroll`, `password_reset`) và `PrivateClient` theo `contracts/gateway-client.md` (timeout 10 s/20 s, `e.without_url()` khi log, lỗi nội bộ `UnknownPeer` không thuộc `LauncherError::ALL`); khai báo trong `crates/polym-core/src/lib.rs`
- [X] T010 [P] Thêm `password_reset(email, device_id, key, new_password)` vào trait `Onboard` và `OnboardClient` trong `crates/polym-core/src/onboard.rs` (timeout 20 s, dịch lỗi theo `contracts/gateway-client.md`); cập nhật `FakeOnboard` trong `crates/polym-core/tests/support/mod.rs`
- [X] T011 Thêm `AppState::Reset`, `Notice::PasswordChanged`, `Snapshot.account` (data-model.md §AppState / Snapshot) vào `crates/polym-core/src/flow/state.rs`; `notice` áp cho cả `LoggingIn`
- [X] T012 Thêm `private: Arc<dyn Private>` và `store: Arc<dyn MachineStore>` vào `Deps` trong `crates/polym-core/src/flow/supervisor.rs`; thêm `FakePrivate`, `FakeStore` (bộ nhớ, đếm số lần gọi, cho phép giả lỗi kho) vào `crates/polym-core/tests/support/mod.rs`; sửa `Harness` và test 002 hiện có cho chạy lại xanh
- [X] T013 [P] Mở rộng `launcher/src-tauri/src/settings.rs`: `Stored` thêm `device_id` (sinh và ghi khi thiếu/không hợp lệ, data-model.md `DeviceId`) và `last_account` (data-model.md `LastAccount.email`, `LastAccount.idp`, `LastAccount.role`); giữ `run_in_background` khi ghi; test round-trip mở rộng trong cùng file
- [X] T014 Tạo `launcher/src-tauri/src/keystore.rs`: `OsStore` cài `MachineStore` bằng `keyring` (target `Polym/recovery`, giá trị `RecoveryEntries` JSON) và `Settings` (T013); lỗi kho → `Err`, log `warn` không kèm nội dung; nối `PrivateClient` và `OsStore` vào `Deps` trong `launcher/src-tauri/src/main.rs`

**Checkpoint**: `cargo test --workspace` xanh (gồm test 002), T004–T006 xanh

---

## Phase 3: User Story 2 - Đăng ký khoá khôi phục tự động (Priority: P1)

**Goal**: Kết nối thành công bằng tài khoản local thường thì máy có khoá trong kho bí mật

**Independent Test**: spec.md US2 — kết nối lần đầu → kho có khoá; kết nối lần hai không đăng ký lại

### Tests (viết trước, phải FAIL)

- [X] T015 [US2] Test supervisor `crates/polym-core/tests/password_flow.rs` (phần enroll): vào `Connected` → `me` rồi `enroll` một lần, khoá vào `FakeStore`, `last_account` được ghi, `Snapshot.account` có dữ liệu; đã có khoá → không `enroll`; `idp == google`, role `admin`/`owner` → không `enroll` (US2 kịch bản 4); `enroll` lỗi hoặc `me` lỗi → trạng thái vẫn `Connected`, không `Error`; kho lỗi → bỏ qua enroll; hai lần `Connected` liền nhau khi task đầu chưa xong → chỉ một task

### Implementation

- [X] T016 [US2] Trong `crates/polym-core/src/flow/supervisor.rs`: khi chuyển sang `Connected`, chạy task nền theo research R5 (tối đa một task; kết quả `me` gửi về supervisor qua lệnh nội bộ để cập nhật `Snapshot.account`); log sự kiện đăng ký thành công/thất bại không kèm khoá (FR-031)

**Checkpoint**: T015 xanh; chạy thật trên Windows thấy mục `Polym/recovery` trong `cmdkey /list` (quickstart.md §2)

---

## Phase 4: User Story 1 - Đặt lại mật khẩu khi đã quên (Priority: P1) 🎯 MVP

**Goal**: Máy mất kết nối, có khoá → tự đặt lại và vào lại mạng

**Independent Test**: spec.md US1 — ngắt VPN, "Quên mật khẩu?", đặt mật khẩu mới, đăng nhập bằng mật khẩu mới

### Tests (viết trước, phải FAIL)

- [X] T017 [US1] Test trong `crates/polym-core/tests/password_flow.rs` (phần reset): `ResetOpen` từ `Welcome`, `LoggingIn` (FakeCli thấy `up` bị huỷ), `Error(LOGIN_FAILED)` → `Reset`; từ `Connected`/`Pending` bị bỏ qua; `ResetCancel` → `Welcome`; `Handle::reset_options` ra `key` với đúng danh sách email, `none` khi kho rỗng hoặc lỗi; `Handle::password_reset` khi không `Connected` gọi `onboard.password_reset` với email chọn, `device_id` và khoá từ kho; policy sai → `WEAK_PASSWORD` không gửi request; lệnh thứ hai khi đang gửi → `BUSY`; `INVALID_KEY` → khoá của email bị xoá khỏi kho; `UPSTREAM_UNAVAILABLE`, `NO_NETWORK` → lỗi đúng mã và khoá vẫn còn; kho rỗng → `NO_RECOVERY_KEY`; thành công → `netbird up` chạy lại và trạng thái `LoggingIn` với `notice = password_changed`; `up` báo `Connected` mà không có `login_url` → `Connected` (không kẹt ở màn chờ)

### Implementation

- [X] T018 [US1] Trong `crates/polym-core/src/flow/supervisor.rs`: lệnh `ResetOpen`, `ResetCancel`, `PasswordChanged { email }` theo data-model.md §Chuyển trạng thái mới và research R7, R9; `Handle::reset_options` và `Handle::password_reset` (đường khoá; khoá lệnh như `invite_accept`; mật khẩu và khoá là `Secret`, xoá sau khi gửi — FR-018); log `info` mỗi lần đặt lại: đường (`key`), kết quả, mã lỗi, không kèm khoá hay mật khẩu (FR-031)
- [X] T019 [US1] Lệnh Tauri `reset_open`, `reset_cancel`, `reset_options`, `password_reset` trong `launcher/src-tauri/src/commands.rs` theo `contracts/tauri-ipc.md`; đăng ký trong `invoke_handler` ở `launcher/src-tauri/src/main.rs`; bọc trong `launcher/src/lib/ipc.ts` (kiểu `ResetOptions`, `Snapshot.account`, state `Reset`, notice `password_changed`)
- [X] T020 [P] [US1] Thêm câu cho `INVALID_KEY`, `NOT_LOCAL_USER`, `NO_RECOVERY_KEY`, `ADMIN_RESET_FORBIDDEN` vào `launcher/src/lib/messages.ts` và test trong `launcher/tests/messages.test.ts` theo `contracts/ui-screens.md` §Câu lỗi theo mã
- [X] T021 [US1] Tạo `launcher/src/screens/ResetPassword.svelte` theo `contracts/ui-screens.md` §Màn "Đặt lại mật khẩu" (chọn tài khoản khi > 1, `PolicyList`, giữ mật khẩu khi lỗi, `WEAK_PASSWORD` hiện "Mật khẩu chưa đủ mạnh theo máy chủ", `ErrorPanel` có "Thử lại" và "Copy thông tin gửi admin", thông báo "Đã đổi mật khẩu" 2 s khi thành công); route `state === "Reset"` trong `launcher/src/App.svelte`
- [X] T022 [P] [US1] Thêm liên kết "Quên mật khẩu?" vào `launcher/src/screens/Welcome.svelte`, `launcher/src/screens/LoggingIn.svelte`, `launcher/src/screens/ErrorScreen.svelte` (chỉ `LOGIN_FAILED`, `LOGIN_TIMEOUT`); `LoggingIn.svelte` hiện câu `password_changed` theo `contracts/ui-screens.md` §Sau khi đổi thành công (câu khác nhau khi có và chưa có `login_url`)

**Checkpoint**: T017 xanh; chạy tay: Chào → Quên mật khẩu? → đặt lại với gateway thật (quickstart.md §3 bước 3)

---

## Phase 5: User Story 3 - Đổi mật khẩu khi đang kết nối (Priority: P2)

**Goal**: Mục "Tài khoản" trên panel đổi mật khẩu không cần mật khẩu cũ, rồi kết nối lại

**Independent Test**: spec.md US3

### Tests (viết trước, phải FAIL)

- [X] T023 [US3] Test trong `crates/polym-core/tests/password_flow.rs` (phần online): `Connected` + `can_reset` → `reset_options` ra `online`; `password_reset` gọi `private.password_reset`, không đụng kho; thành công → `netbird down` rồi `up`, `LoggingIn` với `notice = password_changed`; private trả `UNKNOWN_PEER` hoặc `NO_NETWORK` → dùng đường khoá với email `last_account` (FR-023); không có khoá → `NO_RECOVERY_KEY`

### Implementation

- [ ] T024 [US3] Thêm nhánh online và chuyển hướng theo research R6 vào `Handle::password_reset`, `down` trong `PasswordChanged` khi đang `Connected`, ở `crates/polym-core/src/flow/supervisor.rs`; log `info` đường (`private`, hoặc `key` khi chuyển hướng), kết quả, mã lỗi (FR-031)
- [ ] T025 [US3] Mục "Tài khoản" trên menu trái và form đổi tại chỗ trong `launcher/src/screens/Home.svelte` theo `contracts/ui-screens.md` §Mục "Tài khoản" (email, loại tài khoản, nút "Đổi/Đặt lại mật khẩu", `PolicyList`, "Đổi", "Huỷ"; `account == null` → "Đang tải thông tin tài khoản…"; lỗi hiện bằng `ErrorPanel` có "Thử lại" và "Copy thông tin gửi admin", giữ mật khẩu đã nhập; thành công hiện "Đã đổi mật khẩu" 2 s)

**Checkpoint**: T023 xanh; quickstart.md §3 bước 2

---

## Phase 6: User Story 4 - Tài khoản không được tự đặt lại (Priority: P2)

**Goal**: Google ẩn chức năng; owner/admin thấy hướng dẫn; từ chối của gateway thành câu tiếng Việt

**Independent Test**: spec.md US4; SC-003 kiểm bằng test

### Tests (viết trước, phải FAIL)

- [ ] T026 [US4] Test trong `crates/polym-core/tests/password_flow.rs` (SC-003): `Snapshot.account.can_reset == false` cho `google`, `admin`, `owner`; `reset_options` khi `none` ra `blocked_reason` `google`/`admin` theo `last_account` (research R8); gateway trả `ADMIN_RESET_FORBIDDEN`/`NOT_LOCAL_USER` ở cả hai đường → lỗi đúng mã, không xoá khoá

### Implementation

- [ ] T027 [US4] `blocked_reason` trong `Handle::reset_options` ở `crates/polym-core/src/flow/supervisor.rs` (research R8)
- [ ] T028 [US4] Hiện "Mật khẩu do Google quản lý…" và câu quản trị trong `launcher/src/screens/Home.svelte` (mục Tài khoản) và `launcher/src/screens/ResetPassword.svelte` (`mode == "none"`) theo `contracts/ui-screens.md`

**Checkpoint**: T026 xanh; quickstart.md §3 bước 5

---

## Phase 7: Polish & Cross-Cutting Concerns

- [ ] T029 [P] Mở rộng `crates/polym-core/tests/redaction.rs` (SC-004): chạy enroll và hai đường reset với khoá và mật khẩu mẫu dễ nhận, quét log và `DiagnosticBundle` không chứa chúng; quét `settings.json` mẫu không chứa khoá
- [ ] T030 [P] Thêm `libayatana-appindicator-gtk3` (việc còn nợ của 002) vào `bundle.linux.rpm.depends` trong `launcher/src-tauri/tauri.conf.json`; ghi trong `specs/003-password-self-service/quickstart.md` §2 rằng Fedora cần dịch vụ Secret Service lúc chạy
- [ ] T031 Chạy toàn bộ quickstart.md §1, §2 (gồm bước cài lại, FR-001) và §4 (fmt, clippy `-D warnings`, test, `npm run check`, `npm test`, kích thước bộ cài, RAM ở màn đã kết nối: `polym-launcher.exe` ≤ 80 MB là cổng chặn, tổng `msedgewebview2.exe` đo và ghi lại theo constitution I; ghi cả hai số vào mô tả PR và `docs/handoff.md`)
- [ ] T032 E2E trên server thật theo `specs/003-password-self-service/quickstart.md` §3 bằng tài khoản local test do admin tạo (Clarify Q2; constitution TODO(STAGING_SERVER), ghi rõ trong PR); không sửa gì trên server
- [ ] T033 Ghi kết quả E2E vào `docs/spikes.md` (đóng S4: phiên cũ bị huỷ chưa, `up` sau khi đổi có mở trình duyệt không; không có số thì "pass, không ghi số"); sửa `docs/design.md` 3.6 nếu hành vi thật khác; cập nhật `docs/handoff.md` cho trạng thái mới

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: không phụ thuộc; T003 sau T001, T002
- **Foundational (Phase 2)**: sau Setup; chặn mọi user story
- **US2 (Phase 3)**: sau Foundational
- **US1 (Phase 4)**: sau Foundational; E2E thật cần US2 (máy phải có khoá), test với `FakeStore` thì không
- **US3 (Phase 5)**: sau US1 (dùng chung `Handle::password_reset`, `PasswordChanged`, màn chờ đăng nhập)
- **US4 (Phase 6)**: sau US2 (`Snapshot.account`) và US3 (mục Tài khoản)
- **Polish (Phase 7)**: sau các story; T032 sau T031; T033 sau T032

### Within Each Phase

- Test viết trước và FAIL, rồi mới implement
- `crates/polym-core` trước `launcher/src-tauri` trước `launcher/src`
- Commit sau mỗi task hoặc nhóm task nhỏ

### Parallel Opportunities

- Phase 1: không song song (T001, T002 cùng sửa `Cargo.lock`)
- Phase 2: T004, T005, T006 song song; T008, T009, T010, T013 song song sau T007
- Phase 4: T020, T022 song song với T021
- Phase 7: T029, T030 song song

---

## Parallel Example: Phase 2

```text
Task: "Test recovery_store.rs (T004)"
Task: "Test private_client.rs (T005)"
Task: "Mở rộng onboard_client.rs (T006)"
```

---

## Implementation Strategy

### MVP

1. Setup + Foundational
2. US2 (máy có khoá) rồi US1 (quên mật khẩu, mất kết nối)
3. Dừng, chạy quickstart.md §3 bước 1, 3, 4 trên server thật

### Incremental Delivery

1. MVP như trên
2. US3: đổi khi đang kết nối
3. US4: Google, owner, admin
4. Polish: quét secret, kích thước, E2E đầy đủ, đóng S4 → hỏi chủ dự án trước khi mở PR

---

## Notes

- Khoá và mật khẩu mới luôn là `Secret`; không `Debug`, không log, không ghi file ngoài kho bí mật
- Không sửa gateway hay server; lỗi hợp đồng thì ghi lại và hỏi
- `reqwest` lỗi: `e.without_url()` trước khi log
- Fedora không có Secret Service: không lỗi, coi như không có khoá (spec Edge Cases)
