# Bàn giao phiên làm việc — 2026-12-06

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- Nhánh: `001-polym-gateway-server`, working tree sạch, **chưa push** lên remote.
- `specs/001-polym-gateway-server/tasks.md`: 72/75 task đã `[X]`. Còn T071, T072, T073 (xem §5).
- `.specify/feature.json` trỏ tới `specs/001-polym-gateway-server`.
- Không có `.specify/extensions.yml`, nên không có hook speckit nào phải chạy.
- Kiểm tra cuối cùng (Windows, toolchain `windows-gnu`):
  - `cargo test --workspace`: toàn bộ qua.
  - `cargo clippy --workspace --all-targets -- -D warnings`: sạch.
  - `cargo fmt --check`: sạch.
  - bats: 20/21 qua trên local; test "second run changes nothing" fail vì NTFS không giữ `chmod` (2775 đọc lại 755). Trên Linux chưa chạy.
  - `shellcheck`: **chưa từng chạy** (máy không có). CI sẽ chạy.

### Lịch sử commit của 001

| Commit | Nội dung |
|---|---|
| `19849fd`…`a81eec0` | spec, plan, research, contracts, tasks, các vòng analyze/clarify |
| `0d9bf09` | Setup + Foundational: workspace, `polym-toolcfg`, config, secrets, errors, db, audit, client NetBird |
| `d0cf7fd` | US1: onboard health, pending, approve |
| `6cdb744` | US2: `server/install.sh`, lib, wrapper, cleanup, templates, bats |
| `52d5f7a` | US3: recovery key enroll + reset mật khẩu (onboard và private) |
| `35a16ae` | US4, US6–US8: `/me`, `/smb-credential`, `/peers`, `/presence`, `/peer-name`, `/release` |
| `6c5025a` | US5: `polym-admin` (invite, list-pending, revoke-recovery, smb-rotate, validate-tools) |
| `d5723d7` | Polish: test không lộ secret trong log, PAT thiếu/sai, perf, đồng bộ `docs/design.md` §4 |

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước/phase, tự tạo nhánh feature khi cần. **Hỏi trước khi push hoặc tạo PR.**
- Commit và PR: không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài.
- Không commit PAT, mật khẩu Samba, fixture có email thật.
- **Server thật: chỉ đọc.** Mọi thay đổi trên server chỉ đi qua `server/install.sh` (có backup và rollback). Route Traefik của spike S6 **không** áp dụng tay.
- PAT không bao giờ dán vào chat. Người dùng tự ghi thẳng vào `/etc/polym/pat`.
- Không thêm user `polym-gw` vào group `docker`.

## 3. Bản đồ repo

```
Cargo.toml              workspace (edition 2024)
rustfmt.toml            max_width=110, use_small_heuristics="Max"
crates/polym-toolcfg/   thư viện + validator file cấu hình công cụ (dùng chung với launcher sau này)
gateway/                crate polym_gateway; bin polym-gateway (axum) và polym-admin (clap)
  src/onboard/          API onboard (không cần VPN): health, pending, approve, password
  src/private/          API private (qua wt0): me, password, recovery, smb, peers, presence, peer_name, release
  src/admin/            lệnh polym-admin; AdminError Business/Usage/Upstream → exit 1/2/3
  src/netbird*.rs       client NetBird management API (PAT đọc từ file mỗi lần)
  src/recovery.rs       argon2id, semaphore 4 permit, chờ >10 s → 503
  src/reset.rs          điều kiện reset + ghi audit
  src/password.rs       chính sách mật khẩu + kiểm email
  tests/                test tích hợp (wiremock giả NetBird); perf_private.rs là #[ignore]
server/
  install.sh            cài đặt idempotent; --dry-run --skip-traefik --skip-firewall --force-traefik
                        --cleanup-days --inbox-days --bin-dir --rollback; biến POLYM_* ghi đè mặc định
  lib/*.sh              từng bước: preflight, users_dirs, gateway, samba, firewall, traefik, cron(+verify)
  sbin/                 polym-nb-passwd (wrapper sudo đổi mật khẩu NetBird), polym-share-cleanup
  templates/            systemd, sudoers, Samba, nftables, Traefik, cron, gateway.toml.example
  tests/                bats; stub chung server/tests/stubs/_stub dispatch theo tên lệnh; sandbox POLYM_ROOT
.github/workflows/gateway.yml   CI: Rust + job server-scripts (debian:12, shellcheck + bats)
docs/design.md          thiết kế tổng thể; docs/spikes.md kết quả spike S1–S6
specs/001…008           spec từng feature; chỉ 001 đã có plan/tasks và đã implement
```

