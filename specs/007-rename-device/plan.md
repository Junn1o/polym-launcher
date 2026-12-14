# Implementation Plan: Đổi tên máy

**Branch**: `007-rename-device` | **Date**: 2026-12-14 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/007-rename-device/spec.md`

## Summary

Sửa launcher và `polym-core`; thêm crate quy tắc tên `polym-names` và binary `polym-helper.exe`. Không sửa gateway hay
server: `PUT /peer-name` (từ 001) đã đổi tên peer, từ chối tên trùng (409 `NAME_TAKEN`) và giữ cờ của peer (R1).

- **Tên trong mạng** (P1): launcher gọi `PUT /peer-name`; tên hiện tại lấy từ `peer_name` của `GET /me`; thanh trạng
  thái vẫn lấy từ `fqdn` của `netbird status` (R1, R2).
- **Quy tắc tên**: crate thuần `polym-names` (mạng, Windows NetBIOS, Linux, gợi ý bỏ dấu) dùng chung cho UI (qua IPC
  `rename_check`), core và helper (R3).
- **Tên máy Windows** (P2): `polym-helper.exe rename-computer <name>`, manifest `requireAdministrator`, chạy bằng
  `ShellExecuteExW runas` (một UAC), tự kiểm lại tên và domain, gọi `SetComputerNameExW`. Tên chờ đọc từ
  `NV Hostname`; khởi động lại bằng `shutdown /r` sau hai lần xác nhận (R4–R7).
- **Đồng bộ**: đổi tên máy thành công và đang Connected thì đổi tên trong mạng thành chữ thường; lỗi đồng bộ báo riêng
  (R8).
- **Fedora** (P3): `pkexec hostnamectl set-hostname`, không cần helper (R9).
- **Đóng gói**: helper là `externalBin` chỉ trong `tauri.windows.conf.json` (R10).

Chi tiết ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5.

**Primary Dependencies**:
- Có sẵn: `windows-sys` (thêm feature `Win32_NetworkManagement_NetManagement`, `Win32_UI_Shell`,
  `Win32_System_SystemInformation` nếu chưa bật), `reqwest`, `tokio`, `PrivateClient`, `ErrorPanel`, `ConfirmDialog`,
  `PolicyList`, `Snapshot`/supervisor, cờ `[features] rename_desktop`.
- Mới: crate nội bộ `polym-names` (không dependency), crate nội bộ `polym-helper` (`windows-sys`, `polym-names`).
  Không thêm dependency ngoài.

**Storage**: không có. Tên chờ hiệu lực đọc từ registry Windows; `AccountInfo` trong `settings.json` thêm `peer_name`
(`serde(default)`).

**Testing**: `cargo test`. Test viết trước cho bảng quy tắc tên (SC-002), `rename_network`/`rename_host` với fake
`HostOs`/`Private` (huỷ UAC không gọi gateway, đồng bộ lỗi không làm hỏng kết quả đổi tên máy), client `rename_peer`
với wiremock, phân tích tham số và mã thoát của helper. `vitest`: câu lỗi. E2E thủ công theo
[quickstart.md](./quickstart.md) (đổi tên máy thật, UAC, khởi động lại).

**Target Platform**: Windows 10 22H2 / 11 x64 (đủ tính năng). Fedora 41+: đổi hostname qua polkit.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung + binary nâng quyền.

**Performance Goals**: đổi tên trong mạng < 30 s từ lúc mở màn (SC-001), gateway trả trong < 2 s; danh bạ máy khác
thấy tên mới ≤ 1 phút (cache danh bạ 30 s của 006).

**Constraints**:
- Launcher không bao giờ elevated; đúng một UAC mỗi lần đổi tên Windows (SC-003).
- Huỷ UAC/polkit hoặc lỗi tên máy không thay đổi gì (FR-017).
- Bộ cài ≤ 15 MB (hiện 5,23 MiB, helper ước tính +0,15–0,3 MB); RAM launcher idle ≤ 80 MB (không có task nền mới).

**Scale/Scope**: 15–50 máy; 2 crate mới (nhỏ); 1 module core; 5 lệnh IPC; 6 mã lỗi; 1 màn mới.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | Helper chỉ `windows-sys`; không task nền; đo bộ cài ở E2E | PASS |
| II. Đặc quyền tối thiểu | UAC chỉ qua `polym-helper.exe`, chỉ lệnh `rename-computer` (một trong ba lệnh được phép). Launcher không elevated. Fedora dùng polkit hệ thống theo design 3.10 | PASS |
| III. PAT chỉ trên server | Đổi tên peer qua gateway (gateway giữ PAT) | PASS |
| IV. Danh tính = NetBird | Gateway xác định peer theo IP nguồn; chỉ đổi được chính máy gọi | PASS |
| V. Chỉ qua VPN | Chỉ dùng route private sẵn có trên `wt0` | PASS |
| VI. Nguồn tin cậy | Helper nằm trong bộ cài đã ký updater của 008; không tải gì thêm | PASS |
| VII. Tra `/netbird-docs` | Đã tra (`manage/dns`, `accounts`). Hai hành vi chưa xác minh có fallback: tốc độ `fqdn` đổi (R2), NetBird có đổi tên theo hostname sau khởi động lại không (R8) | PASS |
| VIII. Người không rành | Mỗi thẻ một nút chính; gợi ý tên hợp lệ một cú bấm; 6 câu lỗi tiếng Việt, "Thử lại", "Copy thông tin gửi admin" | PASS |
| IX. Windows trước | Đủ trên Windows; Fedora tương đương (không có bước khởi động lại); `HostOs` là trait trong core | PASS |
| X. Test-first | Quy tắc tên, orchestration, client, helper test trước | PASS |
| Spike chặn feature | Không có spike mở gắn với 007 | PASS |
| Log không chứa secret | Chỉ ghi tên máy và mã lỗi | PASS |
| Thay đổi server thật | Không có | PASS |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: contracts chỉ thêm một tiến trình elevated (helper, lệnh cho phép), không thêm route mạng,
helper kiểm lại đầu vào. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/007-rename-device/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── rename-core.md    # polym-names, polym-core::rename, bảng test
│   ├── helper-cli.md     # polym-helper.exe: tham số, mã thoát
│   ├── tauri-ipc.md      # 5 lệnh
│   └── ui-screens.md     # màn "Đổi tên", câu lỗi
└── tasks.md              # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                     # + members crates/polym-names, helper
crates/polym-names/            # mới: check, suggest, sync_name + test bảng
helper/                        # mới: polym-helper (chỉ Windows)
├── Cargo.toml
├── build.rs                   # /MANIFEST:EMBED, /MANIFESTUAC requireAdministrator
└── src/main.rs                # rename-computer: kiểm tên, NetGetJoinInformation, SetComputerNameExW
crates/polym-core/
├── src/
│   ├── error.rs               # + 6 mã
│   ├── recovery.rs            # AccountInfo + peer_name
│   ├── private.rs             # WireMe + peer_name; Private::rename_peer (PUT /peer-name)
│   ├── diag.rs                # + rename_line
│   └── rename/mod.rs          # mới: HostOs, RenameView, rename_network, rename_host
└── tests/
    ├── rename.rs              # test-first, fake HostOs/Private
    ├── private_rename.rs      # test-first, wiremock
    └── support/               # + FakeHostOs, Private fake thêm rename_peer
launcher/
├── package.json               # + script helper
├── src-tauri/
│   ├── tauri.windows.conf.json   # mới: externalBin, beforeBuild/DevCommand chạy helper
│   ├── binaries/              # gitignore: polym-helper-x86_64-pc-windows-msvc.exe
│   └── src/
│       ├── rename_win.rs      # mới: HostOs (GetComputerNameExW, NV Hostname, NetGetJoinInformation, ShellExecuteExW, shutdown)
│       ├── rename_linux.rs    # mới: HostOs (/proc/sys/kernel/hostname, pkexec hostnamectl)
│       ├── commands.rs        # + 5 lệnh rename_*, diagnostics_copy(rename)
│       └── main.rs            # đăng ký lệnh
├── src/
│   ├── screens/Rename.svelte  # mới
│   ├── screens/Home.svelte    # mục điều hướng "Đổi tên"
│   └── lib/ipc.ts, messages.ts
└── tests/rename.test.ts
.github/workflows/launcher.yml # Windows: npm run helper trước clippy/test; test -p polym-names, -p polym-helper
docs/design.md                 # 3.10: SetComputerNameExW thay Rename-Computer; helper chỉ có rename-computer
```

**Structure Decision**: Giữ cấu trúc 004–008. Quy tắc tên là crate thuần như `polym-pwpolicy` để helper không kéo
`polym-core`. Orchestration (ai gọi trước, khi nào đồng bộ) nằm trong `polym-core` để test bằng fake; `src-tauri` chỉ
giữ phần gọi Win32/pkexec. Helper ở `helper/` theo `docs/design.md` 6.3.

## Complexity Tracking

Không có vi phạm constitution.
