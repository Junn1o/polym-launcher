# Research: Polym Gateway và cài đặt server

Nguồn: `docs/spikes.md` (đo trên server thật ngày 2026-12-06), `/netbird-docs` (`docs/netbird-docs/src/pages/ipa/resources/users.mdx`,
`peers.mdx`, `selfhosted/maintenance/admin-cli.mdx`), constitution v1.0.0.

## R1. Địa chỉ listen và thứ tự khởi động

- **Decision**:
  - Onboard bind `172.30.0.1:8091`. Đây là gateway của network Docker `netbird_netbird`; Traefik gọi thẳng
    IP này, không cần `extra_hosts`.
  - Private bind `<IP wt0>:7000`, IP ghi rõ trong `gateway.toml` (hiện `100.89.253.110`).
  - Cả hai socket bật `IP_FREEBIND` (socket2). Nhờ vậy gateway bind được kể cả khi `wt0` hoặc bridge Docker
    chưa có địa chỉ.
  - Unit systemd: `After=docker.service netbird.service`, `Wants=` hai unit đó, `Restart=always`,
    `RestartSec=5`.
- **Rationale**: Spike S6 cho thấy cổng 8090 đã bị `filebrowser` chiếm và subnet Traefik là `172.30.0.0/24`.
  S5 cho thấy smbd không nghe được trên `wt0` vì khởi động trước khi `wt0` có IP. `IP_FREEBIND` tránh đúng
  lỗi này cho gateway.
- **Alternatives considered**:
  - Bind `0.0.0.0` rồi lọc bằng firewall: vi phạm nguyên tắc V nếu firewall bị tắt.
  - `host.docker.internal:host-gateway`: trỏ `172.17.0.1`, phải sửa `docker-compose.yml`.
  - Retry bind trong vòng lặp: phức tạp hơn `IP_FREEBIND`.

## R2. Phân biệt user local và Google

- **Decision**: Dùng trường `idp_id` của `GET /api/users`. Coi là local khi `idp_id == "local"`, tức trùng id
  connector local trong `idp.db`. Mọi giá trị khác, kể cả rỗng, đều coi là **không phải local**, và reset
  trả `NOT_LOCAL_USER`. Fail-safe theo hướng từ chối.
- **Rationale**: Docs có trường `idp_id` (ví dụ `"okta-abc123"`). `idp.db` trên server có connector
  `local` và `google-dcafv70brh8s738mq5rg`.
- **Chưa xác minh**: giá trị `idp_id` thực tế mà API trả về cho user local và user Google trên 0.84.0.
  **Task đầu tiên khi có PAT**: gọi `GET /api/users` và lưu fixture đã ẩn email vào `gateway/tests/fixtures/`.
  Nếu `idp_id` rỗng thì fallback giải mã `id` (protobuf base64 chứa connector id, như đã thấy trong log
  server).
- **Alternatives considered**: đọc thẳng `idp.db` (gateway không có quyền đọc, và đi vòng qua API); dựa
  vào email `@gmail.com` (sai với Google Workspace).

## R3. `created_at` cho danh sách pending

- **Decision**: `GET /api/users` **không trả `created_at`** (đã xác nhận trong docs; trường chỉ có ở invites).
  Gateway lấy `last_login` nếu có. Nếu không có, dùng thời điểm gateway thấy user pending lần đầu, lưu
  trong bảng `pending_seen(user_id, first_seen_at)`. Sắp xếp theo giá trị này, mới nhất trước.
- **Rationale**: User pending đã đăng nhập ít nhất một lần, nên `last_login` xấp xỉ thời điểm tạo.
  `first_seen` là phương án dự phòng ổn định.
- **Alternatives considered**: đọc bảng `users.created_at` trong `store.db` (truy cập DB trực tiếp, sai
  ranh giới); bỏ hẳn thời gian (UI cần "tạo X phút trước").

## R4. Đổi tên peer

- **Decision**: Đổi tên theo hai bước. Bước 1 gọi `GET /api/peers/{id}` để lấy cấu hình hiện tại. Bước 2 gọi
  `PUT /api/peers/{id}` với `name` mới, kèm **giữ nguyên** `ssh_enabled`, `login_expiration_enabled`,
  `inactivity_expiration_enabled` và `approval_required` (nếu có).
- **Rationale**: Docs ghi `name`, `ssh_enabled`, `login_expiration_enabled`, `inactivity_expiration_enabled`
  đều `required=true`. Thiếu trường hoặc gửi mặc định có thể tắt hay bật nhầm SSH và login expiration.
