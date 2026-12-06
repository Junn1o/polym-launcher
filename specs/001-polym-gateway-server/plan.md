# Implementation Plan: Polym Gateway và cài đặt server

**Branch**: `001-polym-gateway-server` | **Date**: 2026-12-06 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/001-polym-gateway-server/spec.md`

## Summary

Xây `polym-gateway`: service Rust chạy systemd trên host Debian cạnh NetBird combined container. Service có
hai listener. **Onboard** `172.30.0.1:8091` nhận request qua route Traefik `/polym/onboard/*`, phục vụ
health, danh sách pending, approve, và reset mật khẩu bằng recovery key. **Private** `<IP wt0>:7000` xác định
danh tính theo chuỗi IP nguồn → peer → user, phục vụ `/me`, recovery, reset, credential SMB, danh bạ và
presence, đổi tên peer, release.

Gateway gọi NetBird REST API bằng PAT của service user. Đổi mật khẩu đi qua wrapper sudo `polym-nb-passwd`,
wrapper này chạy admin CLI trong container `netbird-server`. Cùng crate có thêm CLI `polym-admin`. Script
`server/install.sh` dựng mọi thứ: user, thư mục, Samba, Traefik route, nftables, cron, systemd. Script backup
trước khi sửa và chạy lại nhiều lần vẫn cho cùng kết quả.

Mọi giá trị hạ tầng lấy từ `docs/spikes.md`.

## Technical Context

**Language/Version**: Rust stable ≥ 1.85 (edition 2024) cho gateway, admin CLI và wrapper logic. Bash 5 cho
`server/install.sh` và wrapper `polym-nb-passwd`.

**Primary Dependencies**:
- Web server: axum 0.8, tokio, tower-http (`ServeDir` có Range, `RequestBodyLimitLayer`, trace).
- Lưu trữ: sqlx 0.8 (sqlite, migrate).
- Bảo mật: argon2 (argon2id), rand / getrandom, zeroize.
- Gọi NetBird: reqwest (rustls).
- Dữ liệu và cấu hình: serde / serde_json, toml.
- CLI và mạng: clap 4, socket2 (`IP_FREEBIND`).
- Log: tracing + tracing-subscriber (JSON ra journald).
- Kiểm tra `launcher.toml`: crate dùng chung `crates/polym-toolcfg`.

**Storage**: SQLite `/var/lib/polym/gateway.db` (recovery keys, pending first-seen, audit log). Presence giữ
trong bộ nhớ. Secret nằm trong file: `/etc/polym/pat`, `/etc/polym/smb-password`.

**Testing**:
- `cargo test`: unit, và contract test trên router axum dùng mock NetBird API (wiremock).
- Wrapper: bats-core.
- `install.sh`: shellcheck, và bats chạy trong container Debian 12 để test idempotent.
- E2E thủ công/bán tự động trên server thật bằng user test (chưa có staging, xem constitution
  TODO(STAGING_SERVER)).

**Target Platform**: Debian 12 x86_64 (kernel 6.1), systemd, Docker 29.x, NetBird server 0.84.0,
Traefik 3.6.25, Samba 4.17.

**Project Type**: web-service (HTTP JSON) + CLI + script cài đặt server.

**Performance Goals**: phản hồi `/me` và `/peers` dưới 1 s với vài chục client (SC-007). Tự phục hồi dưới 1 phút
sau khi restart (SC-008).

**Constraints**:
- Gateway chạy bằng user `polym-gw` không đặc quyền, không thuộc group `docker`.
- Chỉ `polym-nb-passwd` được phép qua sudo.
- PAT không xuất hiện trong log hay response.
- Không đụng route NetBird có sẵn, không đụng share Samba `[polym]` cũ.
- Mọi thay đổi trên server đều backup trước và có lệnh rollback.

**Scale/Scope**: khoảng 15–50 user, 1 server, 1 tiến trình gateway, không HA.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | Ràng buộc kích thước và RAM chỉ áp cho launcher. Gateway là 1 binary tĩnh, không ảnh hưởng | PASS (N/A) |
| II. Đặc quyền tối thiểu | Gateway chạy `polym-gw`, không thuộc group docker. sudoers chỉ cho `/usr/local/sbin/polym-nb-passwd`. `polym-admin` do admin chạy qua sudo | PASS |
| III. PAT chỉ trên server | PAT đọc từ `/etc/polym/pat` (0640 root:polym-gw). Bị redact khỏi log và lỗi. Invite get/accept không qua gateway | PASS |
| IV. Danh tính = NetBird | Private xác định user theo IP → `/api/peers` → user. Không có session riêng | PASS |
| V. Chỉ qua VPN | Private bind IP `wt0`. Onboard bind `172.30.0.1` và chỉ đi qua Traefik. nftables chặn 8091/445/139/7000 từ ngoài | PASS |
| VI. Nguồn tin cậy | Gateway chỉ phục vụ gói đã ký, không ký gói. Không phát sinh rủi ro mới | PASS (N/A) |
| VII. Tra `/netbird-docs` | Mọi endpoint đã đối chiếu `docs/netbird-docs/.../users.mdx` và `peers.mdx`. Điểm chưa xác minh được ghi trong research R2, R3 và có fallback | PASS |
| VIII. Người dùng không rành | Gateway trả mã lỗi máy đọc được, launcher dịch sang tiếng Việt | PASS |
| IX. Windows trước | Không áp dụng cho server | PASS (N/A) |
| X. Test-first | Logic reset (role, idp, key, policy) viết test trước. Kiểm tra `launcher.toml` viết test trước trong crate dùng chung | PASS |
| Thay đổi server thật | `install.sh` backup và in lệnh rollback. Traefik ghi đè tại chỗ | PASS |
| Log không chứa secret | Log có cấu trúc, các field secret mang kiểu `Redacted` | PASS |

Không có vi phạm. Complexity Tracking để trống.

## Project Structure

### Documentation (this feature)

```text
specs/001-polym-gateway-server/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── onboard-api.md
│   ├── private-api.md
│   ├── polym-admin-cli.md
│   ├── netbird-upstream.md
│   └── server-install.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
Cargo.toml                       # workspace: gateway, crates/*, (sau này) helper, launcher/src-tauri
crates/
└── polym-toolcfg/               # parser + validator launcher.toml (dùng chung với launcher, feature 005)
    ├── src/lib.rs
    └── tests/
gateway/
├── Cargo.toml                   # bin: polym-gateway, polym-admin
├── migrations/                  # sqlx migrations
├── src/
│   ├── main.rs                  # polym-gateway: hai listener
│   ├── bin/polym-admin.rs       # CLI
│   ├── config.rs                # gateway.toml
│   ├── error.rs                 # ApiError {code, message}
│   ├── netbird/                 # client REST API (users, peers, invites) + cache 60 s
│   ├── identity.rs              # IP → peer → user
│   ├── onboard/                 # health, pending, approve, password/reset
│   ├── private/                 # me, recovery, password, smb, peers, presence, peer-name, release
│   ├── recovery.rs              # sinh/băm/verify key
│   ├── password.rs              # policy + gọi wrapper
│   ├── presence.rs              # bộ nhớ, hết hạn 90 s
│   ├── secrets.rs               # đọc PAT / smb-password, kiểu Redacted
│   └── audit.rs
└── tests/
    ├── contract_onboard.rs
    ├── contract_private.rs
    ├── password_reset.rs        # test-first (constitution X)
    └── support/mock_netbird.rs
server/
├── install.sh                   # idempotent, backup + rollback
├── lib/                         # các bước: users, dirs, samba, traefik, nft, cron, systemd
├── templates/
│   ├── gateway.toml.example
│   ├── polym-gateway.service
│   ├── smbd-after-netbird.conf  # drop-in
│   ├── smb-polym.conf           # 3 share
│   ├── traefik-polym.yaml       # khối http router/service
│   ├── polym.nft
│   ├── polym-share-cleanup.cron
│   ├── polym-cleanup.default    # CLEANUP_DAYS, INBOX_DAYS
│   └── sudoers-polym
├── sbin/
│   ├── polym-nb-passwd
│   └── polym-share-cleanup
└── tests/                       # bats: wrapper, install idempotent (Debian 12 container)
```

**Structure Decision**: Dùng một Cargo workspace ở gốc repo. Trong đó `gateway/` là crate có hai bin,
`polym-gateway` và `polym-admin`, dùng chung một lib. `crates/polym-toolcfg` tách riêng vì launcher
(feature 005, FR-006) phải dùng đúng cùng quy tắc kiểm tra. `server/` chứa script, template và wrapper. Các
thư mục `/launcher` và `/helper` sẽ được tạo ở các feature sau.

## Complexity Tracking

Không có vi phạm constitution.
