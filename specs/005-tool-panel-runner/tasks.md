# Tasks: Bảng công cụ và chạy tool từ ổ mạng

**Input**: Design documents from `specs/005-tool-panel-runner/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Bắt buộc. Hiến chương X yêu cầu test viết và fail trước cho parser `launcher.toml`; plan mở rộng
test-first cho `tools::view`, `tools::launch`, `tools::runs`, task công cụ. Test UI bằng vitest cho hàm thuần.

**Organization**: Theo user story của spec. US1 và US2 cùng P1; US1 là MVP vì nó chứa việc chạy công cụ.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (file khác, không phụ thuộc task chưa xong)
- **[Story]**: US1–US5 theo spec.md

## Path Conventions

- Core: `crates/polym-core/src/tools/`, test ở `crates/polym-core/tests/`
- Parser: `crates/polym-toolcfg/`
- Tauri: `launcher/src-tauri/src/`
- UI: `launcher/src/`, test ở `launcher/tests/`

---

## Phase 1: Setup

**Purpose**: dependency và khung module

- [X] T001 Thêm `tauri-plugin-notification = "2"` vào `[dependencies]` và features `Win32_System_JobObjects`, `Win32_System_Diagnostics_ToolHelp`, `Win32_Globalization` vào `windows-sys` trong `launcher/src-tauri/Cargo.toml`; đăng ký plugin trong `launcher/src-tauri/src/main.rs`; thêm `notification:default` vào `launcher/src-tauri/capabilities/main.json.in` (`build.rs` sinh `main.json`)
- [X] T002 [P] Tạo khung `crates/polym-core/src/tools/{mod.rs,view.rs,launch.rs,runs.rs,worker.rs}` (module rỗng) và `pub mod tools;` trong `crates/polym-core/src/lib.rs`

---

## Phase 2: Foundational (chặn mọi user story)

**Purpose**: parser, kiểu chung, mã lỗi, task đọc cấu hình cơ bản, nối vào Tauri

**⚠️ CRITICAL**: xong phase này mới làm user story

- [X] T003 Viết test fail trước trong `crates/polym-toolcfg/tests/validate.rs`: `category`/`tool` không khai báo `order` cho ra `None`, có khai báo cho ra `Some(n)` (data-model.md `Category.order`, `Tool.order`)
- [X] T004 Đổi `Category.order` và `Tool.order` sang `Option<i64>` trong `crates/polym-toolcfg/src/lib.rs` cho T003 qua; sửa chỗ gọi nếu có (`gateway/src/admin/validate_tools.rs`, `crates/polym-core/src/features.rs`) — chạy `cargo test -p polym-toolcfg -p polym-gateway`
- [X] T005 [P] Thêm mã `TOOL_DRIVE_NOT_READY`, `TOOL_RUNTIME_MISSING`, `TOOL_ENTRY_MISSING`, `TOOL_START_FAILED`, `TOOL_FAILED` vào `LauncherError` trong `crates/polym-core/src/error.rs` (theo cách khai báo mã `SMB_*`/`DRIVE_*` của 004, gồm `code()` và serde)
- [X] T006 Định nghĩa kiểu và trait trong `crates/polym-core/src/tools/mod.rs` theo `contracts/tools-core.md`: `ToolFs`, `ProcessOs`, `Running`, `ToolCache`, `LogLine { stream: Out|Err, text }`, `ToolsView`, `ToolCard`, `ConfigError` (data-model.md `ToolsState.config_error`), `Platform`; serde theo `contracts/tauri-ipc.md` (`ToolsView`, `ToolCard`)
- [X] T007 [P] Thêm `FakeToolFs` (map đường dẫn → nội dung/lỗi/độ trễ, đếm số lần đọc), `FakeProcessOs` (mã thoát, dòng đầu ra, chờ tới khi dừng), `MemCache` vào `crates/polym-core/tests/support/`
- [X] T008 [P] Viết test fail trước `crates/polym-core/tests/tools_view.rs`: sắp nhóm/thẻ theo `order` rồi theo tên, mục không có `order` đứng sau, công cụ không nhóm vào "Khác" cuối, lọc `platforms` (rỗng hoặc có `windows`), ghim theo `home_pinned` bỏ mã không tồn tại hoặc bị lọc (data-model.md "Sắp xếp", `ToolConfig.ui.home_pinned`, `Tool.platforms`)
- [X] T009 Cài `tools::view::build` trong `crates/polym-core/src/tools/view.rs` cho T008 qua, theo data-model.md "Sắp xếp", `Category.order`, `Tool.order`, `Tool.platforms`, `ToolConfig.ui.home_pinned`
- [X] T010 Viết test fail trước `crates/polym-core/tests/tools_worker.rs` (tokio time pause, fake T007), phần nạp cơ bản: có cache đúng → view có công cụ, `drive_ready = false`; ổ tool chuyển `Connected` → đọc `<T>:\launcher.toml`, `drive_ready = true`, ghi cache; nội dung không đổi → không phát lại; đọc quá `read_timeout` → `drive_ready = false`, không phải lỗi cấu hình; ổ rời `Connected` → `drive_ready = false`; `config_override` thay đường dẫn (data-model.md `ToolsState.config`, `ToolsState.source_text`, `ToolsState.drive_ready`, `ToolsState.read_at`)
- [X] T011 Cài task và `ToolsHandle::{start, subscribe, refresh}` trong `crates/polym-core/src/tools/worker.rs` cho T010 qua, giữ data-model.md `ToolsState.config`, `ToolsState.source_text`, `ToolsState.drive_ready`, `ToolsState.read_at`: đọc trong `spawn_blocking` + `timeout`, một lần đọc mỗi lúc (research R2), cache nguyên văn (R3), view qua `view::build`
- [X] T012 [P] Cài `WinToolFs` (đọc file, `exists`, `read_icon`) và `FileCache` (`%LOCALAPPDATA%\Polym\tools\launcher.toml`, ghi tạm rồi đổi tên) trong `launcher/src-tauri/src/tools_win.rs` (`cfg(windows)`)
- [X] T013 Khởi động task công cụ trong `launcher/src-tauri/src/main.rs` chỉ trên Windows (nhận `DrivesHandle::subscribe()` và `watch::Receiver<Snapshot>`, `POLYM_LAUNCHER_TOML` làm `config_override`); thêm `tools: Option<ToolsHandle>` vào `Ctx`, lệnh `tools_get`, `tools_refresh`, forward sự kiện `tools-changed` và gửi kèm trong `app_ready`, trong `launcher/src-tauri/src/commands.rs`; Fedora trả `ToolsView { supported: false }`
- [X] T014 [P] Thêm kiểu `ToolsView`, `ToolCard`, lệnh `toolsGet`, `toolsRefresh`, sự kiện `tools-changed` vào `launcher/src/lib/ipc.ts`; giữ `tools` trong state của `launcher/src/App.svelte` và truyền xuống `Home.svelte`

**Checkpoint**: launcher đọc được cấu hình từ ổ tool và UI nhận `ToolsView`.

---

## Phase 3: User Story 1 - Bấm một thẻ để chạy công cụ (Priority: P1) 🎯 MVP

**Goal**: bấm thẻ chạy được python/exe/bat từ ổ tool, thẻ có biểu tượng xoay, hỏi trước khi chạy thêm.

**Independent Test**: quickstart §2.

### Tests for User Story 1 ⚠️

- [X] T015 [P] [US1] Viết test fail trước `crates/polym-core/tests/tools_launch.rs`: python → program `<T>:\<runtime>`, args `-B <T>:\<entry> <args…>`; exe → program là entry; bat → program là file `.bat` (không tự ghép `cmd /c`); cwd là thư mục cha của entry trên ổ chữ cái; env `POLYM_SHARE=<P>:\`, `POLYM_USER`, biến Python (R5), `PYTHONUNBUFFERED=1` chỉ khi `console`; `output` theo `console`; ký tự ổ đổi (ví dụ tool ở `U:`) thì mọi đường dẫn đổi theo; `check` trả `TOOL_RUNTIME_MISSING`/`TOOL_ENTRY_MISSING` (data-model.md `LaunchSpec.program`, `LaunchSpec.args`, `LaunchSpec.cwd`, `LaunchSpec.env`, `LaunchSpec.output`)
- [X] T016 [P] [US1] Viết test fail trước `crates/polym-core/tests/tools_runs.rs`, phần trạng thái: `Starting → Running → Succeeded/Failed`, spawn lỗi → `StartFailed` kèm mã Win32, `running` trong view có tool_id khi còn lần chạy chưa xong, hai lần chạy song song cùng công cụ, `run` khi `drive_ready = false` → `TOOL_DRIVE_NOT_READY` (data-model.md `Run.state`, `Run.exit_code`, `Run.tool_name`)

### Implementation for User Story 1

- [X] T017 [US1] Cài `tools::launch::{plan, check}` trong `crates/polym-core/src/tools/launch.rs` cho T015 qua, dựng data-model.md `LaunchSpec.program`, `LaunchSpec.args`, `LaunchSpec.cwd`, `LaunchSpec.env`, `LaunchSpec.output`
- [X] T018 [US1] Cài `RunRegistry` (data-model.md `Run.id`, `Run.tool_id`, `Run.tool_name`, `Run.console`, `Run.started_at`, `Run.ended_at`, `Run.state`, `Run.exit_code`) và `ToolsHandle::run` trong `crates/polym-core/src/tools/runs.rs`, `crates/polym-core/src/tools/worker.rs` cho T016 qua; `wait` trong `spawn_blocking`; phát `RunEvent::{Started, Ended}`; ghi log launcher mỗi lần chạy: bắt đầu (`tool`, `run`) và kết thúc (`exit_code`, `stopped_by_user`, thời lượng), không ghi tham số hay đầu ra (FR-043)
- [X] T019 [US1] Cài `WinProcessOs` trong `launcher/src-tauri/src/tools_win.rs` (research R6): `CreateProcessW` qua `std::process::Command` với `CREATE_SUSPENDED | CREATE_NO_WINDOW`, job object không `KILL_ON_JOB_CLOSE`, gán job rồi resume luồng chính qua Toolhelp32; `Running::wait`, `stopper` = `TerminateJobObject`; `output = StderrFile` thì stdout `Stdio::null()`, stderr vào file trong `%LOCALAPPDATA%\Polym\runs\`
- [X] T020 [US1] Lệnh `tool_run(id)` trả run_id hoặc `{ code, win32 }`; forward `tool-run` (`started`, `ended`) trong `launcher/src-tauri/src/commands.rs`; nối `ProcessOs` và email từ `Snapshot` vào task trong `launcher/src-tauri/src/main.rs`
- [X] T021 [P] [US1] Thêm `toolRun`, kiểu `RunView`, `RunEvent`, sự kiện `tool-run` vào `launcher/src/lib/ipc.ts`; câu lỗi của 5 mã `TOOL_*` (contracts/ui-screens.md) vào `launcher/src/lib/messages.ts` và test trong `launcher/tests/messages.test.ts`
- [X] T022 [P] [US1] Tạo `launcher/src/components/ToolIcon.svelte` (tạm thời: icon mặc định theo kiểu — python `file-code`, exe `app-window`, bat `terminal`) và `launcher/src/components/ToolCard.svelte` (icon, tên cắt "…", `title` đầy đủ, biểu tượng xoay khi `running`, trạng thái mờ khi `disabled`)
- [X] T023 [US1] Tạo `launcher/src/screens/Tools.svelte`: lưới thẻ theo nhóm từ `ToolsView.categories`; bấm thẻ đang chạy → `ConfirmDialog` "Công cụ đang chạy. Chạy thêm một lần nữa?"; lỗi `tool_run` → `ErrorPanel` có "Thử lại", "Copy thông tin gửi admin"; thêm mục "Công cụ" (icon `wrench`) sau "Trang chủ" trong `launcher/src/screens/Home.svelte`, chỉ khi `tools.supported`
- [X] T024 [US1] Test `#[ignore]` Windows thật trong `launcher/src-tauri/src/tools_win.rs`: chạy `cmd /c` sinh một tiến trình con chờ lâu, gọi `stopper`, kiểm cả hai tiến trình đã thoát trong 5 s; chạy `cmd /c exit 3` trả 3