- **Thêm**: từ chối tên trùng peer khác, so sánh không phân biệt hoa thường, mã `NAME_TAKEN`. Đây là yêu cầu
  từ spec 007 (FR-005), cần bổ sung vào FR-026 của spec này.
- **Alternatives considered**: gửi riêng `name` (bị API từ chối hoặc gây hiệu ứng phụ).

## R5. Xác định danh tính (private)

- **Decision**:
  - Lấy IP nguồn từ socket (không đọc header vì không có proxy ở giữa).
  - Gọi `GET /api/peers` và `GET /api/users`, cache toàn bộ 60 giây. Một request làm mới cache dùng chung
    cho mọi request đang chờ (single-flight).
  - Map `peer.ip → peer`, rồi `peer.user_id → user`.
  - Peer không có `user_id` (setup key), hoặc IP không khớp peer nào, trả `UNKNOWN_PEER` (403).
- **Rationale**: FR-020 cho phép cache 60 giây. Quy mô vài chục peer nên tải hai danh sách là rẻ.
- **Alternatives considered**: gọi `GET /api/peers?ip=` từng request (docs không có filter này); cache
  vĩnh viễn (vi phạm FR-020).

## R6. Recovery key

- **Decision**:
  - Key là 32 byte từ OS RNG, mã hoá base64url không padding (43 ký tự), trả về đúng một lần.
  - Băm bằng argon2id (m=19 MiB, t=2, p=1, salt 16 byte), lưu chuỗi PHC.
  - Khoá chính duy nhất là `(user_id, device_id)`; đăng ký lại thì UPSERT.
  - Reset offline: email → user_id (qua `/api/users`) → dòng `(user_id, device_id)` → verify. Mọi trường
    hợp không khớp đều trả cùng `INVALID_KEY` với độ trễ tương đương, để không lộ email nào tồn tại.
- **Rationale**: Thiết kế 3.6 và FR-022. Tham số argon2id theo khuyến nghị OWASP.
- **Alternatives considered**: HMAC với pepper (nếu lộ pepper thì lộ toàn bộ); bcrypt (argon2 đã có trong
  stack).

## R7. Đổi mật khẩu qua wrapper

- **Decision**:
  - Gateway chạy `sudo -n /usr/local/sbin/polym-nb-passwd <email>`, ghi mật khẩu qua stdin rồi đóng stdin.
  - Wrapper (bash, `set -euo pipefail`) kiểm tra email bằng regex `^[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}$`,
    rồi chạy:
    `docker exec -i netbird-server /go/bin/netbird-server --config /etc/netbird/config.yaml admin user change-password --email "$1" --password-file -`.
  - Timeout 30 giây. Exit code khác 0 thì trả `UPSTREAM_UNAVAILABLE` và ghi stderr đã lọc.
- **Rationale**: Spike S4 đã xác minh lệnh này trên server. Mật khẩu không xuất hiện trong argv.
- **Alternatives considered**:
  - `--user-id` an toàn hơn về trùng email, nhưng thiết kế 4.3 chốt email. Email là duy nhất trong embedded
    IdP. Có thể đổi sau.
  - REST `PUT /api/users/{id}/password`: cần `old_password` và chỉ dùng cho chính user.
  - Thêm `polym-gw` vào group docker: tương đương root.

## R8. Credential Samba và `smb-rotate`

- **Decision**:
  - Mật khẩu nằm ở `/etc/polym/smb-password` (0640 root:polym-gw). Gateway đọc file mỗi lần có request, nên
    không cần restart sau khi đổi.
  - `polym-admin smb-rotate` (chạy root) làm theo thứ tự:
    1. sinh 24 ký tự ngẫu nhiên;
    2. ghi `smb-password.new`;
    3. chạy `smbpasswd -s polym` với mật khẩu qua stdin;
    4. nếu thành công thì `rename` `.new` đè lên file cũ (atomic);
    5. nếu `smbpasswd` thất bại thì xoá `.new`, mật khẩu cũ vẫn dùng được.
  - Host trả về cho launcher là `dns_label` của peer server, lấy từ `/api/peers` qua IP `wt0`.
- **Rationale**: Đáp ứng FR-043 (thất bại giữa chừng thì giữ mật khẩu cũ) và FR-024.
- **Alternatives considered**: lưu mật khẩu trong SQLite (khó xoay vòng atomic với Samba).

## R9. Samba

