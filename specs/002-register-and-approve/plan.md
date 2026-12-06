# Implementation Plan: Đăng ký bằng lời mời và tự duyệt tài khoản

**Branch**: `002-register-and-approve` | **Date**: 2026-12-06 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/002-register-and-approve/spec.md`

## Summary

Feature launcher đầu tiên. Dựng app Tauri 2 (Rust + Svelte 5) với phần tối thiểu của luồng kết nối NetBird:
state machine khởi động, chạy `netbird up` ở user context, poll `netbird status --json`, nhận diện chờ duyệt
và bị khoá (Clarify Q1). Trên khung đó:

- **Đăng ký bằng lời mời**: tách và kiểm mã, gọi thẳng `GET/POST /api/users/invites/{token}[/accept]` của
  management (không PAT, spike S1), kiểm mật khẩu khi gõ bằng crate policy dùng chung với gateway, rồi tự
  chạy luồng kết nối.
- **Tự duyệt**: khi `classify` ra `Pending` (hoặc tín hiệu không rõ mà `/pending` không rỗng, Clarify Q2),
  hiện danh sách từ gateway onboard, duyệt qua `POST /polym/onboard/approve`, rồi chạy lại `up` trong tối đa
  30 s.
- **Mục "Duyệt TK"** trên panel tối thiểu, hiện theo cờ `approve_pending` đọc qua `FeatureSource`, mặc định
  bật (Clarify Q3).

Logic rủi ro nằm trong `crates/polym-core` và test bằng `cargo test` không cần WebView. Chi tiết quyết định
ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (workspace edition 2024, máy dev 1.100). TypeScript 5 + Svelte 5 cho UI.

**Primary Dependencies**:
- App: `tauri` 2, plugin `single-instance`, `opener`, `clipboard-manager`.
- Core: `tokio` (process, time, sync), `reqwest` (rustls, json), `serde`/`serde_json`, `url`, `time`
  (RFC 3339), `zeroize`, `thiserror`, `tracing` + `tracing-appender`, `async-trait`.
- Dùng lại: `crates/polym-toolcfg` (đọc `[features]`). Crate mới `crates/polym-pwpolicy` (không dependency).
- Frontend: `svelte` 5, `vite`, `@tauri-apps/api` 2, `@lucide/svelte`. Dev: `vitest`, `svelte-check`.
- Test: `wiremock`, `tokio` test-util (đồng hồ giả), `tempfile`.

**Storage**: Không có DB. Log xoay theo ngày tại `%LOCALAPPDATA%\Polym\logs\` hoặc
`~/.local/share/polym/logs/` (giữ 7 file). Mật khẩu và mã mời chỉ trong bộ nhớ.

**Testing**: `cargo test` (unit + wiremock + supervisor với CLI giả), `vitest` cho hàm thuần frontend, E2E
thủ công trên server thật theo [quickstart.md](./quickstart.md).

**Target Platform**: Windows 10 22H2 / 11 (x64), WebView2. Fedora 41+ (WebKitGTK 4.1) mức tương đương khi
có thể. NetBird client 0.84.x, management 0.84.0, gateway 001 đã chạy.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung.

**Performance Goals**: danh sách chờ duyệt hiện < 3 s (SC-005); kiểm mật khẩu phản hồi trong cùng khung
hình khi gõ; poll status 1,5 s.

**Constraints**:
- Bộ cài Windows ≤ 15 MB, RAM idle ≤ 80 MB (constitution I).
- Không cần admin; không gọi `polym-helper` (cài NetBird để feature riêng).
- Không PAT; không lưu mật khẩu; log không chứa mật khẩu và mã mời đầy đủ.
- Domain cố định lúc build (`POLYM_DOMAIN`, mặc định `vpn.junnio.online`).

**Scale/Scope**: 15–50 user; khoảng 10 màn/biến thể màn; một cửa sổ.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | Tauri + WebView hệ thống, Svelte, chỉ 3 plugin, profile release `opt-level="s"`, LTO. CI đo bộ cài, fail > 15 MB. RAM đo thủ công (quickstart 4). **Rủi ro**: tiến trình WebView2 có thể tự nó gần 80 MB; xem ghi chú dưới bảng | PASS (có rủi ro đo RAM) |
| II. Đặc quyền tối thiểu | NSIS `currentUser`. `netbird up/down/status` chạy user context. Không gọi helper | PASS |
| III. PAT chỉ trên server | Invite get/accept gọi thẳng management không header auth (S1). Pending/approve qua gateway | PASS |
| IV. Danh tính = NetBird | Đăng ký, đăng nhập, duyệt đều qua cơ chế NetBird (invite, Dex, approve). Không session riêng | PASS |
| V. Chỉ qua VPN | Chỉ dùng `/api/users/invites/*` (management sẵn có) và `/polym/onboard/*` trước khi vào VPN | PASS |
| VI. Nguồn tin cậy | Không tải/cài NetBird ở feature này. Updater chưa có (008) | PASS (N/A) |
| VII. Tra `/netbird-docs` | Đã đối chiếu `users.mdx` (invite get/accept, policy mật khẩu) và `cli.mdx` (`up`, `status`). Điểm chưa xác minh ghi trong research R4–R7 và `contracts/netbird-upstream.md`, đều có fallback | PASS |
| VIII. Người không rành | Câu chữ cố định trong `contracts/ui-screens.md`, mỗi màn một hành động chính, mọi lỗi có "Thử lại" và "Copy thông tin gửi admin" | PASS |
| IX. Windows trước | Code OS nằm sau trait `NetbirdCli` trong `polym-core`. Fedora: build RPM trong CI; nếu user thường không gọi được daemon thì báo lỗi rõ và ghi lại | PASS |
| X. Test-first | Parser `status --json` và phân loại lỗi `up` viết test trước, fixture S3 ghi version 0.84.1. Chưa có staging: E2E trên server thật bằng tài khoản test (TODO(STAGING_SERVER) của constitution) | PASS |
| Log không chứa secret | Kiểu `Secret`, `InviteToken` rút gọn, che `nbi_…` trong gói chẩn đoán, test quét log (SC-006) | PASS |
| CI | Thêm workflow launcher: `windows-latest` (build NSIS, đo kích thước) và container Fedora (build RPM), cùng `cargo test` | PASS |

Ghi chú nguyên tắc I: constitution không nói rõ ngưỡng 80 MB có tính các tiến trình `msedgewebview2.exe`
hay không. Feature này áp cách hiểu chặt: **tổng** RAM (private working set) của `polym-launcher.exe` và
mọi tiến trình WebView2 con của nó, đo ở màn đã kết nối sau 2 phút không thao tác. T062 là cổng chặn: vượt
80 MB thì không mở PR, mà dừng lại báo chủ dự án. Chỉ chủ dự án mới đổi cách hiểu, bằng một bản sửa
constitution qua `/speckit-constitution`.

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: data-model, contracts và quickstart không thêm dependency, quyền hay đường mạng
nào ngoài bảng trên. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/002-register-and-approve/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── tauri-ipc.md          # lệnh và sự kiện frontend ↔ core
│   ├── netbird-upstream.md   # REST invite + CLI netbird, bảng dịch lỗi
│   ├── onboard-client.md     # cách launcher dùng onboard API của 001
│   └── ui-screens.md         # màn, câu chữ, mã lỗi → câu tiếng Việt
└── tasks.md                  # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                         # workspace: thêm crates/polym-core, crates/polym-pwpolicy, launcher/src-tauri
crates/
├── polym-toolcfg/                 # có sẵn; dùng parse() để đọc [features]
├── polym-pwpolicy/                # mới: evaluate() → PolicyReport
│   ├── src/lib.rs
│   └── tests/policy.rs
└── polym-core/                    # mới: logic launcher không phụ thuộc Tauri
    ├── src/
    │   ├── lib.rs
    │   ├── site.rs                # POLYM_DOMAIN, management/onboard URL
    │   ├── secret.rs              # Secret, InviteToken (Display rút gọn)
    │   ├── error.rs               # LauncherError + mã
    │   ├── invite/
    │   │   ├── input.rs           # parse_invite_input
    │   │   └── client.rs          # GET/accept + bảng dịch lỗi
    │   ├── onboard.rs             # pending, approve
    │   ├── netbird/
    │   │   ├── mod.rs             # trait NetbirdCli
    │   │   ├── status.rs          # parser status --json
    │   │   ├── classify.rs        # Signal
    │   │   └── process.rs         # cài đặt dùng tokio::process (Windows CREATE_NO_WINDOW / Linux)
    │   ├── flow/
    │   │   ├── state.rs           # AppState, Snapshot
    │   │   └── supervisor.rs      # task giữ trạng thái, retry 30 s, timeout 5 phút
    │   ├── features.rs            # FeatureSource, FileFeatureSource
    │   └── diag.rs                # DiagnosticBundle, che nbi_…
    └── tests/
        ├── fixtures/              # status-0.84.1-*.json, up-0.84.1-*.txt, invite-0.84.0-*.json
        ├── classify.rs            # test-first
        ├── status_parse.rs        # test-first
        ├── invite_input.rs
        ├── invite_client.rs       # wiremock
        ├── onboard_client.rs      # wiremock
        ├── supervisor.rs          # CLI giả + đồng hồ giả
        └── redaction.rs           # SC-006
launcher/
├── package.json
├── vite.config.ts
├── svelte.config.js
├── index.html
├── src/
│   ├── main.ts
│   ├── App.svelte                 # chọn màn theo snapshot
│   ├── lib/
│   │   ├── ipc.ts                 # bọc invoke/listen theo contracts/tauri-ipc.md
│   │   ├── messages.ts            # mã lỗi → câu (contracts/ui-screens.md)
│   │   ├── time.ts                # thời gian tương đối, giờ địa phương
│   │   └── idp.ts
│   ├── components/                # StatusBar, ErrorPanel, PolicyList, PendingCard, ConfirmDialog
│   └── screens/                   # Checking, NotInstalled, Welcome, Register, LoggingIn, Pending, Blocked, Home
├── tests/                         # vitest: time, idp, messages
└── src-tauri/
    ├── Cargo.toml                 # crate polym-launcher
    ├── tauri.conf.json            # NSIS currentUser, CSP, cửa sổ 960×640 min 800×560
    ├── capabilities/main.json.in  # mẫu; build.rs sinh main.json theo POLYM_DOMAIN
    ├── icons/
    └── src/
        ├── main.rs
        ├── commands.rs            # lệnh Tauri → polym-core
        └── logging.rs             # tracing-appender
gateway/src/password.rs            # check_policy chuyển sang gọi polym-pwpolicy
.github/workflows/launcher.yml     # windows-latest (NSIS + đo kích thước) và Fedora container (RPM)
```

**Structure Decision**: Giữ một Cargo workspace ở gốc. Logic launcher đặt ở `crates/polym-core` để test
trên mọi máy và để các feature sau (003–008) dùng tiếp. `launcher/` là app Tauri chuẩn: frontend ở
`launcher/src`, Rust ở `launcher/src-tauri`. Policy mật khẩu tách crate riêng vì gateway và launcher phải
cùng một quy tắc. Thư mục `helper/` sẽ tạo ở feature cài NetBird.

## Complexity Tracking

Không có vi phạm constitution.
