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
  - Lúc khởi động và mỗi 60 s, gateway so IPv4 hiện tại của `wt0` với `private_listen`. Khác nhau (hoặc `wt0`
    chưa có IP) thì log cảnh báo và `/health` trả `vpn_ip: "mismatch"`; admin chạy lại `install.sh` để cập
    nhật config (spec FR-010, Clarify Q3).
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

## R3. `registered_at_estimate` cho danh sách pending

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
  - Private: lấy IP nguồn từ socket. Không đọc header vì không có proxy ở giữa. (Onboard xem R15.)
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
    hợp không khớp đều trả cùng `INVALID_KEY` với độ trễ tương đương, để không lộ email nào tồn tại. Khi
    không có dòng nào, vẫn chạy verify trên một hash giả để giữ thời gian xử lý.
  - Giới hạn tài nguyên (spec Edge Cases, Clarify Q5): `tokio::sync::Semaphore` 4 permit bao quanh mọi lần
    verify/hash argon2 (chạy trong `spawn_blocking`). Chờ permit quá 10 s thì trả 503
    `UPSTREAM_UNAVAILABLE`. Không giới hạn theo IP (D14).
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
  - Khối marker đặt `bind interfaces only = no`: smbd nghe mọi interface, nftables (R10) chặn 139/445
    ngoài `wt0`/`lo`. Bước firewall chạy trước bước Samba. Giữ nguyên `server min protocol = SMB3`,
    `server signing = required` (đã có sẵn).
  - Drop-in `/etc/systemd/system/smbd.service.d/polym.conf` với `After=netbird.service` và
    `Wants=netbird.service`, kèm `ExecStartPre` chờ `wt0` có IPv4 (tối đa 60 s).
  - Kiểm tra sau cài: `ss -ltn` phải có `0.0.0.0:445` (hoặc `*:445`, `[::]:445`).
- **Rationale**: Spike S5: smbd chỉ nghe `127.0.0.1:445`. Lần cài thật 2026-12-06: `wt0` đã có IPv4
  trước khi smbd khởi động (ExecStartPre thành công) mà smbd vẫn chỉ nghe `127.0.0.1`, nên
  `interfaces = lo wt0` + `bind interfaces only = yes` không dùng được với `wt0`. Share `[polym]` cũ
  phải giữ nguyên (FR-052).
- **Chưa xác minh**: tên unit NetBird trên host (dự kiến `netbird.service`). Script kiểm tra bằng
  `systemctl list-units` trước khi ghi drop-in.
- **Alternatives considered**: `interfaces = lo <wt0 IP>/16` (bind theo IP). Không chọn; người dùng
  chọn bind mọi interface. Rủi ro: chạy với `--skip-firewall` thì 445 mở trên LAN.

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
  - Phát hiện sửa tay (spec Edge Cases): khối Polym nằm giữa hai dòng marker `# BEGIN polym` / `# END polym`.
    Sau mỗi lần ghi, lưu sha256 của khối vào `/var/lib/polym/traefik-block.sha256`. Lần chạy sau, nếu khối
    hiện tại khác hash đã lưu và khác template mới thì dừng `[FAIL]`, in diff, không ghi đè. Admin dùng
    `--force-traefik` sau khi xem diff.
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

## R15. IP client ở onboard

- **Decision**: Socket peer của onboard luôn là Traefik. Chỉ khi socket peer bằng `trusted_proxy`
  (`172.30.0.10`), gateway lấy **giá trị cuối cùng** (phải nhất) của `X-Forwarded-For` làm IP client; đó là
  giá trị Traefik tự thêm, client không giả được. Header thiếu, sai cú pháp, hoặc socket peer khác thì dùng
  IP socket. Dùng cho audit (FR-004) và log.
- **Rationale**: Clarify Q4. Traefik nối IP client vào cuối header, phần đầu header do client tự gửi được.
- **Alternatives considered**: lấy giá trị đầu tiên (giả mạo được); bật `forwardedHeaders.trustedIPs`
  trong Traefik (phải sửa cấu hình entryPoint của NetBird).

## R16. Approve đồng thời

- **Decision**: Mutex theo `user_id` (map `DashMap<String, Arc<Mutex<()>>>`, dọn khi nhả). Trong khoá: đọc
  lại user bỏ qua cache → không pending thì 409 → gọi approve. NetBird trả lỗi 4xx thì đọc lại user lần nữa;
  đã active thì trả 409 `NOT_PENDING`, ngược lại 503.