- **Decision**:
  - Script ghi `/etc/samba/polym.conf` (3 share theo design 3.7) và thêm `include = /etc/samba/polym.conf`
    vào cuối `smb.conf`.
  - Trong `[global]` có sẵn, chỉ sửa hai tham số qua một khối có marker: `map to guest = never`,
    `wide links = no`.
  - Giữ nguyên `interfaces = lo wt0`, `bind interfaces only = yes`, `server min protocol = SMB3`,
    `server signing = required` (đã có sẵn).
  - Drop-in `/etc/systemd/system/smbd.service.d/polym.conf` với `After=netbird.service` và
    `Wants=netbird.service`, kèm `ExecStartPre` chờ `wt0` có IPv4 (tối đa 60 s).
  - Kiểm tra sau cài: `ss -ltn` phải có `100.89.253.110:445`.
- **Rationale**: Spike S5: smbd chỉ nghe `127.0.0.1:445`. Share `[polym]` cũ phải giữ nguyên (FR-052).
- **Chưa xác minh**: tên unit NetBird trên host (dự kiến `netbird.service`). Script kiểm tra bằng
  `systemctl list-units` trước khi ghi drop-in.
- **Alternatives considered**: `bind interfaces only = no` cộng firewall (mở 445 trên mọi interface nếu
  firewall tắt).

## R10. Firewall

- **Decision**: Dùng bảng nftables riêng `table inet polym` (file `/etc/nftables.d/polym.nft`, nạp bằng unit
  `polym-nft.service`), chain input ở priority `filter - 1`. Các rule:
  - `tcp dport 8091 ip saddr != 172.30.0.0/24 drop`
  - `tcp dport { 139, 445, 7000 } iifname != { "wt0", "lo" } drop`

  Script không flush ruleset, không đụng chain của Docker, và không chặn SSH hay cổng NetBird.
- **Rationale**: Firewall host hiện tắt hoàn toàn (S5). Docker dùng iptables-nft, nên một bảng riêng không xung
  đột. Chỉ drop đúng các cổng của Polym nên rủi ro tự khoá SSH bằng 0.
- **Alternatives considered**: ufw (ghi đè chain, dễ xung đột với Docker); firewalld (chưa cài).

## R11. Traefik route

- **Decision**:
  - Ghép khối `http.routers.polym-onboard` và `http.services.polym-gateway` vào `traefik-dynamic.yaml`, giữ
    khối `tcp` có sẵn. Ghi bằng `cat tmp > traefik-dynamic.yaml` để giữ inode (file bind-mount).
  - Priority 200, entryPoint `websecure`, certResolver `letsencrypt`, url `http://172.30.0.1:8091`.
  - Kiểm tra sau khi ghi:
    - `/polym/onboard/health` trả `200`;
    - `/api/users` không có auth vẫn trả `401` (route NetBird cũ còn sống);
    - trang dashboard `/` trả `200`.
  - Nếu kiểm tra thất bại thì tự rollback từ backup.
- **Rationale**: Spike S6.
- **Alternatives considered**: Docker label trên một container giả (gateway chạy trên host nên không áp dụng).

## R12. Release

- **Decision**: `GET /release` trả `/disk/polym/release/launcher/manifest.json`. `GET /release/{file}` dùng
  `tower_http::services::ServeDir` gốc tại `/disk/polym/release/launcher/` (hỗ trợ Range, từ chối `..`).
  Không có manifest thì trả 404 `NOT_FOUND`.
- **Rationale**: FR-027 và thiết kế 3.11.

## R13. Mã lỗi và giới hạn

- **Decision**:
  - Lỗi trả JSON `{"error":{"code":"…","message":"…"}}`.
  - Giới hạn body: onboard 16 KiB, private 64 KiB.
  - Timeout gọi NetBird là 10 s; NetBird lỗi thì trả 503 `UPSTREAM_UNAVAILABLE`.
  - Bảng mã lỗi đầy đủ ở `contracts/onboard-api.md`.
- **Rationale**: FR-003 và edge case body quá lớn.

## R14. Test và staging

- **Decision**:
  - Unit và contract test dùng NetBird giả (wiremock), fixture lấy từ output thật (R2).
  - Test reset viết trước (constitution X), phủ ma trận role × idp × key × policy.
  - E2E trên server thật bằng user test `polym-e2e@…`. Chỉ chạy khi admin bật biến môi trường
    `POLYM_E2E=1`.
  - Script cài test trong container `debian:12` có Samba và nftables giả lập.
- **Rationale**: Chưa có staging (TODO(STAGING_SERVER)).
