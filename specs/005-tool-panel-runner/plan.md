# Implementation Plan: Bảng công cụ và chạy tool từ ổ mạng

**Branch**: `005-tool-panel-runner` | **Date**: 2026-12-09 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/005-tool-panel-runner/spec.md`

## Summary

Chỉ sửa launcher và crate `polym-toolcfg`. Không sửa gateway, không sửa server.

- **Cấu hình**: task công cụ trong `polym-core` đọc `<T>:\launcher.toml` khi ổ tool `Connected`, khi bấm "Làm mới"
  và mỗi 5 phút, ngoài luồng chính, có timeout 10 s (R2). Parse bằng `polym_toolcfg::parse`, cùng hàm với
  `polym-admin validate-tools` (FR-006). Sửa duy nhất: `order` thành `Option<i64>` (R1). Bản hợp lệ gần nhất lưu
  nguyên văn ở `%LOCALAPPDATA%\Polym\tools\launcher.toml` (R3).
- **Cờ tính năng**: `SharedFeatures` thay `FileFeatureSource`; cấu hình mới thì supervisor phát lại `Snapshot` (R4).
- **Chạy**: hàm thuần dựng `LaunchSpec` (python embeddable `-B`, exe, bat qua Rust std; cwd và đường dẫn trên ổ
  chữ cái; `POLYM_SHARE`, `POLYM_USER`) (R5). Windows: `CreateProcess` suspended trong job object không
  kill-on-close; "Dừng" = `TerminateJobObject` (R6).
- **Log**: công cụ có log dùng pipe, ring buffer 10.000 dòng trong Rust, tab trong màn "Đang chạy" (Clarify Q3);
  công cụ ẩn ghi stderr ra file, báo lỗi kèm 20 dòng cuối (R7, R8). Cửa sổ ẩn/thu nhỏ thì thêm toast (Clarify Q4,
  R9, bấm toast chưa xác minh, có fallback).
- **Giao diện**: mục "Công cụ" (lưới theo nhóm, tìm kiếm bỏ dấu, dải vàng, thẻ mờ khi ổ chưa sẵn sàng), mục
  "Đang chạy", thẻ ghim và thông báo ở Trang chủ, tiêu đề và màu nhấn theo cấu hình (R10, R11).
- **Fedora**: không chạy task công cụ, ẩn mọi phần trên (Clarify Q1). **S5** đo trong E2E (Clarify Q2, R12).

Chi tiết quyết định ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5.

**Primary Dependencies**:
- Có sẵn: `polym-toolcfg`, `tauri` 2, `tokio`, `serde`, `windows-sys` 0.61, `@lucide/svelte`, `ErrorPanel`,
  `ConfirmDialog`, `DrivesHandle`.
- Mới: `tauri-plugin-notification` 2 (Rust, gửi toast từ Rust). `windows-sys` thêm features
  `Win32_System_JobObjects`, `Win32_System_Diagnostics_ToolHelp`, `Win32_Globalization`.

**Storage**: `%LOCALAPPDATA%\Polym\tools\launcher.toml` (cache bản hợp lệ), `%LOCALAPPDATA%\Polym\runs\*.err`
(stderr công cụ ẩn, giữ 20 file). Không thêm khoá `settings.json`.

**Testing**: `cargo test`. Test viết trước cho: `order` tuỳ chọn của parser (hiến chương X), `tools::view` (sắp
xếp, lọc nền tảng, ghim), `tools::launch` (lệnh, cwd, env, tham số, thiếu runtime/entry), task công cụ (cache,
file lỗi, timeout, 5 phút với tokio time pause, cờ tính năng), `RunRegistry` (trạng thái, ring buffer, giữ lần
chạy, lỗi chưa xem) với `FakeToolFs`, `FakeProcessOs`. `#[ignore]` test Windows thật ở `src-tauri` (job object
dừng cả cây). `vitest`: tìm kiếm bỏ dấu, câu lỗi mới. E2E thủ công theo [quickstart.md](./quickstart.md).

**Target Platform**: Windows 10 22H2 / 11 x64. Fedora 41+: ẩn tính năng.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung.

**Performance Goals**: lọc 200 công cụ < 50 ms (SC-004); áp dụng cấu hình mới ≤ 5 phút (SC-002); Dừng ≤ 5 s
(SC-006); Python mẫu hiện đầu ra < 5 s P2P, < 15 s relay (SC-005, đo S5).

**Constraints**:
- Bộ cài ≤ 15 MB (hiện 4,19 MiB); RAM `polym-launcher.exe` idle ≤ 80 MB (hiện 8,6 MB). Buffer log tối đa
  ~10 MB khi đầy (R8).
- Không thao tác file trên ổ tool ở luồng async hay luồng UI; mọi lần đọc có timeout (R2).
- Công cụ chạy với quyền người dùng; không nâng quyền (FR-034). Đóng launcher không giết công cụ (FR-036).
- Đường dẫn từ cấu hình chỉ trong ổ tool (parser đã chặn `..`, tuyệt đối, UNC).
- Log launcher không ghi tham số hay đầu ra công cụ (có thể chứa dữ liệu người dùng).

