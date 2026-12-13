# Implementation Plan: Launcher tự cập nhật

**Branch**: `008-launcher-self-update` | **Date**: 2026-12-13 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/008-launcher-self-update/spec.md`

## Summary

Sửa launcher và `polym-core`, thêm script phát hành. Không sửa gateway hay server (route `/release` của 001 đã phục
vụ manifest và gói, có `Range`).

- **Kiểm tra**: task `polym-core::update` đọc `GET /release` khi `Connected` lần đầu, mỗi 6 giờ, và khi bấm "Kiểm tra
  cập nhật" ở màn Tài khoản. Hàm thuần `decide` chọn Optional / Required / UpToDate / NoPackage, không bao giờ hạ
  (R3, R4).
- **Tải nền**: thấy bản mới thì tải vào `%LOCALAPPDATA%\Polym\updates\<v>\` bằng `Range`, tải tiếp sau khi ngắt, kiểm
  chữ ký ngay bằng `minisign-verify` với khoá công khai gắn trong launcher (R5, R6).
- **Cài**: `tauri-plugin-updater` chỉ ở bước cuối: `check()` rồi `install(bytes)` (plugin verify lại), NSIS passive,
  per-user, không UAC, tự mở lại. Hook gỡ ổ của 004 bỏ qua khi cập nhật (R1, R7).
- **Bắt buộc**: màn khoá toàn cửa sổ, backend chặn lệnh chạy công cụ/gửi file, tắt nhận file tạm thời (R8).
- **Fedora**: chỉ thông báo; "Tải bản mới" mở RPM trên gateway bằng trình duyệt (R10).
- **Phát hành**: `scripts/release.ps1` trên máy dev: build với khoá riêng có mật khẩu, sinh và kiểm manifest bằng code
  của launcher, `scp` lên thư mục release, manifest chép sau cùng (R11).

Chi tiết ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5. PowerShell 5.1 cho script phát hành.

**Primary Dependencies**:
- Có sẵn: `tokio`, `reqwest` 0.12 (`rustls-tls`, `stream`), `serde`, `time`, `tauri` 2, `tauri-plugin-opener`,
  `tauri-plugin-notification`, `PrivateClient`, `ErrorPanel`, `ConfirmDialog`, `RunRegistry`, `TransferHandle`.
- Mới: `tauri-plugin-updater` 2 (`default-features = false`, `rustls-tls`; chỉ Windows), `minisign-verify`, `semver`
  (cả hai đã nằm trong cây dependency của plugin). Gateway không đổi.

**Storage**: `%LOCALAPPDATA%\Polym\updates\<version>\`; `settings.json` thêm `updated_from`; khoá riêng ở
`%USERPROFILE%\.polym\updater.key` trên máy dev (ngoài repo).

**Testing**: `cargo test`. Test viết trước (hiến chương X áp dụng cho phần rủi ro tương đương: gói cài trên mọi máy):
`parse`/`build`/`decide` theo bảng ở [update-core.md](./contracts/update-core.md), `verify` với fixture khoá test,
khoá công khai trùng `tauri.conf.json`, task với fake `UpdateSource`/`UpdateOs`/`Installer` (tải tiếp, 200 thay 206,
chữ ký sai, hết chỗ, lịch 6 giờ), chặn lệnh khi bắt buộc. `vitest`: câu chữ. E2E thủ công theo
[quickstart.md](./quickstart.md).

**Target Platform**: Windows 10 22H2 / 11 x64 (đủ tính năng). Fedora 41+: chỉ thông báo.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung + script phát hành.

**Performance Goals**: từ "Cập nhật ngay" tới khi mở lại < 2 phút (SC-003; gói ~5 MiB, thường đã tải sẵn).
Kiểm tra chỉ 1 request nhỏ mỗi 6 giờ.

**Constraints**:
- Bộ cài ≤ 15 MB (hiện 5,23 MiB, ước tính +0,2–0,4 MiB); RAM `polym-launcher.exe` idle ≤ 80 MB (hiện 11,0 MB).
- Không cài gói chưa verify; plugin verify lần hai trước khi chạy bộ cài.
- Khoá riêng và mật khẩu không vào repo, log, CI, server.
- Không hạ phiên bản; manifest hỏng không khoá người dùng.

**Scale/Scope**: 15–50 máy; 1 module core mới; 6 lệnh IPC + 1 sự kiện; 5 mã lỗi; 1 hộp thoại, 1 màn khoá, khối mới
ở Tài khoản và StatusBar; 1 script phát hành + 1 example Rust.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | 1 plugin không `zip`, ước tính +0,2–0,4 MiB; task ngủ 6 giờ; đo ở E2E | PASS |
| II. Đặc quyền tối thiểu | NSIS `currentUser` → `RequestExecutionLevel user`, không UAC (R7) | PASS |
| III. PAT chỉ trên server | Không dùng PAT; `/release` là route private sẵn có | PASS |
| IV. Danh tính = NetBird | Gateway xác định người gọi theo IP như mọi route private | PASS |
| V. Chỉ qua VPN | Manifest và gói chỉ qua gateway private trên `wt0`; không mở cổng mới | PASS |
| VI. Nguồn tin cậy | Chữ ký Tauri updater kiểm hai lần (core sau khi tải, plugin trước khi cài); sai thì xoá và từ chối | PASS |
| VII. Tra `/netbird-docs` | Không gọi NetBird. Trường `fedora`, cờ `/UPDATE` + khởi động lại và `$UpdateMode` đã xác minh trong mã nguồn plugin/template (R2, R7); E2E kiểm hành vi thật | PASS |
| VIII. Người không rành | Một nút chính mỗi màn ("Cập nhật ngay" / "Cập nhật"); 5 câu lỗi tiếng Việt, "Thử lại", "Copy thông tin gửi admin" | PASS |
| IX. Windows trước | Đủ trên Windows; Fedora chỉ thông báo có chủ đích (Clarifications Q3); `Installer`/`UpdateOs` là trait trong core | PASS |
| X. Test-first | Manifest, quyết định, chữ ký, tải tiếp test trước | PASS |
| Spike chặn feature | Không có spike mở gắn với 008 | PASS |
| Log không chứa secret | Không log khoá/mật khẩu; lỗi reqwest `without_url()` | PASS |
| Thay đổi server thật | Chỉ thêm file vào thư mục release qua ACL sẵn có; manifest cũ được giữ để rollback | PASS |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: contracts không thêm route mạng nào, không tiến trình elevated; khoá riêng chỉ nằm trên
máy dev. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/008-launcher-self-update/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── update-manifest.md   # manifest.json
│   ├── update-core.md       # hàm thuần, trait, task, bảng test
│   ├── tauri-ipc.md         # update-changed, 6 lệnh, lệnh bị chặn
│   ├── ui-screens.md        # hộp thoại, màn khoá, Tài khoản, StatusBar
│   └── release-script.md    # scripts/release.ps1
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
crates/polym-core/
├── Cargo.toml                 # + semver, minisign-verify
├── src/
│   ├── error.rs               # + 5 mã UPDATE_*
│   ├── private.rs             # impl UpdateSource (GET /release, HEAD/GET có Range)
│   ├── diag.rs                # + update_line
│   └── update/                # mới
│       ├── mod.rs             # UpdateView, Target, trait UpdateSource/UpdateOs/Installer, UpdateHandle
│       ├── manifest.rs        # parse, build, decide
│       ├── verify.rs          # verify, UPDATE_PUBKEY
│       ├── download.rs        # tải tiếp vào updates\<v>\, dọn bản cũ
│       └── worker.rs          # lịch kiểm, tải nền, install
├── examples/release_manifest.rs   # dùng bởi scripts/release.ps1
└── tests/
    ├── update_manifest.rs     # test-first
    ├── update_decide.rs       # test-first
    ├── update_verify.rs       # test-first + so khoá với tauri.conf.json
    ├── update_worker.rs       # test-first, fake
    ├── fixtures/update/       # khoá công khai test, file mẫu, chữ ký
    └── support/               # + FakeUpdateSource, FakeUpdateOs, FakeInstaller
launcher/
├── src-tauri/
│   ├── Cargo.toml             # + tauri-plugin-updater (cfg windows)
│   ├── tauri.conf.json        # plugins.updater { pubkey, endpoints, windows.installMode: passive }
│   ├── windows/hooks.nsh      # bỏ qua --cleanup-drives khi $UpdateMode = 1
│   └── src/
│       ├── update_win.rs      # mới: Installer qua plugin, UpdateOs (GetDiskFreeSpaceExW dùng chung 006)
│       ├── settings.rs        # + updated_from
│       ├── commands.rs        # + 6 lệnh, chặn 5 lệnh khi bắt buộc, diagnostics_copy(update)
│       └── main.rs            # spawn task update; plugin updater trên Windows; just_updated lúc khởi động
├── src/
│   ├── App.svelte             # màn khoá, hộp thoại bản mới, toast "Đã cập nhật"
│   ├── components/UpdateDialog.svelte, StatusBar.svelte   # mới / sửa
│   ├── screens/UpdateRequired.svelte   # mới
│   ├── screens/Home.svelte    # khối phiên bản ở màn Tài khoản
│   └── lib/ipc.ts, messages.ts, update.svelte.ts (mới)
└── tests/update.test.ts
scripts/release.ps1            # mới
```

**Structure Decision**: Giữ cấu trúc 004–006. Quyết định, chữ ký, tải tiếp và lịch nằm trong `polym-core` để test bằng
fake và thư mục tạm. `src-tauri` chỉ giữ phần gắn với plugin updater, dung lượng đĩa và thoát app. Task cập nhật tách
khỏi supervisor, chỉ đọc `watch::Receiver<Snapshot>`.

## Complexity Tracking

Không có vi phạm constitution.
