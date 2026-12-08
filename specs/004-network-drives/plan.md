# Implementation Plan: Ổ mạng tự động

**Branch**: `004-network-drives` | **Date**: 2026-12-09 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/004-network-drives/spec.md`

## Summary

Launcher là client của gateway 001; `GET /smb-credential` đã có và đã trả `ip`. Không sửa gateway, không sửa
server.

- **Credential**: mỗi lần vào `Connected`, task ổ mạng gọi private `GET /smb-credential`, ghi credential kiểu
  domain (target `<ip>`, user `polym`) bằng `CredWriteW`, nhớ `ip` trong `settings.json`. Lấy thất bại thì gắn
  bằng credential đã lưu; sai mật khẩu thì lấy lại và thử đúng một lần (R2, R3).
- **Gắn ổ**: API Win32 (`WNetAddConnection2W` bền vững, `WNetCancelConnection2W` không ép) qua `windows-sys`,
  trong user context; không gọi `net use`/`cmdkey` để mật khẩu không vào argv và mã lỗi không bị dịch (R1).
- **Reconcile**: hàm thuần trong `polym-core` quyết định giữ, gắn, gắn lại, hay báo trùng ký tự cho từng ổ; không
  bao giờ gỡ ổ không phải `\\<ip>\polym-*` (R6). Chạy khi vào `Connected` và khi người dùng bấm (R7); thử lại
  tối đa 30 s khi không tới được máy chủ.
- **Vùng Intranet**: khoá `HKCU\…\ZoneMap\Ranges\Polym` với `:Range=<ip>`, `file=1` (R4, chưa xác minh, có
  fallback). Nhãn ổ qua `MountPoints2` (R5).
- **Giao diện**: mục "Ổ mạng" trên thanh điều hướng, thẻ ở Trang chủ, phần ổ trên thanh trạng thái, 9 mã lỗi mới
  với câu tiếng Việt.
- **Gỡ cài đặt**: hook NSIS gọi `polym-launcher.exe --cleanup-drives` (R10).
- **Fedora**: không có phần ổ (Clarify Q1).

**Lệch spec cần chốt**: Edge Case "launcher chạy bằng quyền quản trị vẫn gắn ổ cho phiên thường" không làm được
nếu không có admin (R9). Plan thay bằng: báo `DRIVE_ELEVATED`, không gắn ổ.

Chi tiết quyết định ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5.

**Primary Dependencies**:
- Có sẵn: `tauri` 2, `tauri-plugin-opener`, `reqwest`, `serde`, `tokio`, `zeroize`, `wiremock`, `ErrorPanel`.
- Mới: `windows-sys` (trực tiếp ở `src-tauri`, chỉ `cfg(windows)`; features `Win32_NetworkManagement_WNet`,
  `Win32_Security_Credentials`, `Win32_System_Registry`, `Win32_Security`, `Win32_System_Threading`,
  `Win32_Storage_FileSystem`, `Win32_Foundation`). Đã có trong cây dependency của Tauri.

**Storage**:
- Windows Credential Manager: một credential domain target `<ip>`.
- `settings.json`: thêm `drives.letters`, `drives.server_ip`.
- Registry HKCU: `Network\<ký tự>` (do Windows ghi), `ZoneMap\Ranges\Polym`, `MountPoints2\##<ip>#polym-*`.

**Testing**: `cargo test` — wiremock cho `smb_credential`; reconcile, bảng lỗi, worker (thử lại, lấy lại
credential một lần, trạng thái chờ mạng), dọn khi gỡ: tất cả với `FakeDriveOs`, viết test trước; quét log với
mật khẩu Samba mẫu. `#[ignore]` test chạm Windows thật ở `src-tauri`. `vitest` cho câu lỗi mới. E2E thủ công
theo [quickstart.md](./quickstart.md) trên server thật (chỉ đọc; `smb-rotate` do admin chạy).

**Target Platform**: Windows 10 22H2 / 11 x64. Fedora 41+: ẩn tính năng.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung.

**Performance Goals**: ba ổ sẵn sàng ≤ 30 s sau khi vào `Connected` (SC-001); kiểm ổ khi mọi thứ đã đúng
không gỡ/gắn gì và xong < 1 s; truy cập thử gốc ổ timeout 5 s, chạy ngoài luồng async.

**Constraints**:
- Bộ cài ≤ 15 MB (hiện 4,15 MiB), RAM `polym-launcher.exe` idle ≤ 80 MB.
- Mật khẩu Samba là `Secret`: không vào log, file, `DiagnosticBundle`, argv (FR-002, SC-006).
- Không gọi gì khi chưa `Connected` (FR-015). Không ép gỡ ổ (FR-023). Không đụng ổ/credential/zone không do
  launcher thêm (FR-013, FR-016, FR-018).

