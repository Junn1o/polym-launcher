---

description: "Task list for 001-polym-gateway-server"
---

# Tasks: Polym Gateway và cài đặt server

**Input**: Design documents from `specs/001-polym-gateway-server/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Có. Constitution X bắt buộc test-first cho logic reset mật khẩu và parser `launcher.toml`. Spec yêu
cầu kiểm SC-003, SC-006, SC-009 bằng bộ test. Contract test viết trước implementation trong từng story.

**Organization**: Tasks gom theo user story của spec.md (US1–US8).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (khác file, không phụ thuộc task chưa xong)
- **[Story]**: US1–US8 theo spec.md
- Đường dẫn theo plan.md: `gateway/`, `crates/polym-toolcfg/`, `server/` ở gốc repo

---

## Phase 1: Setup (Shared Infrastructure)

**Purpose**: Khởi tạo workspace và công cụ

- [X] T001 Tạo Cargo workspace ở `Cargo.toml` gốc với members `gateway`, `crates/polym-toolcfg`; thêm `rust-toolchain.toml` (stable, edition 2024) và `.gitignore` cho `target/`
- [X] T002 Tạo crate `gateway/Cargo.toml` với lib + hai bin `polym-gateway` (`gateway/src/main.rs`) và `polym-admin` (`gateway/src/bin/polym-admin.rs`); thêm dependencies theo plan.md Technical Context (axum 0.8, tokio, tower-http, sqlx sqlite, argon2, reqwest rustls, serde, toml, clap 4, socket2, tracing, zeroize, rand)
- [X] T003 [P] Tạo crate `crates/polym-toolcfg/Cargo.toml` (serde, toml) với `src/lib.rs` rỗng xuất `validate(path) -> Result<Summary, Vec<LineError>>`
- [X] T004 [P] Thêm `rustfmt.toml`, `clippy.toml` và cấu hình `cargo clippy -D warnings` trong `.github/workflows/gateway.yml` (job ubuntu: fmt, clippy, test, shellcheck, bats)
- [X] T005 [P] Tạo khung `server/` theo plan.md (`install.sh`, `lib/`, `templates/`, `sbin/`, `tests/`) với `server/install.sh` chỉ in usage và `set -euo pipefail`

---

## Phase 2: Foundational (Blocking Prerequisites)

**Purpose**: Hạ tầng dùng chung cho mọi story

**⚠️ CRITICAL**: Không story nào bắt đầu trước khi phase này xong

- [X] T006 Implement cấu hình `gateway/src/config.rs` đọc `/etc/polym/gateway.toml` theo `data-model.md` §Cấu hình `gateway.toml` (mọi khoá bắt buộc, gồm `trusted_proxy`; lỗi rõ khoá thiếu); thêm `server/templates/gateway.toml.example`
- [X] T007 [P] Implement `gateway/src/secrets.rs`: kiểu `Redacted<String>` (Debug/Display in `***`, zeroize khi drop), đọc PAT và smb-password từ file mỗi lần gọi; trả lỗi rõ khi file thiếu hoặc quyền rộng hơn 0640 (FR-002)
- [X] T008 [P] Implement `gateway/src/error.rs`: `ApiError` với bảng mã lỗi và HTTP status theo `contracts/onboard-api.md` §Định dạng lỗi, `IntoResponse` trả `{"error":{"code","message"}}`, không lộ chi tiết nội bộ cho `INTERNAL`
- [X] T009 Tạo migration `gateway/migrations/0001_init.sql` cho các bảng `recovery`, `pending_seen`, `audit` đúng cột và ràng buộc tại `data-model.md` `recovery.user_id`, `recovery.email`, `recovery.device_id`, `recovery.key_hash`, `recovery.created_at`, `pending_seen.user_id`, `pending_seen.first_seen_at`, `audit.action`, `audit.result` (PK `(user_id, device_id)`, index `email`)
- [X] T010 Implement `gateway/src/db.rs`: mở SQLite tại `db_path`, chạy migration, WAL mode, dọn `audit` cũ hơn 180 ngày lúc khởi động (`data-model.md` `audit.at`)
- [X] T011 [P] Implement `gateway/src/audit.rs`: ghi dòng `audit` (`data-model.md` `audit.action`, `audit.target_user_id`, `audit.source_ip`, `audit.result`) đồng thời log JSON ra tracing; `audit.source_ip` nhận IP do extractor của T017 cung cấp (`data-model.md` `audit.source_ip`); API không nhận tham số secret
- [X] T012 [P] Implement mock NetBird `gateway/tests/support/mock_netbird.rs` (wiremock) phục vụ `GET /api/users`, `POST /api/users/{id}/approve`, `GET /api/peers`, `GET/PUT /api/peers/{id}`, `POST /api/users/invites` theo `contracts/netbird-upstream.md`, fixture JSON trong `gateway/tests/fixtures/`
- [X] T013 Implement client NetBird `gateway/src/netbird/mod.rs` (+ `users.rs`, `peers.rs`, `invites.rs`): header `Authorization: Token`, timeout 10 s, map lỗi sang `UPSTREAM_UNAVAILABLE`; struct `User`/`Peer` chỉ gồm trường tại `data-model.md` `User` và `Peer`; tính `idp` theo `data-model.md` `User.idp_id` (research R2, mặc định fail-safe `other`)
- [X] T014 Implement `gateway/src/identity.rs`: `IdentityCache` theo `data-model.md` `IdentityCache` (TTL 60 s, single-flight, dùng bản cũ tối đa 5 phút khi NetBird lỗi), hàm `resolve(ip) -> Caller{user, peer}` trả `UNKNOWN_PEER` khi không khớp hoặc peer không có user (research R5, FR-020)
- [X] T015 [P] Unit test `gateway/tests/identity.rs`: IP khớp peer có user; peer setup key không user; IP lạ; cache hết hạn; NetBird lỗi dùng bản cũ rồi hết 5 phút thì `UPSTREAM_UNAVAILABLE`
- [X] T016 Implement `gateway/src/net.rs`: tạo listener TCP với `IP_FREEBIND` qua socket2 cho `onboard_listen` và `private_listen` (research R1); task nền mỗi 60 s so IPv4 của `wt0` với `private_listen`, lưu trạng thái `vpn_ip` (`ok`/`mismatch`) vào `AppState` và log cảnh báo khi lệch (FR-010)
- [X] T017 Implement khung server `gateway/src/main.rs`: hai router axum (`onboard` với `RequestBodyLimitLayer` 16 KiB và tiền tố `/polym/onboard`; `private` 64 KiB với `ConnectInfo` lấy IP nguồn); extractor `ClientIp` cho onboard theo research R15 (chỉ tin giá trị cuối của `X-Forwarded-For` khi socket peer = `data-model.md` §Cấu hình `gateway.toml` `trusted_proxy`), tracing JSON, graceful shutdown; `AppState` chứa config, db, netbird client, identity cache
- [X] T018 [P] Viết test-first cho `crates/polym-toolcfg/tests/validate.rs` theo design 5.3 và spec 005 FR-003/FR-005: file hợp lệ; lỗi cú pháp có số dòng; `schema != 1`; trùng `tool.id`; `category` không tồn tại; `kind` sai; python thiếu `runtime`; `entry`/`icon` có `..` hoặc tuyệt đối; trường lạ bị bỏ qua; `accent` sai không lỗi
- [X] T019 Implement `crates/polym-toolcfg/src/lib.rs` để T018 xanh (dùng `toml::Spanned` để lấy số dòng)

**Checkpoint**: Gateway khởi động với hai listener rỗng, gọi được NetBird mock, identity hoạt động

---

## Phase 3: User Story 1 - Tự duyệt tài khoản đang chờ (Priority: P1) 🎯 MVP

**Goal**: Onboard công khai trả health, danh sách pending và cho approve

**Independent Test**: Tạo user Google pending → `GET /polym/onboard/pending` thấy user → `POST /approve` → user hết pending, đăng nhập NetBird được (quickstart US1)

### Tests for User Story 1 ⚠️

- [ ] T020 [P] [US1] Contract test `gateway/tests/contract_onboard.rs` cho `GET /health`, `GET /pending` (lọc `pending_approval`, bỏ service user, sắp mới nhất trước, `idp`, `registered_at_estimate`), `POST /approve` (200, 409 `NOT_PENDING`, 404, 503, 413 khi body > 16 KiB; hai request đồng thời cho cùng user → đúng một 200 và một 409, không 5xx), `vpn_ip` của health, `/polym/onboard/invite` và `/polym/onboard/invites/*` trả 404 (FR-014), audit ghi IP từ `X-Forwarded-For` khi socket peer là `trusted_proxy` và bỏ qua header khi peer khác (chống giả mạo) theo `contracts/onboard-api.md`

### Implementation for User Story 1

- [ ] T021 [US1] Implement `gateway/src/onboard/health.rs`: `{ok, version, upstream, vpn_ip}` theo `contracts/onboard-api.md` (`vpn_ip` lấy từ trạng thái của T016), luôn 200
- [ ] T022 [US1] Implement `gateway/src/pending.rs`: lấy user pending, UPSERT/xoá `pending_seen` theo `data-model.md` `pending_seen.user_id`, `pending_seen.first_seen_at`; `registered_at_estimate` = `User.last_login` hoặc `first_seen_at` (research R3, FR-011); dùng chung cho onboard và `polym-admin list-pending`
- [ ] T023 [US1] Implement `gateway/src/onboard/pending.rs` (`GET /polym/onboard/pending`) dùng T022
- [ ] T024 [US1] Implement `gateway/src/onboard/approve.rs` (`POST /polym/onboard/approve`): validate `data-model.md` §Quy tắc kiểm tra `user_id`; giữ mutex theo `user_id` (research R16); đọc lại user bỏ qua cache; `NOT_PENDING`/`NOT_FOUND`; gọi `POST /api/users/{id}/approve`, lỗi 4xx thì đọc lại và trả 409 nếu đã active; xoá cache identity; ghi audit `approve` (FR-012)
- [ ] T025 [US1] Đăng ký route onboard trong `gateway/src/onboard/mod.rs` và nối vào router tại `gateway/src/main.rs`

**Checkpoint**: US1 chạy với mock; T020 xanh

---

## Phase 4: User Story 2 - Admin dựng server bằng một script (Priority: P1)

**Goal**: `server/install.sh` idempotent dựng user, thư mục, gateway, wrapper, Samba, firewall, Traefik, cron, có backup/rollback

**Independent Test**: Chạy script 2 lần trên server; health công khai 200; `/api/users` vẫn 401; Samba chỉ trên `wt0`; cổng nội bộ bị chặn từ LAN; reboot vẫn chạy (quickstart US2)

### Tests for User Story 2 ⚠️

- [ ] T026 [P] [US2] Viết `server/tests/install.bats` chạy trong container `debian:12` (systemd giả lập bằng stub): lần 1 có `[CHANGED]`, lần 2 toàn `[SKIP]`; không đổi mật khẩu Samba đã có; không đụng share `[polym]` cũ; `--rollback` khôi phục SHA256 gốc; cleanup xoá file ngoài `_inbox` cũ 8 ngày và giữ file `_inbox` cũ 8 ngày, xoá file `_inbox` cũ 31 ngày, giữ thư mục `_inbox/<user>/` rỗng; khối Traefik bị sửa tay → `[FAIL]` + diff, không ghi đè, `--force-traefik` thì ghi; `gateway.toml` có sẵn với IP `wt0`/Traefik cũ và một khoá do admin sửa → lần chạy lại cập nhật đúng 3 khoá IP, giữ nguyên khoá admin sửa
- [ ] T027 [P] [US2] Viết `server/tests/polym-nb-passwd.bats`: email hợp lệ gọi `docker` stub với đúng argv và mật khẩu qua stdin; email sai regex (research R7) exit 2, không gọi docker; mật khẩu không xuất hiện trong argv của stub

### Implementation for User Story 2

- [ ] T028 [P] [US2] Viết wrapper `server/sbin/polym-nb-passwd` theo research R7 (`set -euo pipefail`, regex email, `docker exec -i netbird-server … admin user change-password --email "$1" --password-file -`, timeout 30 s)
- [ ] T029 [P] [US2] Viết `server/templates/sudoers-polym` (`polym-gw ALL=(root) NOPASSWD: /usr/local/sbin/polym-nb-passwd`) và `server/templates/polym-gateway.service` (User=polym-gw, `After/Wants=docker.service netbird.service`, `Restart=always`, `RestartSec=5`, hardening đúng research R18: `NoNewPrivileges=no` vì sudo là setuid, `ProtectSystem=strict`, `ReadWritePaths=/var/lib/polym -/run/sudo`)
- [ ] T030 [P] [US2] Viết `server/templates/smb-polym.conf` (3 share theo design 3.7) và `server/templates/smbd-after-netbird.conf` (drop-in, `ExecStartPre` chờ IPv4 trên `wt0` ≤ 60 s) theo research R9
- [ ] T031 [P] [US2] Viết `server/templates/polym.nft` và unit `polym-nft.service` theo research R10 (bảng `inet polym`, chỉ drop 8091 ngoài `172.30.0.0/24`, 139/445/7000 ngoài `wt0`/`lo`)
- [ ] T032 [P] [US2] Viết `server/templates/traefik-polym.yaml` (router `polym-onboard`, priority 200, `websecure`, `letsencrypt`, service `http://172.30.0.1:8091`) theo research R11
- [ ] T033 [P] [US2] Viết `server/sbin/polym-share-cleanup`, `server/templates/polym-cleanup.default` và `server/templates/polym-share-cleanup.cron` (03:30 hằng ngày) theo research R19 và `data-model.md` §Cấu hình dọn share `CLEANUP_DAYS`, `INBOX_DAYS` (FR-055); script không ghi file tạm, dùng `find … -delete` để vẫn chạy được khi đĩa đầy (spec Edge Cases)
- [ ] T034 [US2] Implement `server/lib/common.sh`: in `[OK]/[SKIP]/[CHANGED]/[FAIL]`, `backup_file`, sinh `rollback.sh` + `SHA256SUMS` tại `/var/backups/polym/<ts>/`, `--dry-run`
- [ ] T035 [US2] Implement `server/lib/preflight.sh` theo `contracts/server-install.md` §Điều kiện tiên quyết (root, Debian 12, PAT gọi được API, `netbird status` Connected, `wt0` có IPv4, version `netbird-server` thuộc danh sách trong `docs/spikes.md`, Traefik có `websecure`/`letsencrypt`); lấy IP Traefik trên network `netbird_netbird` bằng `docker inspect` và cảnh báo (không dừng) nếu compose không đặt `ipv4_address` tĩnh (research R20); thiếu thì exit 2 kèm hướng dẫn (FR-057)
- [ ] T036 [US2] Implement `server/lib/users_dirs.sh`: user `polym-gw`, group `polym`, user Samba `polym` (nologin), sinh `/etc/polym/smb-password` chỉ khi chưa có, quyền theo `data-model.md` §Secret dạng file `/etc/polym/smb-password`, `/disk/polym/{share,share/_inbox,release/launcher,tool}` với quyền theo `contracts/server-install.md` bước 3, `/var/lib/polym`
- [ ] T037 [US2] Implement `server/lib/gateway.sh`: cài binary, `gateway.toml` theo research R20 (chưa có thì tạo từ template; đã có thì chỉ cập nhật `private_listen`, `server_wt0_ip` theo IP `wt0` hiện tại và `trusted_proxy` (`data-model.md` §Cấu hình `gateway.toml` `trusted_proxy`) theo IP Traefik từ T035, báo `[CHANGED]` và restart gateway khi có thay đổi, không đụng khoá khác), chown PAT `root:polym-gw 0640`, unit, wrapper, sudoers (`visudo -c`), `systemctl enable --now`
- [ ] T038 [US2] Implement `server/lib/samba.sh`: ghi `polym.conf`, thêm `include` vào `smb.conf`, khối marker `[global]` (`map to guest = never`, `wide links = no`), drop-in smbd (kiểm tên unit NetBird bằng `systemctl list-units`), `smbpasswd` lần đầu, `testparm -s`, restart, xác nhận `ss -ltn` có `<wt0 IP>:445` (FR-051, FR-052)
- [ ] T039 [US2] Implement `server/lib/firewall.sh`: cài `polym.nft` + `polym-nft.service`, `nft -c` trước khi nạp, kiểm `nft list table inet polym` (FR-054)
- [ ] T040 [US2] Implement `server/lib/traefik.sh`: ghép khối `http` giữa marker `# BEGIN polym`/`# END polym` vào `traefik-dynamic.yaml` giữ khối `tcp`; phát hiện sửa tay bằng hash lưu ở `/var/lib/polym/traefik-block.sha256` (khác → `[FAIL]` + diff, trừ `--force-traefik`) theo research R11; ghi đè tại chỗ, kiểm 3 URL (health 200, `/api/users` 401, `/` 200), thất bại thì rollback bước này (FR-053, research R11)
- [ ] T041 [US2] Implement `server/lib/cron.sh` và bước verify cuối trong `server/install.sh` (health onboard + private, Samba trên `wt0`, tóm tắt, in lệnh rollback)
- [ ] T042 [US2] Hoàn thiện `server/install.sh`: parse `--dry-run`, `--skip-traefik`, `--skip-firewall`, `--force-traefik`, `--cleanup-days N`, `--inbox-days M`, `--rollback <dir>`; chạy bước 1–10 theo `contracts/server-install.md`; exit code 0/1/2

**Checkpoint**: MVP (US1 + US2) triển khai được lên server thật

---

## Phase 5: User Story 3 - Đặt lại mật khẩu không cần admin (Priority: P2)

**Goal**: Enroll recovery key, reset online (theo IP) và offline (theo key), từ chối admin/owner/Google

**Independent Test**: Enroll key; reset online; reset offline bằng key; key sai → `INVALID_KEY`; admin/Google → 403 (quickstart US3)

### Tests for User Story 3 (TEST-FIRST, constitution X) ⚠️

- [ ] T043 [P] [US3] Viết `gateway/tests/password_reset.rs` trước implementation: ma trận role (`owner`/`admin`/`user`) × idp (`local`/`google`/`other`) × key (đúng/sai/thiếu device/email lạ) × policy (đạt/yếu) cho cả đường onboard và private; kỳ vọng mã lỗi theo `contracts/onboard-api.md` và thứ tự kiểm tra tại đó; wrapper được thay bằng stub ghi nhận stdin; xác nhận `INVALID_KEY` cho email lạ và key sai có thời gian xử lý tương đương (± 50 ms); 6 request đồng thời → tối đa 4 lần verify chạy cùng lúc; permit bị giữ quá 10 s → 503 `UPSTREAM_UNAVAILABLE`
- [ ] T044 [P] [US3] Contract test `gateway/tests/contract_private.rs` phần `POST /recovery/enroll` và `POST /password/reset` theo `contracts/private-api.md`

### Implementation for User Story 3

- [ ] T045 [P] [US3] Implement `gateway/src/password.rs`: policy theo `data-model.md` §Quy tắc kiểm tra `new_password`; gọi `sudo -n /usr/local/sbin/polym-nb-passwd <email>` với mật khẩu qua stdin, timeout 30 s, map lỗi sang `UPSTREAM_UNAVAILABLE`, không log stdin
- [ ] T046 [P] [US3] Implement `gateway/src/recovery.rs`: sinh key 32 byte base64url (`data-model.md` §Quy tắc kiểm tra `recovery_key`), băm argon2id tham số research R6 vào `data-model.md` `recovery.key_hash`, UPSERT theo `recovery.user_id` + `recovery.device_id` (`data-model.md` §Quy tắc kiểm tra `device_id`), verify với thời gian đồng đều (hash giả khi không có dòng), semaphore 4 permit bao mọi hash/verify trong `spawn_blocking` (research R6), `revoke_by_email` theo `recovery.email`
- [ ] T047 [US3] Implement `gateway/src/reset.rs`: luồng kiểm tra chung (định dạng → policy → [key] → role → idp → wrapper) dùng cho cả hai đường; ghi audit `password_reset_onboard`/`password_reset_private`
- [ ] T048 [US3] Implement `gateway/src/onboard/password.rs` (`POST /polym/onboard/password/reset`, validate `data-model.md` §Quy tắc kiểm tra `email`, `device_id`, `recovery_key`, `new_password`; chờ permit quá 10 s → `UPSTREAM_UNAVAILABLE`) và đăng ký route
- [ ] T049 [US3] Implement `gateway/src/private/recovery.rs` (`POST /recovery/enroll`, từ chối owner/admin/không-local) và `gateway/src/private/password.rs` (`POST /password/reset`); đăng ký route trong `gateway/src/private/mod.rs`

**Checkpoint**: T043, T044 xanh; reset thật trên server với user test (quickstart US3)

---

## Phase 6: User Story 4 - Launcher biết "tôi là ai" và lấy được ổ mạng (Priority: P2)

**Goal**: `/me` và `/smb-credential`

**Independent Test**: Từ máy trong VPN gọi `/me` đúng user; `/smb-credential` map được 3 ổ; IP lạ → 403 (quickstart US4)

### Tests for User Story 4 ⚠️

- [ ] T050 [P] [US4] Contract test trong `gateway/tests/contract_private.rs` cho `GET /me`, `GET /smb-credential` (header `Cache-Control: no-store`), `UNKNOWN_PEER` cho mọi endpoint private khi IP lạ

### Implementation for User Story 4

- [ ] T051 [P] [US4] Implement `gateway/src/private/me.rs` (`GET /me`) theo `contracts/private-api.md`
- [ ] T052 [P] [US4] Implement `gateway/src/private/smb.rs` (`GET /smb-credential`): `host` = `data-model.md` `Peer.dns_label` của peer có `server_wt0_ip`, `user` = `smb_user`, `password` đọc file mỗi request (research R8)
- [ ] T053 [US4] Đăng ký route `/me`, `/smb-credential` trong `gateway/src/private/mod.rs`

**Checkpoint**: Launcher (feature 004) có đủ API để map ổ

---

## Phase 7: User Story 5 - Admin vận hành bằng CLI (Priority: P2)

**Goal**: `polym-admin invite | list-pending | revoke-recovery | smb-rotate | validate-tools`

**Independent Test**: Chạy từng lệnh trên server và kiểm kết quả theo quickstart US5

### Tests for User Story 5 ⚠️

- [ ] T054 [P] [US5] Test `gateway/tests/admin_cli.rs`: `invite` gửi đúng body `{email,name,role:"user",auto_groups,expires_in}` và in link `https://<domain>/invite?token=…`; `list-pending` khớp onboard; `revoke-recovery` báo đúng số khoá; `validate-tools` exit 1 kèm `dòng L:`; exit code theo `contracts/polym-admin-cli.md`
- [ ] T055 [P] [US5] Test `gateway/tests/smb_rotate.rs`: `smbpasswd` stub thất bại → file cũ giữ nguyên, `.new` bị xoá; thành công → file được thay atomic; mật khẩu không xuất hiện trong output

### Implementation for User Story 5

- [ ] T056 [US5] Implement khung clap `gateway/src/bin/polym-admin.rs` với `--json`, exit code 0/1/2/3 theo `contracts/polym-admin-cli.md`; lệnh mở DB thì trước khi thoát chown `gateway.db`, `-wal`, `-shm` về `polym-gw` 0600 (research R17)
- [ ] T057 [P] [US5] Implement `gateway/src/admin/invite.rs` (`POST /api/users/invites`, `--days`, `--group`) và `gateway/src/admin/list_pending.rs` (dùng `gateway/src/pending.rs`)
- [ ] T058 [P] [US5] Implement `gateway/src/admin/revoke.rs` dùng `recovery::revoke_by_email` (`data-model.md` `recovery.email`) và ghi audit `recovery_revoke`
- [ ] T059 [P] [US5] Implement `gateway/src/admin/smb_rotate.rs` theo research R8 (`.new` → `smbpasswd -s polym` → rename), ghi audit `smb_rotate`
- [ ] T060 [P] [US5] Implement `gateway/src/admin/validate_tools.rs` gọi `polym_toolcfg::validate`

**Checkpoint**: Admin vận hành không cần dashboard cho các việc trên

---

## Phase 8: User Story 6 - Danh bạ gửi file và trạng thái online (Priority: P3)

**Goal**: `POST /presence`, `GET /peers`

**Independent Test**: Hai máy báo presence, máy thứ ba thấy cả hai `receiving: true`; sau 90 s không báo thì `false`; danh bạ không chứa chính người gọi (quickstart US6)

### Tests for User Story 6 ⚠️

- [ ] T061 [P] [US6] Contract test trong `gateway/tests/contract_private.rs` cho `POST /presence` và `GET /peers` (chỉ peer `connected` có user, trừ chính người gọi, hết hạn 90 s bằng clock giả)

### Implementation for User Story 6

- [ ] T062 [P] [US6] Implement `gateway/src/presence.rs` theo `data-model.md` `Presence` (hết hạn 90 s, dọn sau 10 phút, clock tiêm được để test)
- [ ] T063 [US6] Implement `gateway/src/private/peers.rs` (`GET /peers`, `POST /presence`) và đăng ký route

**Checkpoint**: Feature 006 có danh bạ

---

## Phase 9: User Story 7 - Đổi tên máy trong mạng (Priority: P3)

**Goal**: `PUT /peer-name` chỉ cho peer của người gọi, giữ nguyên cờ, chặn tên trùng

**Independent Test**: Đổi tên từ một máy; tên trùng từ máy khác → `409 NAME_TAKEN`; SSH/expiration không đổi (quickstart US7)

### Tests for User Story 7 ⚠️

- [ ] T064 [P] [US7] Contract test trong `gateway/tests/contract_private.rs` cho `PUT /peer-name`: tên hợp lệ/không hợp lệ theo `data-model.md` §Quy tắc kiểm tra `name`; `NAME_TAKEN` không phân biệt hoa thường; body gửi lên mock `PUT /api/peers/{id}` giữ nguyên `ssh_enabled`, `login_expiration_enabled`, `inactivity_expiration_enabled`, `approval_required`

### Implementation for User Story 7

- [ ] T065 [US7] Implement `gateway/src/private/peer_name.rs` theo research R4, validate theo `data-model.md` §Quy tắc kiểm tra `name` (GET peer → kiểm trùng trong cache identity làm mới → PUT với cờ cũ → xoá cache → audit `peer_rename`) và đăng ký route

**Checkpoint**: Feature 007 có API đổi tên

---

## Phase 10: User Story 8 - Phân phối bản cập nhật launcher (Priority: P3)

**Goal**: `GET /release`, `GET /release/{file}` với Range

**Independent Test**: Manifest trả nguyên văn; `Range` trả 206 đúng byte; `..` bị 400; chưa có manifest → 404 (quickstart US8)

### Tests for User Story 8 ⚠️

- [ ] T066 [P] [US8] Contract test `gateway/tests/contract_release.rs`: manifest 200/404, `Range: bytes=0-99` → 206 đúng 100 byte, `HEAD`, tên có `/`, `\`, `..`, `%2e%2e` → 400, file không tồn tại → 404

### Implementation for User Story 8

- [ ] T067 [US8] Implement `gateway/src/private/release.rs` dùng `tower_http::services::ServeDir` gốc `release_dir` cộng kiểm tra tên file trước khi chuyển tiếp (research R12) và đăng ký route

**Checkpoint**: Feature 008 có nguồn cập nhật

---

## Phase 11: Polish & Cross-Cutting Concerns

- [ ] T068 [P] Test `gateway/tests/no_secrets_in_logs.rs`: chạy các luồng reset, enroll, smb-credential, invite với tracing capture; khẳng định không có mật khẩu, key, PAT, smb-password trong log (SC-009)
- [ ] T069 [P] Xử lý edge case PAT thiếu/sai: gateway vẫn khởi động, health `upstream:"error"`, log nêu nguyên nhân không lộ nội dung (spec Edge Cases) trong `gateway/src/main.rs` và `gateway/src/secrets.rs`
- [ ] T070 [P] Thêm job bats `server/tests` và shellcheck vào `.github/workflows/gateway.yml`; build release binary `x86_64-unknown-linux-gnu` làm artifact
- [ ] T071 Khi đã có PAT thật: lưu fixture `GET /api/users` đã ẩn email vào `gateway/tests/fixtures/users-0.84.0.json`, ghi giá trị `idp_id` thật (local/google) vào `docs/spikes.md` và điều chỉnh `gateway/src/netbird/users.rs` nếu khác research R2
- [ ] T072 Triển khai lên server thật theo `specs/001-polym-gateway-server/quickstart.md` mục 3–4; trong lúc chạy `install.sh`, ping liên tục một peer qua VPN và ghi thời gian gián đoạn dài nhất (SC-005 ≤ 30 s); chạy reset thật qua unit systemd để xác nhận hardening R18; ghi kết quả (gồm smbd nghe trên `wt0`) vào `docs/spikes.md`
- [ ] T073 Chạy spike S5 sau T072: `net use` từ Win11 (máy dev) và Win10 22H2 / Win11 24H2 Home nếu có, kiểm `Get-SmbConnection | Select Dialect,Signed`, đo thời gian `python.exe -B -c "import …"` qua P2P và qua relay; ghi vào `docs/spikes.md` mục S5
- [ ] T074 [P] Cập nhật `docs/design.md` mục 4 nếu hợp đồng thay đổi so với `contracts/` (ví dụ `NAME_TAKEN`)
- [ ] T075 [P] Viết load test `gateway/tests/perf_private.rs` (`#[ignore]`, chạy tay): 50 client giả gọi song song `GET /me` và `GET /peers` với mock NetBird; p95 < 1 s (SC-007); chạy lại trên server thật trong T072

---

## Dependencies & Execution Order

### Phase Dependencies

- **Setup (Phase 1)**: không phụ thuộc
- **Foundational (Phase 2)**: sau Setup; chặn mọi story
- **US1 (Phase 3)**, **US2 (Phase 4)**: sau Foundational; US2 bước verify (T041) cần binary có health của US1
- **US3–US8**: sau Foundational; độc lập với nhau. US5 `list-pending` dùng `gateway/src/pending.rs` từ US1 (T022); `revoke-recovery` dùng `recovery.rs` từ US3 (T046)
- **Polish**: T075 sau US4 và US6; T072 sau US1–US2 (tối thiểu) và các story muốn triển khai; T073 sau T072; T071 cần PAT do admin tạo

### Within Each User Story

- Test viết trước và phải FAIL trước khi implement
- Module logic (password, recovery, presence) trước handler; handler trước đăng ký route

### Parallel Opportunities

- Setup: T003, T004, T005
- Foundational: T007, T008, T011, T012, T015, T018 song song sau T006; T019 sau T018
- US2: toàn bộ template T028–T033 song song; T026, T027 song song
- Sau Foundational: US1, US2, US3, US4, US6, US7, US8 có thể giao cho người khác nhau

---

## Parallel Example: User Story 2

```bash
Task: "Viết wrapper server/sbin/polym-nb-passwd"
Task: "Viết server/templates/sudoers-polym và polym-gateway.service"
Task: "Viết server/templates/smb-polym.conf và smbd-after-netbird.conf"
Task: "Viết server/templates/polym.nft và polym-nft.service"
Task: "Viết server/templates/traefik-polym.yaml"
Task: "Viết server/templates/polym-share-cleanup.cron"
```

## Parallel Example: User Story 3

```bash
Task: "Viết gateway/tests/password_reset.rs (test-first)"
Task: "Contract test recovery/enroll + password/reset"
# sau khi test FAIL:
Task: "Implement gateway/src/password.rs"
Task: "Implement gateway/src/recovery.rs"
```

---

## Implementation Strategy

### MVP First (US1 + US2)

1. Phase 1 + Phase 2
2. Phase 3 (US1) → test với mock
3. Phase 4 (US2) → cài lên server thật (T072 phần US1/US2)
4. **STOP và VALIDATE**: user Google tự duyệt qua `https://vpn.junnio.online/polym/onboard/*`; route NetBird cũ không đổi

### Incremental Delivery

1. MVP → chạy S5 (T073) để mở khoá feature 004/005
2. US4 (ổ mạng) và US3 (reset) → phục vụ feature 003, 004
3. US5 (CLI) → vận hành
4. US6, US7, US8 → phục vụ feature 006, 007, 008

---

## Notes

- Mọi thay đổi trên server thật đi qua `server/install.sh` (backup + rollback); không sửa tay
- Không thêm `polym-gw` vào group `docker`
- Không commit PAT, mật khẩu Samba hay fixture chưa ẩn email
- Commit sau mỗi task hoặc nhóm task logic
