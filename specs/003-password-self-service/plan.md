# Implementation Plan: Tự đổi và đặt lại mật khẩu

**Branch**: `003-password-self-service` | **Date**: 2026-12-07 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/003-password-self-service/spec.md`

## Summary

Launcher là client thuần của gateway 001 (đã chạy trên server). Không sửa gateway.

- **Khoá khôi phục**: khi supervisor vào `Connected`, một task nền gọi private `GET /me`, nhớ tài khoản cuối
  (email, idp, role) vào `settings.json`, và nếu tài khoản là local, role `user`, máy chưa có khoá cho email đó
  thì gọi `POST /recovery/enroll {device_id}` rồi cất khoá vào kho bí mật của hệ điều hành (crate `keyring`,
  một mục `Polym/recovery` chứa mọi tài khoản của máy). Lỗi chỉ ghi log.
- **Mã máy**: UUID v4 sinh một lần, lưu trong `%LOCALAPPDATA%\Polym\settings.json` (thư mục này không bị
  bộ gỡ cài NSIS xoá).
- **Đặt lại**: đang `Connected` thì private `POST /password/reset`; không thì onboard
  `POST /polym/onboard/password/reset` với email, mã máy, khoá. Private trả `UNKNOWN_PEER` hoặc lỗi mạng thì
  rơi sang đường khoá (FR-023). `INVALID_KEY` thì xoá khoá cục bộ để lần kết nối sau đăng ký lại (FR-006).
- **Sau khi đổi**: supervisor chạy `netbird down` (nếu đang kết nối) rồi `up`, màn chờ đăng nhập nhắc dùng
  mật khẩu mới. Hành vi NetBird sau khi đổi mật khẩu chưa xác minh (S4); E2E đóng S4.
- **Giao diện**: màn mới "Đặt lại mật khẩu" (lối vào "Quên mật khẩu?" từ Chào, Chờ đăng nhập, Lỗi đăng
  nhập; Clarify Q1), mục "Tài khoản" trên panel chính.

Chi tiết quyết định ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5.

**Primary Dependencies**:
- Có sẵn: `tauri` 2, `reqwest`, `serde`, `tokio`, `zeroize`, `polym-pwpolicy`, `PolicyList`, `wiremock`.
- Mới: `keyring` 4.2 (chỉ store Windows native và Secret Service qua zbus), `uuid` (feature `v4`).

**Storage**:
- Kho bí mật hệ điều hành: một mục `Polym/recovery`, giá trị JSON các cặp (email, khoá).
- `settings.json` (đã có, 002): thêm `device_id`, `last_account`.

**Testing**: `cargo test` (wiremock cho client gateway; supervisor với fake trait; serialize kho khoá; quét
log), `vitest` cho bảng câu lỗi mới. E2E thủ công trên server thật bằng tài khoản local test (Clarify Q2).

**Target Platform**: Windows 10 22H2 / 11 x64; Fedora 41+ (cần dịch vụ Secret Service, ví dụ GNOME Keyring).

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung.

**Performance Goals**: đặt lại xong trong ≤ 20 s phía launcher (gateway có thể chờ tới 10 s kiểm khoá);
SC-001 < 2 phút toàn luồng.

**Constraints**:
- Bộ cài ≤ 15 MB (hiện 3,98 MiB), RAM `polym-launcher.exe` idle ≤ 80 MB.
- Khoá, mật khẩu mới không vào log, file, `DiagnosticBundle` (FR-003, FR-018, SC-004).
- Địa chỉ gateway private cố định lúc build (`POLYM_PRIVATE_BASE`, mặc định `http://100.89.253.110:7000`).