**Scale/Scope**: 15–50 user; 1 màn mới, 1 mục điều hướng, 1 thẻ Trang chủ, 9 mã lỗi, 5 lệnh IPC, 1 cờ CLI.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | `windows-sys` đã có trong cây (Tauri); không thêm tiến trình con, không poll định kỳ. Đo bộ cài và RAM như 003 | PASS |
| II. Đặc quyền tối thiểu | Gắn ổ, credential, registry đều HKCU/user context; elevated thì từ chối gắn (R9) thay vì cần `EnableLinkedConnections` ở HKLM. API Win32 thay `net use`/`cmdkey`, cùng user context | PASS |
| III. PAT chỉ trên server | Chỉ gọi private `/smb-credential` | PASS |
| IV. Danh tính = NetBird | Gateway suy người gọi từ IP peer; credential Samba dùng chung theo D10 | PASS |
| V. Chỉ qua VPN | Chỉ lấy credential và gắn ổ khi `Connected`; Samba chặn từ LAN (S5) | PASS |
| VI. Nguồn tin cậy | Không tải, không cài gì | PASS (N/A) |
| VII. Tra `/netbird-docs` | Không gọi API/CLI NetBird mới. Hành vi Windows chưa xác minh (R4 zone, R5 nhãn, R8 nhóm bảo mật) ghi rõ và có fallback | PASS |
| VIII. Người không rành | 9 câu lỗi tiếng Việt ([contracts/ui-screens.md](./contracts/ui-screens.md)), mọi lỗi có "Thử lại" và "Copy thông tin gửi admin" kèm mã Windows gốc | PASS |
| IX. Windows trước | Logic sau trait `DriveOs` trong `polym-core`; bản Windows ở `src-tauri`; Fedora ẩn có chủ đích (Clarify Q1) | PASS |
| X. Test-first | Test viết và fail trước: client `smb_credential`, reconcile, bảng lỗi Win32, worker, dọn khi gỡ. Không có parser NetBird mới. E2E trên server thật (TODO(STAGING_SERVER) như 003) | PASS |
| Log không chứa secret | Mật khẩu Samba là `Secret`; mở rộng `redaction.rs` quét log và gói chẩn đoán | PASS |
| Thay đổi server thật | Không có | PASS (N/A) |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: contracts chỉ dùng một endpoint gateway có sẵn, một crate mới đã nằm trong cây, mọi
ghi hệ thống ở HKCU/Credential Manager của người dùng. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/004-network-drives/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── drive-os.md          # smb_credential, trait DriveOs, Worker/Handle, cleanup
│   ├── tauri-ipc.md         # sự kiện drives-changed, 5 lệnh, cờ --cleanup-drives
│   └── ui-screens.md        # màn Ổ mạng, thẻ Trang chủ, thanh trạng thái, câu lỗi
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
crates/polym-core/
├── src/
│   ├── error.rs               # + 9 mã SMB_*/DRIVE_*
│   ├── private.rs             # + smb_credential, SmbCredential
│   ├── diag.rs                # + dòng ổ/máy chủ/mã Windows
│   └── drives/                # mới
│       ├── mod.rs             # DriveKind, DriveStatus, DrivesSnapshot, trait DriveOs, LetterState
│       ├── reconcile.rs       # quyết định Keep/Map/Remap/Taken
│       ├── errors.rs          # mã Win32 → LauncherError (R8)
│       ├── worker.rs          # theo dõi Snapshot, thử lại, lấy lại credential, DrivesHandle
│       └── cleanup.rs         # dọn khi gỡ cài đặt
└── tests/
    ├── private_client.rs      # + smb_credential (test-first)
    ├── drives_reconcile.rs    # test-first
    ├── drive_errors.rs        # test-first
    ├── drives_worker.rs       # test-first, tokio time pause + fake
    ├── drives_cleanup.rs      # test-first
    ├── redaction.rs           # + mật khẩu Samba
    └── support/               # + FakeDriveOs, FakePrivate::smb_credential
launcher/
├── src-tauri/
│   ├── Cargo.toml             # + windows-sys (cfg(windows))
│   ├── tauri.conf.json        # + nsis.installerHooks
│   ├── windows/hooks.nsh      # mới: NSIS_HOOK_PREUNINSTALL → --cleanup-drives
│   └── src/
│       ├── drives_win.rs      # mới: WinDriveOs
│       ├── settings.rs        # + drives.letters, drives.server_ip
│       ├── commands.rs        # + 5 lệnh, forward drives-changed, diagnostics_copy(drive)
│       └── main.rs            # + --cleanup-drives trước single-instance; spawn worker trên Windows
├── src/
│   ├── screens/Home.svelte    # + mục "Ổ mạng", thẻ Trang chủ
│   ├── screens/Drives.svelte  # mới
│   ├── components/DriveCard.svelte, StatusBar.svelte
│   └── lib/messages.ts, ipc.ts
└── tests/messages.test.ts     # + 9 mã mới
```

**Structure Decision**: Giữ cấu trúc 002/003. Quyết định gắn/gỡ, thử lại, lấy lại credential và dịch lỗi nằm
trong `polym-core` để test không cần Windows. Chỉ lời gọi Win32 nằm ở `src-tauri`, sau trait `DriveOs`. Task ổ
mạng tách khỏi supervisor, chỉ đọc `watch::Receiver<Snapshot>`.

## Complexity Tracking

Không có vi phạm constitution.