**Checkpoint**: MVP — bấm thẻ chạy được công cụ từ ổ tool.

---

## Phase 4: User Story 2 - Admin đổi giao diện và danh sách công cụ bằng một file (Priority: P1)

**Goal**: tiêu đề, màu nhấn, thông báo, ghim, cờ tính năng, icon theo file; tự đọc lại.

**Independent Test**: quickstart §4 (phần đổi cấu hình hợp lệ, icon).

### Tests for User Story 2 ⚠️

- [X] T025 [P] [US2] Thêm test fail trước vào `crates/polym-core/tests/tools_worker.rs`: sau `reload_every` (300 s) đọc lại đúng một lần; `refresh()` đọc ngay; cấu hình mới đổi cờ → `SharedFeatures` đổi và `nudge` được gọi; không có cấu hình → mọi cờ `true` (data-model.md `ToolConfig.features`)
- [X] T026 [P] [US2] Sửa `crates/polym-core/tests/features.rs` theo `SharedFeatures` (mặc định bật, cập nhật từ `ToolConfig.features`); thêm test supervisor phát lại `Snapshot` với `approve_menu` mới khi nhận `Command::FeaturesChanged` trong `crates/polym-core/tests/supervisor.rs`

### Implementation for User Story 2

- [X] T027 [US2] Thay `FileFeatureSource` bằng `SharedFeatures` trong `crates/polym-core/src/features.rs`; thêm `Command::FeaturesChanged` (phát lại snapshot) trong `crates/polym-core/src/flow/supervisor.rs`; nối trong `launcher/src-tauri/src/main.rs`
- [X] T028 [US2] Cài đọc lại định kỳ, `refresh`, cập nhật cờ từ data-model.md `ToolConfig.features` (thiếu thì `true`) và `nudge` trong `crates/polym-core/src/tools/worker.rs` cho T025 qua
- [X] T029 [US2] Khi `ToolsView.ui.title` đổi, gọi `set_title` cho cửa sổ `main` (nếu còn) trong `launcher/src-tauri/src/commands.rs` hoặc chỗ forward `tools-changed`
- [X] T030 [US2] Lệnh `tool_icon(id)` trong `launcher/src-tauri/src/commands.rs` + `ToolsHandle::icon`: chỉ `.png/.svg/.ico`, ≤ 512 KB, đọc có timeout, trả `tauri::ipc::Response` (research R10)
- [X] T031 [US2] Hoàn thiện `launcher/src/components/ToolIcon.svelte`: `lucide:<tên>` tải lười bằng `import.meta.glob` trên `@lucide/svelte/icons/*.svelte`; đường dẫn ảnh gọi `toolIcon` → blob URL, nhớ theo đường dẫn; lỗi hoặc tên không có → icon mặc định theo kiểu
- [X] T032 [US2] Trong `launcher/src/screens/Home.svelte`: khung data-model.md `ToolConfig.ui.announcement` (rỗng thì ẩn), hàng thẻ ghim từ `ToolsView.pinned` (bấm như màn Công cụ qua `launcher/src/components/ToolGrid.svelte`, đã dùng chung với `Tools.svelte` từ T023); nút "Làm mới" trong `launcher/src/screens/Tools.svelte`
- [X] T033 [US2] Đặt biến CSS `--accent` từ data-model.md `ToolConfig.ui.accent` (parser đã thay màu sai bằng mặc định) và tiêu đề thanh trên từ data-model.md `ToolConfig.ui.title` trong `launcher/src/App.svelte`, dùng `--accent` cho màu nhấn hiện có trong `launcher/src/app.css`