Tài liệu nguồn cho 001: `specs/001-polym-gateway-server/{spec,plan,research,data-model,quickstart,tasks}.md` và `contracts/` (onboard-api, private-api, polym-admin-cli, server-install, netbird-upstream). Hiến chương: `.specify/memory/constitution.md` (v1.0.0, 10 nguyên tắc).

## 4. Quyết định đã chốt khi implement (spec để mở)

- `/peers` chỉ loại đúng peer đang gọi; các máy khác của cùng user vẫn được liệt kê.
- `polym-admin invite` không ghi vào bảng `audit` (CHECK constraint không có action `invite`); chỉ log sự kiện `audit` qua tracing.
- Chính sách mật khẩu từ chối ký tự điều khiển/xuống dòng → `WEAK_PASSWORD` (wrapper đọc mật khẩu từ một dòng stdin).
- `rustfmt.toml` thêm `use_small_heuristics = "Max"` để khớp kiểu code sẵn có.
- `revoke-recovery` ghi audit `recovery_revoke` với result `ok revoked=N`.
- `smb-rotate` (R8): ghi `<file>.new` → `smbpasswd -s` → rename; smbpasswd lỗi thì xoá `.new`, giữ mật khẩu cũ, exit 3.
- `fix_db_owner` (R17): khi `polym-admin` chạy bằng root, chown DB + `-wal`/`-shm` về `polym-gw`, mode 0600.

## 5. Việc còn lại

### Chặn bởi môi trường thật (không làm được trên máy dev)

- **T071** — cần PAT thật: lưu fixture `GET /api/users` đã ẩn email vào `gateway/tests/fixtures/users-0.84.0.json`, ghi `idp_id` thật vào `docs/spikes.md`, chỉnh `gateway/src/netbird/users.rs` nếu khác research R2.
- **T072** — triển khai lên server theo `quickstart.md` mục 3–4: ping liên tục qua VPN trong lúc chạy `install.sh` (SC-005 ≤ 30 s gián đoạn), chạy reset thật qua unit systemd để xác nhận hardening R18, xác nhận smbd nghe trên `wt0`, ghi kết quả vào `docs/spikes.md`.
- **T073** — spike S5 sau T072: `net use` từ Win11 và Win10 22H2/Win11 24H2 Home nếu có, `Get-SmbConnection | Select Dialect,Signed`, đo `python.exe -B -c "import …"` qua P2P và relay; ghi vào `docs/spikes.md` mục S5. S5 đang chặn spec 004 và 005.

### Điểm chưa xác minh (kiểm trong T071/T072)

- Giá trị `idp_id` thật của user local và Google.
- Traefik có gắn `X-Forwarded-For` như giả định cho audit IP onboard không.
- `docker exec` trong wrapper có chạy được dưới `ProtectSystem=strict` của unit không.
- Kết quả `shellcheck` trên toàn bộ script.

### Việc có thể làm ngay

1. Hỏi người dùng có push nhánh `001-polym-gateway-server` không, để CI chạy shellcheck + bats trên Linux. Sửa cảnh báo nếu có.
2. Sau khi 001 ổn: tạo PR vào `main` (hỏi trước).
3. Feature tiếp theo: chạy `/speckit-plan` cho `specs/002-register-and-approve` (launcher Tauri). Stack launcher đã nêu ở input của `/speckit-plan` 001: Tauri 2 + Rust, SolidJS hoặc Svelte, Lucide; helper riêng `polym-helper` (requireAdministrator); NSIS per-user, RPM Fedora.

## 6. Mẹo môi trường (Windows dev)

- Shell chính PowerShell 5.1; Git Bash dùng được cho script POSIX.
- Chạy bats local: cài `npm i bats@1.11.0` vào thư mục scratchpad rồi gọi
  `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối tới server/tests>`.
  `npx bats` hỏng vì đường dẫn Windows.
- Bit thực thi của script đặt bằng `git update-index --chmod=+x <file>` (NTFS không giữ mode).
- Perf test: `cargo test -p polym-gateway --test perf_private -- --ignored --nocapture` (lần đo gần nhất p95 ≈ 0.6 ms / 2000 request).
- Skill `netbird-docs` tra API NetBird từ `docs/netbird-docs/`; NetBird management 0.84.0, dashboard v2.100.0.

## 7. Bẫy đã gặp

- `tmpfile` gọi trong `$(...)` làm mất mảng dọn dẹp → dùng một `TMP_DIR` duy nhất.
- Hàm bash kết thúc bằng `[ -f x ] && …` trả mã khác 0 dưới `set -e` → dùng `if`.
- `tr </dev/urandom | head` dính SIGPIPE với `pipefail` → đọc input hữu hạn `head -c 1024 /dev/urandom`.
- wiremock trả 404 khi không mock khớp; test PAT sai phải mount mock 401 với priority cao.