**Scale/Scope**: 15–50 user; 1 màn mới, 1 mục panel, 4 mã lỗi mới.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | `keyring` dùng API hệ điều hành (Windows: Credential Manager qua `windows-sys`, đã có trong cây dependency của Tauri); `uuid` nhỏ. CI đo bộ cài như 002. Không thêm tiến trình, không thêm poll | PASS |
| II. Đặc quyền tối thiểu | Kho bí mật và `settings.json` theo người dùng hiện tại. Không gọi helper | PASS |
| III. PAT chỉ trên server | Không gọi management. Mọi thao tác qua gateway | PASS |
| IV. Danh tính = NetBird | Đang kết nối: gateway suy danh tính từ IP peer. Đổi mật khẩu bằng admin CLI của NetBird phía gateway. Không session riêng | PASS |
| V. Chỉ qua VPN | Private chỉ gọi khi `Connected`. Ngoài VPN chỉ dùng `/polym/onboard/password/reset` | PASS |
| VI. Nguồn tin cậy | Không tải hay cài gì | PASS (N/A) |
| VII. Tra `/netbird-docs` | Launcher không gọi API NetBird mới; chỉ `down`/`up` đã dùng ở 002. Hành vi sau khi đổi mật khẩu (S4) ghi "chưa xác minh", fallback là đi theo `classify` như mọi lần `up` | PASS |
| VIII. Người không rành | Câu chữ trong `contracts/ui-screens.md`; mọi lỗi có "Thử lại" và "Copy thông tin gửi admin" | PASS |
| IX. Windows trước | Kho khoá sau trait `MachineStore` trong `polym-core`; cài đặt bằng `keyring` ở `src-tauri`. Fedora không có Secret Service thì coi như không có khoá (spec Edge Cases) | PASS |
| X. Test-first | Test viết trước cho client gateway (wiremock), sinh và giữ `device_id`, nhánh supervisor mới (fake), serialize kho khoá. E2E trên server thật bằng tài khoản test (TODO(STAGING_SERVER), Clarify Q2) | PASS |
| Log không chứa secret | Khoá là `Secret`; test quét log và gói chẩn đoán với khoá và mật khẩu mẫu | PASS |
| CI | Workflow `launcher.yml` có sẵn; Fedora không cần gói build mới (zbus thuần Rust) | PASS |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: data-model và contracts chỉ dùng 4 endpoint gateway đã có ở 001 và 2 crate mới
nêu trên. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/003-password-self-service/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── gateway-client.md     # cách launcher gọi /me, enroll, 2 đường reset; bảng dịch lỗi
│   ├── tauri-ipc.md          # lệnh, trường snapshot thêm so với 002
│   └── ui-screens.md         # màn Đặt lại, mục Tài khoản, câu lỗi mới
└── tasks.md                  # /speckit-tasks
```

### Source Code (repository root)

```text
crates/polym-core/
├── Cargo.toml                 # + uuid
├── src/
│   ├── site.rs                # + private_base (POLYM_PRIVATE_BASE)
│   ├── error.rs               # + INVALID_KEY, ADMIN_RESET_FORBIDDEN, NOT_LOCAL_USER, NO_RECOVERY_KEY
│   ├── onboard.rs             # + password_reset (đường khoá)
│   ├── private.rs             # mới: trait Private + client: me, enroll, password_reset
│   ├── recovery.rs            # mới: trait MachineStore, RecoveryEntries (JSON), new_device_id
│   └── flow/
│       ├── state.rs           # + AppState::Reset, Notice::PasswordChanged, Snapshot.account
│       └── supervisor.rs      # + enroll khi Connected, ResetOpen/ResetCancel/PasswordChanged, Handle::password_reset
└── tests/
    ├── private_client.rs      # wiremock (test-first)
    ├── onboard_client.rs      # + password_reset
    ├── recovery_store.rs      # serialize, giới hạn, device_id (test-first)
    ├── password_flow.rs       # supervisor + fake (test-first)
    ├── redaction.rs           # + khoá, mật khẩu mới
    └── support/               # + FakePrivate, FakeStore
launcher/
├── src-tauri/
│   ├── Cargo.toml             # + keyring
│   └── src/
│       ├── keystore.rs        # mới: MachineStore = keyring + settings
│       ├── settings.rs        # + device_id, last_account
│       └── commands.rs        # + reset_open, reset_cancel, reset_options, password_reset
├── src/
│   ├── screens/ResetPassword.svelte   # mới
│   ├── screens/Welcome.svelte, LoggingIn.svelte, ErrorScreen.svelte  # + "Quên mật khẩu?"
│   ├── screens/Home.svelte    # + mục Tài khoản
│   └── lib/messages.ts, ipc.ts
└── tests/messages.test.ts     # + mã mới
```

**Structure Decision**: Giữ cấu trúc của 002. Logic chọn đường, đăng ký khoá và dịch lỗi nằm trong
`polym-core` để test không cần WebView. Chỉ phần chạm hệ điều hành (`keyring`, file `settings.json`) nằm ở
`src-tauri`, sau trait `MachineStore`.

## Complexity Tracking

Không có vi phạm constitution.