**Checkpoint**: admin đổi file, launcher theo trong ≤ 5 phút.

---

## Phase 5: User Story 3 - Xem log và dừng công cụ (Priority: P2)

**Goal**: tab log trong màn "Đang chạy" có Dừng; công cụ ẩn lỗi thì báo, kể cả bằng toast khi cửa sổ ẩn.

**Independent Test**: quickstart §3.

### Tests for User Story 3 ⚠️

- [X] T034 [P] [US3] Thêm test fail trước vào `crates/polym-core/tests/tools_runs.rs`: dòng đầu ra gom lô 100 ms thành `RunEvent::Lines`; ring buffer giữ 10.000 dòng cuối; Dừng → `Stopped`, `stopped_by_user`; công cụ ẩn thoát ≠ 0 → `stderr_tail` 20 dòng cuối từ file; giữ mọi lần chưa xong + 10 lần đã xong gần nhất; `Failed` chưa `error_seen` không bị xoá; `close_run`, `mark_seen`; `decode` UTF-8 hợp lệ giữ nguyên, không hợp lệ thì gọi hàm giải dự phòng (data-model.md `Run.lines`, `Run.stderr_tail`, `Run.error_seen`, `Run.console`, `Run.state`)

### Implementation for User Story 3

- [X] T035 [US3] Cài data-model.md `Run.lines` (ring buffer), `Run.stderr_tail`, `Run.error_seen`, giữ lần chạy theo data-model.md "Run" (mục Giữ), lô dòng, `stop`, `list_runs`, `run_log`, `close_run`, `mark_seen`, giữ lần chạy và `decode` trong `crates/polym-core/src/tools/runs.rs` và `crates/polym-core/src/tools/worker.rs` cho T034 qua
- [X] T036 [US3] Trong `launcher/src-tauri/src/tools_win.rs`: `output = Piped` thì hai luồng đọc stdout/stderr theo dòng gửi `LogLine`; giải OEM bằng `MultiByteToWideChar(CP_OEMCP)`; dọn `%LOCALAPPDATA%\Polym\runs\` giữ 20 file; ghi `// shortcut:` về pipe gãy khi launcher thoát hẳn (research R7)
- [X] T037 [US3] Lệnh `tool_stop`, `tool_runs`, `run_log`, `run_close`, `run_seen`; forward `tool-run` `lines`; `diagnostics_copy` nhận `tool?: { id, run_id }` thêm dòng `Công cụ: <id> — Mã thoát: <n>` và `stderr_tail` (thêm `tool_line` vào `crates/polym-core/src/diag.rs`) trong `launcher/src-tauri/src/commands.rs`
- [X] T038 [US3] Toast trong `launcher/src-tauri/src/commands.rs`: `ended` với `failed`, `console = false`, cửa sổ `main` không tồn tại/ẩn/thu nhỏ → `"<tool_name> gặp lỗi"`, `"Mở Polym để xem chi tiết."`; thử bắt cú bấm toast để hiện cửa sổ và phát `tool-error-open` (research R9, chưa xác minh; không bắt được thì bỏ, giữ fallback)
- [X] T039 [P] [US3] Thêm `toolStop`, `toolRuns`, `runLog`, `runClose`, `runSeen` vào `launcher/src/lib/ipc.ts` (không có `tool-error-open`: T038 không bắt được cú bấm toast, dùng fallback hiện lỗi chưa xem khi mở cửa sổ)
- [X] T040 [US3] Tạo `launcher/src/screens/Runs.svelte`: hàng tab, log monospace, stderr màu khác, tự cuộn khi ở cuối, nút "Dừng", dòng kết thúc "Hoàn tất"/"Kết thúc với lỗi (mã X)"/"Đã dừng", "Copy log", "Đóng"; kết thúc với lỗi thêm "Thử lại" (chạy lại, tab mới) và "Copy thông tin gửi admin" (truyền `tool`) (hiến chương VIII); mở lại cửa sổ thì nạp từ `toolRuns` + `runLog`; thêm mục "Đang chạy" (icon `square-terminal`, chỉ khi có tab) vào `launcher/src/screens/Home.svelte`; `console = true` thì chuyển sang tab mới sau `tool_run`
- [X] T041 [US3] Thông báo lỗi công cụ ẩn trong `launcher/src/screens/Home.svelte` (dùng `ErrorPanel`): "<tên> gặp lỗi", "Xem chi tiết" (20 dòng `stderr_tail`), "Thử lại" (`toolRun` lại rồi `runSeen`), "Copy thông tin gửi admin" (truyền `tool`), "Đóng" → `runSeen`; khi cửa sổ mở lại, hiện các lần `failed` chưa xem