**Scale/Scope**: 15–50 user, tới 200 công cụ; 2 màn mới (Công cụ, Đang chạy), 2 khối Trang chủ, 5 mã lỗi, 9 lệnh
IPC mới + mở rộng `diagnostics_copy`, 3 sự kiện.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | Một plugin nhỏ (notification); chunk icon Lucide tải lười (R10), đo bộ cài ở E2E, vượt thì đổi sang danh sách icon chọn sẵn. Buffer log có trần. Đọc lại 5 phút, không poll dày | PASS |
| II. Đặc quyền tối thiểu | Công cụ chạy trong user context, không UAC; job object không cần quyền admin | PASS |
| III. PAT chỉ trên server | Không gọi gateway hay management | PASS (N/A) |
| IV. Danh tính = NetBird | `POLYM_USER` lấy từ email của phiên NetBird hiện tại; không thêm danh tính riêng | PASS |
| V. Chỉ qua VPN | Chỉ đọc ổ tool (Samba qua `wt0`) khi ổ `Connected` | PASS |
| VI. Nguồn tin cậy | Không tải/cài gì; công cụ do admin (tin cậy, D14) đặt trên ổ chỉ đọc | PASS |
| VII. Tra `/netbird-docs` | Không gọi API/CLI NetBird mới. Hành vi chưa xác minh: bấm toast (R9), giới hạn pipe khi thoát hẳn (R7); có fallback | PASS |
| VIII. Người không rành | 5 câu lỗi tiếng Việt, mọi lỗi có "Thử lại"/"Copy thông tin gửi admin"; mỗi màn một hành động chính (bấm thẻ / Dừng) | PASS |
| IX. Windows trước | Logic trong `polym-core` sau `ToolFs`/`ProcessOs`; Win32 ở `src-tauri`; Fedora ẩn có chủ đích (Clarify Q1) | PASS |
| X. Test-first | Parser `launcher.toml` sửa `order` với test fail trước; task, launch, runs test trước bằng fake. Không chạm NetBird | PASS |
| Spike chặn feature | S5 đo trong E2E (quickstart §7), ghi `docs/spikes.md` trước khi đóng 005 | PASS |
| Log không chứa secret | Không có secret mới; không log tham số/đầu ra công cụ | PASS |
| Thay đổi server thật | Không có (admin tự chép file mẫu) | PASS (N/A) |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: contracts chỉ thêm IPC trong launcher, một plugin chính thức của Tauri, ba feature của
crate đã có. Mọi tiến trình con chạy ở user context. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/005-tool-panel-runner/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── tools-core.md        # ToolFs, ProcessOs, ToolCache, ToolsHandle, hàm thuần
│   ├── tauri-ipc.md         # tools-changed, tool-run, 10 lệnh
│   └── ui-screens.md        # màn Công cụ, Đang chạy, Trang chủ, câu lỗi
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
crates/polym-toolcfg/
├── src/lib.rs                 # order: Option<i64>
└── tests/validate.rs          # + thứ tự không khai báo (test-first)
crates/polym-core/
├── src/
│   ├── error.rs               # + TOOL_DRIVE_NOT_READY, TOOL_RUNTIME_MISSING, TOOL_ENTRY_MISSING, TOOL_START_FAILED, TOOL_FAILED
│   ├── features.rs            # SharedFeatures thay FileFeatureSource
│   ├── flow/supervisor.rs     # + Command::FeaturesChanged
│   ├── diag.rs                # + tool_line
│   └── tools/                 # mới
│       ├── mod.rs             # ToolsView, ToolCard, ConfigError, trait ToolFs/ProcessOs/Running/ToolCache
│       ├── view.rs            # sắp xếp, lọc nền tảng, ghim
│       ├── launch.rs          # LaunchSpec, plan, check
│       ├── runs.rs            # RunRegistry, Run, LogLine, ring buffer, decode
│       └── worker.rs          # task đọc cấu hình, ToolsHandle
└── tests/
    ├── tools_view.rs          # test-first
    ├── tools_launch.rs        # test-first
    ├── tools_runs.rs          # test-first
    ├── tools_worker.rs        # test-first, tokio time pause + fake
    ├── features.rs            # sửa theo SharedFeatures
    └── support/               # + FakeToolFs, FakeProcessOs, MemCache
launcher/
├── src-tauri/
│   ├── Cargo.toml             # + tauri-plugin-notification; windows-sys features
│   ├── capabilities/main.json.in  # + notification:default (build.rs sinh main.json)
│   └── src/
│       ├── tools_win.rs       # mới: WinToolFs, WinProcessOs (job object), giải OEM
│       ├── commands.rs        # + 9 lệnh, forward tools-changed/tool-run, set_title, toast, diagnostics_copy(tool)
│       └── main.rs            # spawn task công cụ trên Windows; SharedFeatures
├── src/
│   ├── screens/Home.svelte    # + mục Công cụ, Đang chạy, thông báo, ghim
│   ├── screens/Tools.svelte   # mới
│   ├── screens/Runs.svelte    # mới
│   ├── components/ToolCard.svelte, ToolIcon.svelte   # mới
│   ├── App.svelte, app.css    # --accent, tiêu đề
│   └── lib/ipc.ts, messages.ts, search.ts (mới)
└── tests/search.test.ts, messages.test.ts
```

**Structure Decision**: Giữ cấu trúc 004. Đọc cấu hình, sắp xếp, dựng lệnh và quản lý lần chạy nằm trong
`polym-core` để test không cần Windows. Chỉ `CreateProcess`, job object, đọc file và giải OEM nằm ở `src-tauri`,
sau trait. Task công cụ tách khỏi supervisor và task ổ mạng, chỉ đọc `watch::Receiver<DrivesSnapshot>` và
`watch::Receiver<Snapshot>` (lấy email).

## Complexity Tracking

Không có vi phạm constitution.