- **Rationale**: Edge case "hai yêu cầu duyệt cùng lúc": một 200, một 409, không 5xx.

## R17. `polym-admin` và quyền file DB

- **Decision**: `polym-admin` chạy bằng root (cần cho `smbpasswd` và `/etc/polym`). Sau khi mở DB, và trước
  khi thoát, chown `gateway.db`, `gateway.db-wal`, `gateway.db-shm` (nếu có) về `polym-gw:polym-gw` mode
  0600. Lệnh không dùng DB (`invite`, `validate-tools`) không mở DB.
- **Rationale**: SQLite WAL tạo `-wal`/`-shm` theo user mở trước; nếu là root thì gateway mất quyền ghi.
- **Alternatives considered**: hạ quyền toàn tiến trình (smb-rotate vẫn cần root); gọi API nội bộ của
  gateway (thêm một listener).

## R18. Hardening unit systemd

- **Decision**: `User=polym-gw`, `NoNewPrivileges=no` (bắt buộc, vì `sudo` là setuid), `ProtectSystem=strict`,
  `ReadWritePaths=/var/lib/polym -/run/sudo`, `ProtectHome=yes`, `PrivateTmp=yes`, `ProtectKernelTunables=yes`,
  `RestrictAddressFamilies=AF_INET AF_INET6 AF_UNIX AF_NETLINK`. E2E (T072) phải chạy reset thật qua unit để
  xác nhận `sudo` → `docker exec` hoạt động; nếu `docker exec` không kết nối được `/run/docker.sock` thì thêm
  `-/run/docker.sock` vào `ReadWritePaths`.
- **Rationale**: Phân tích U1. `NoNewPrivileges=yes` làm `sudo` thất bại.
- **Sửa 2026-12-08** (E2E của 003): với `User=` khác root, systemd tự bật NoNewPrivileges khi có
  `RestrictAddressFamilies=`, `ProtectKernelTunables=`, `ProtectKernelModules=` hoặc `LockPersonality=` (và các
  mục liệt kê trong comment của unit), dù đã ghi `NoNewPrivileges=no`. Tiến trình thật có `NoNewPrivs: 1`, wrapper
  báo `The "no new privileges" flag is set`. Đã bỏ các mục đó khỏi unit; `install.bats` chặn chúng quay lại.

## R19. Dọn `share`

- **Decision**: Script `/usr/local/sbin/polym-share-cleanup` đọc `/etc/default/polym-cleanup`
  (`CLEANUP_DAYS=7`, `INBOX_DAYS=30`). Xoá file ngoài `_inbox` có `-mtime +CLEANUP_DAYS`; xoá file trong
  `_inbox/*/` có `-mtime +INBOX_DAYS`; xoá thư mục rỗng trừ `_inbox` và `_inbox/<user>`. `install.sh` nhận
  `--cleanup-days N`, `--inbox-days M`; file default chỉ ghi khi chưa có hoặc khi có cờ.
- **Rationale**: FR-055 sau Clarify Q1.

## R20. Cập nhật IP trong `gateway.toml` khi chạy lại script

- **Decision**: `install.sh` coi `gateway.toml` là file admin được sửa, nhưng 3 khoá IP do script quản lý:
  `private_listen`, `server_wt0_ip` (từ IPv4 hiện tại của `wt0`) và `trusted_proxy` (từ
  `docker inspect` IP của container Traefik trên network `netbird_netbird`). Chưa có file thì tạo từ template.
  Có rồi thì chỉ thay giá trị 3 khoá này (giữ comment và các khoá khác), backup trước, báo `[CHANGED]` và
  restart `polym-gateway`; trùng thì `[SKIP]`.
- Preflight cảnh báo nếu compose không khai `ipv4_address` cho Traefik: IP có thể đổi khi container được tạo
  lại. Khi đó audit onboard rơi về IP socket (an toàn, chỉ mất IP client) cho tới lần chạy script kế tiếp.
- **Rationale**: Clarify Q3 ("chạy lại script để cập nhật") và phân tích U3: `172.30.0.10` chưa chắc tĩnh.
- **Alternatives considered**: gateway tự đọc `wt0`/Traefik lúc chạy (gateway cần quyền docker, vi phạm
  nguyên tắc II); ghi đè toàn bộ file (mất chỉnh sửa của admin).