**Checkpoint**: log, Dừng, báo lỗi chạy đúng.

---

## Phase 6: User Story 4 - Tìm công cụ (Priority: P2)

**Goal**: lọc theo tên, mô tả, nhóm, không phân biệt hoa thường và dấu.

**Independent Test**: quickstart §6.

- [X] T042 [P] [US4] Viết test fail trước `launcher/tests/search.test.ts`: "resize", "anh", "ẢNH" khớp "Resize ảnh"; "đ" khớp "d"; tên nhóm trả cả nhóm; chuỗi rỗng trả tất cả; 200 công cụ lọc < 50 ms
- [X] T043 [US4] Cài `fold` và `filterTools` trong `launcher/src/lib/search.ts` (NFD, bỏ `\p{Diacritic}`, `đ`→`d`, chữ thường) cho T042 qua
- [X] T044 [US4] Ô "Tìm công cụ…" trong `launcher/src/screens/Tools.svelte`: đang lọc thì lưới phẳng thẻ khớp, không khớp thì "Không tìm thấy công cụ nào", xoá ô thì về lưới theo nhóm

**Checkpoint**: tìm kiếm chạy.

---

## Phase 7: User Story 5 - File khai báo bị lỗi không làm hỏng launcher (Priority: P2)

**Goal**: giữ bộ hợp lệ gần nhất, dải vàng có số dòng, thẻ mờ khi ổ chưa sẵn sàng.

**Independent Test**: quickstart §4 (phần file lỗi), §5.

- [X] T045 [P] [US5] Thêm test fail trước vào `crates/polym-core/tests/tools_worker.rs`: có bản đúng rồi file lỗi → giữ `config`, `config_error.lines` đúng, cache không đổi; lần đầu file lỗi, không cache → `config = None` và có `config_error`; `schema = 2` → `unsupported_schema = true`; sửa lại đúng → `config_error = None`; trường lạ không gây lỗi; khởi động lại với cache trong khi file vẫn lỗi → vẫn có bộ cũ (data-model.md `ToolsState.config_error`, `ToolsState.config`)
- [X] T046 [US5] Thêm test fail trước rồi cờ có cấu trúc `LineError.unsupported_schema: bool` cho lỗi `schema` trong `crates/polym-toolcfg/tests/validate.rs` và `crates/polym-toolcfg/src/lib.rs`, không so chuỗi thông điệp; cài nhánh file lỗi trong `crates/polym-core/src/tools/worker.rs` cho T045 qua, điền data-model.md `ToolsState.config_error` (`lines`, `unsupported_schema`) và giữ `ToolsState.config`
- [X] T047 [US5] Trong `launcher/src/screens/Tools.svelte`: dải vàng "Cấu hình công cụ có lỗi (dòng …)" hoặc "…: phiên bản cấu hình không được hỗ trợ", kèm "Làm mới" và "Copy thông tin gửi admin"; thêm tham số `tool_config?: true` cho `diagnostics_copy` trong `launcher/src-tauri/src/commands.rs` và hàm dòng `Cấu hình công cụ: lỗi dòng …` trong `crates/polym-core/src/diag.rs` (contracts/tauri-ipc.md); `drive_ready = false` → "Ổ công cụ chưa sẵn sàng", thẻ mờ, bấm không chạy; không có cấu hình → "Chưa có công cụ nào. Hãy báo admin"; áp dụng trạng thái mờ cho thẻ ghim ở `launcher/src/screens/Home.svelte`

**Checkpoint**: mọi user story chạy độc lập.

---

## Phase 8: Polish & Cross-Cutting

- [X] T048 [P] Fedora: Trang chủ hiện "Công cụ chưa hỗ trợ trên Fedora", ẩn mục Công cụ, Đang chạy, thông báo, ghim khi `tools.supported = false` trong `launcher/src/screens/Home.svelte`
- [X] T049 [P] Cập nhật comment cũ ở `crates/polym-core/src/features.rs` (nói "Feature 005 points it at the tool drive") và `docs/design.md` 3.8 (cửa sổ log → tab "Đang chạy"; bat chạy qua Rust std thay `cmd.exe /c` tự ghép; Fedora ẩn ở 005)
- [X] T050 Chạy toàn bộ kiểm tra cục bộ: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`
- [ ] T051 E2E trên máy thật theo `specs/005-tool-panel-runner/quickstart.md` §1–§8, gồm đo S5 (§7), cỡ bộ cài, RAM launcher và RAM WebView2 (§8, hiến chương I), và kiểm bấm toast (R9)
- [ ] T052 Ghi kết quả vào `docs/spikes.md` (mục S5 và "E2E của 005") và cập nhật `docs/handoff.md`

---

## Dependencies & Execution Order

### Phase Dependencies

- Setup (Phase 1) → Foundational (Phase 2) → các user story.
- US1 (Phase 3): sau Phase 2. MVP.
- US2 (Phase 4): sau Phase 2; T032 dùng logic bấm thẻ của US1 (T023).
- US3 (Phase 5): sau US1 (cần `RunRegistry`, `WinProcessOs`).
- US4 (Phase 6): sau T023 (màn Công cụ); T042–T043 làm song song với mọi phase.
- US5 (Phase 7): sau Phase 2; T047 sau T023.
- Polish: sau các story cần có; T051–T052 cuối cùng.

### Within Each User Story

- Test viết và fail trước khi cài (hiến chương X).
- Core (`polym-core`) → Win32 (`src-tauri`) → IPC → UI.
- Commit sau mỗi task hoặc nhóm task liền nhau.

### Parallel Opportunities

- T002 song song T001.
- T005, T007, T008 song song sau T004/T006; T012 song song T011; T014 song song T013.
- US1: T015, T016 cùng lúc; T021, T022 song song với T017–T020.
- US2: T025, T026 cùng lúc.
- US4: T042–T043 (hàm thuần UI) song song với bất kỳ phase core nào.
- T048, T049 song song.

## Parallel Example: User Story 1

```text
Task: "T015 Viết test fail trước crates/polym-core/tests/tools_launch.rs"
Task: "T016 Viết test fail trước crates/polym-core/tests/tools_runs.rs (phần trạng thái)"
Task: "T021 messages.ts + ipc.ts cho TOOL_*"
Task: "T022 ToolCard.svelte, ToolIcon.svelte (icon mặc định)"
```

## Implementation Strategy

### MVP First (User Story 1)

1. Phase 1 + Phase 2.
2. Phase 3 (US1). Dừng, chạy quickstart §2 trên máy thật với `launcher.toml` mẫu.

### Incremental Delivery

1. US1 → chạy được công cụ.
2. US2 → admin điều khiển giao diện.
3. US5 → chịu được file lỗi (nên làm trước khi giao cho người dùng thật).
4. US3 → log, Dừng, báo lỗi.
5. US4 → tìm kiếm.
6. Polish, E2E, S5, ghi docs.
