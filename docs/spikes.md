# Polym Launcher: Kết quả spike S1–S6

> Thực hiện ngày 2026-12-06 trên server `junnio-homelab` (SSH host `local`) và máy dev Windows 11.
> Nguồn đối chiếu: skill `/netbird-docs` (`docs/netbird-docs/src/pages/...`) và source NetBird tag `v0.84.1` trên GitHub.
> Trên server chỉ chạy lệnh đọc. Ngoại lệ duy nhất là S6: đã backup cấu hình Traefik, **chưa** áp dụng route.

## Version thực tế

| Thành phần | Version | Cách lấy |
|---|---|---|
| Debian | 12.15, kernel `6.1.0-56-amd64` | `cat /etc/debian_version`, `uname -r` |
| Docker / Compose | 29.10.1 / v5.8.0 | `docker --version`, `docker compose version` |
| netbird-server (combined: mgmt + signal + relay + Dex) | **0.84.0**, image `netbirdio/netbird-server:latest` `sha256:e439e43e8db3…` | `docker logs netbird-server \| grep "management server version"` (binary không có `--version`) |
| netbird-dashboard | **v2.100.0**, `sha256:0b06599c1ce9…` | label `org.opencontainers.image.version` |
| Traefik | **3.6.25** (`traefik:v3.6`) | `docker exec netbird-traefik traefik version` |
| NetBird client trên host | 0.83.2, IP `wt0` = `100.89.253.110/16` | `netbird version`, `ip -br addr` |
| NetBird client trên máy dev | 0.84.1 (2026-12-08: 0.85.0) | `netbird version` |
| netbird-server sau nâng cấp (2026-12-08) | **0.85.0**, image `latest` build 2026-12-07 | `install.sh` preflight |
| Samba | 4.17.12-Debian | `/usr/sbin/smbd -V` |
| Máy dev Windows | Windows 11, DisplayVersion 26H2 | registry `CurrentVersion` |

Thư mục cài NetBird: `/home/junnio/netbird` (`docker-compose.yml`, `config.yaml`, `traefik-dynamic.yaml`, `dashboard.env`, `proxy.env`). Domain: `vpn.junnio.online`. Data volume: `/disk/docker/volumes/netbird_netbird_data/_data` (`store.db`, `idp.db`, SQLite).

---

## S1: Endpoint invite có cần PAT không

**Kết luận: KHÔNG cần PAT.** Launcher gọi thẳng management, không cần proxy qua gateway. Bỏ `/polym/onboard/invite/*` khỏi hợp đồng API (mục 4.1).

Endpoint:
- `GET https://vpn.junnio.online/api/users/invites/{token}` → `{email, name, expires_at, valid, invited_by}`
- `POST https://vpn.junnio.online/api/users/invites/{token}/accept`, body `{"password": "..."}`. Policy: ≥ 8 ký tự, có ít nhất 1 chữ hoa, 1 số, 1 ký tự đặc biệt.

Docs (`ipa/resources/users.mdx`) ghi cả hai endpoint là *"unauthenticated and protected by the token itself"*. Ví dụ cURL trong docs có kèm header `Authorization: Token <TOKEN>`, nhưng đó chỉ là template sinh tự động, không đúng với 2 endpoint này.

Test thật, không gửi header `Authorization`:

| Request | Kết quả |
|---|---|
| `GET /api/users` (đối chứng) | `401 {"message":"no valid authentication provided"}` |
| `GET /api/users/invites/nbi_polymspikefaketoken…` | `422 {"message":"invalid invite token: invalid token length"}` |
| `GET /api/users/invites/nbi_000000000000000000000000000000000000` | `422 {"message":"invalid invite token: checksum does not match"}` |
| `POST /api/users/invites/<cùng token>/accept` | `422`, cùng thông báo |

Request không bị chặn ở tầng auth (không trả `401`) mà đi thẳng tới bước validate token. Vậy endpoint không cần PAT.

Ghi chú:
- Token có dạng `nbi_` + 36 ký tự, có checksum. Launcher có thể kiểm tra sơ bộ độ dài và tiền tố trước khi gọi.
- Link mời có dạng `https://vpn.junnio.online/invite?token=<token>`. Launcher tách tham số `token`.
- Chưa test với token thật, vì hiện có 0 invite (`user_invites`) và tạo invite là thao tác ghi. Khi test E2E cần tạo 1 invite thật để xác nhận response `200` và mã lỗi khi token hết hạn.

## S2: User approval trên self-hosted

**Kết luận: Đã hỗ trợ và setting đã bật sẵn. Không cần nâng cấp hay sửa gì.**

- Yêu cầu theo docs (`help/troubleshooting-account-access.mdx`): dashboard ≥ v2.93.0, management ≥ v0.80.0. Server đang chạy dashboard v2.100.0 và management 0.84.0, đều đạt.
- Setting: Dashboard → *Settings → Authentication → User Approval Required*. Field trong API là `settings.extra.user_approval_required` (`GET/PUT /api/accounts/{id}`, cần PAT).
- Giá trị hiện tại, đọc read-only bằng `python3 -I` với URI `file:…/store.db?mode=ro` từ bảng `accounts`:
  - `settings_extra_user_approval_required = 1`
  - `settings_extra_peer_approval_enabled = 0`
- Docs ghi approval áp dụng cho user *"joining via domain matching"*. Thực tế trên server này, user **Google SSO cũng bị pending**. Log `netbird-server` lúc 2026-12-06T06:30:54Z có userID connector `google-…` và lỗi `user is pending approval by owner np****8@gmail.com`.
- IdP connector trong `idp.db`: `local` (Email) và `google-dcafv70brh8s738mq5rg` (Google). Google đã cấu hình.
- Endpoint gateway sẽ dùng:
  - `GET /api/users`, lọc `pending_approval == true` (bảng `users` có cột `pending_approval` và `blocked`; user pending thì cả hai đều `true`)
  - `POST /api/users/{userId}/approve`
  - `DELETE /api/users/{userId}/reject`
- Hiện tại không có user nào đang pending. DB có 1 owner, 1 admin và 13 user, **chưa có service user** (`is_service_user = 0` ở tất cả). Cần tạo service user `polym-gateway` và PAT theo mục 4.3 của thiết kế.

## S3: `netbird up` / `netbird status --json` báo trạng thái thế nào

**Kết luận: Từ `status --json` không phân biệt được pending/blocked với NeedsLogin. Phải đọc lỗi của `netbird up`, hoặc hỏi gateway `/pending`.**

Giá trị `daemonStatus` (source `client/internal/state.go`, v0.84.1):
`Idle`, `Connecting`, `Connected`, `NeedsLogin`, `LoginFailed`, `SessionExpired`.

Quan sát thật trên máy dev (client 0.84.1, chưa đăng nhập):
```json
{"daemonStatus":"Idle","management":{"url":"https://vpn.junnio.online:443","connected":false,"error":""},
 "netbirdIp":"","fqdn":"","peers":{"total":0,"connected":0}, "profileName":"default", ...}
```
Các field launcher cần: `daemonStatus`, `management.url`, `management.connected`, `management.error`, `netbirdIp`, `fqdn`, `peers.connected`, `peers.total`.

Pending và blocked đi theo đường sau (source v0.84.1):
- Management trả lỗi kiểu `PermissionDenied` (`shared/management/status/error.go`) với một trong các thông báo:
  - `user is pending approval`
  - `user is pending approval by owner <email>`
  - `user is blocked`
- Client (`client/internal/connect.go`) gặp gRPC `codes.PermissionDenied` thì chạy `state.Set(StatusNeedsLogin)` rồi dừng retry. Vì vậy `status --json` chỉ thấy `NeedsLogin`.
- `SessionExpired` không được set trực tiếp. Daemon trả giá trị này khi trạng thái là `NeedsLogin` trong lúc session trước đó còn active.

Map đề xuất cho state machine (mục 3.1):

| Tín hiệu | State |
|---|---|
| `daemonStatus=Connected` | `Connected` |
| `Connecting` | đang kết nối |
| `Idle` hoặc `NeedsLogin`, chưa chạy `up` | `S_WELCOME` |
| stderr/exit của `netbird up` chứa `pending approval` | `S_PENDING` |
| stderr chứa `user is blocked` | `S_ERROR` "Tài khoản bị khoá" |
| `NeedsLogin` ngay sau khi trình duyệt đăng nhập xong, không có chuỗi rõ ràng | gọi `GET /polym/onboard/pending`: có user mới thì `S_PENDING`, không có thì `S_WELCOME` |
| `LoginFailed` | `S_ERROR` |
| `SessionExpired` | `S_WELCOME` kèm thông báo hết phiên |
| `management.url` khác `https://vpn.junnio.online:443` | `netbird down`, rồi `netbird up --management-url https://vpn.junnio.online:443` |

**Chưa xác minh** (cần test E2E với một tài khoản pending thật):
- Chuỗi lỗi chính xác mà `netbird up` in ra stderr khi pending (bị bọc bởi `wrapErr`).
- `management.error` trong `status --json` có chứa thông báo pending hay không.
- Mã gRPC trên đường truyền. Source mới xác nhận lớp `status.Error`; lớp chuyển sang gRPC chưa đọc.

Parser phải match theo chuỗi con không phân biệt hoa thường, và luôn có nhánh fallback gọi `/pending`.

## S4: Admin CLI change-password

**Kết luận: Cú pháp khớp docs. Đã chạy đổi mật khẩu thật qua gateway trên server 0.85.0 (E2E của 003, 2026-12-08). Đổi mật khẩu không cắt phiên của peer: `netbird up` sau khi đổi kết nối lại mà không mở trình duyệt.**

Lệnh cho wrapper `polym-nb-passwd` (mật khẩu đi qua stdin):
```bash
printf '%s\n' "$NEW_PASSWORD" | docker exec -i netbird-server \
  /go/bin/netbird-server --config /etc/netbird/config.yaml \
  admin user change-password --email "$EMAIL" --password-file -
```

Output `admin user change-password --help` trên server:
```
Usage:
  combined admin user change-password (--email email | --user-id id) (--password password | --password-file path) [flags]
Aliases:
  change-password, set-password
Flags:
      --email string           User email
      --password string        New password for the user
      --password-file string   Read new password from file ('-' for stdin)
      --user-id string         User ID
Global Flags:
  -c, --config string   path to configuration file (required)
```

Ghi chú:
- Tên container là `netbird-server`, binary `/go/bin/netbird-server`, config `/etc/netbird/config.yaml` (mount từ `/home/junnio/netbird/config.yaml`). Bố cục khớp mục "Combined container" trong `selfhosted/maintenance/admin-cli.mdx`.
- Nên dùng `--user-id` thay cho `--email` để tránh nhầm user. Gateway đã có `user_id` từ API.
- Không dùng `--password`, vì mật khẩu sẽ lộ trong process list.
- Docs nói lệnh xoá session local đang active. Thực tế ở 0.85.0: phiên của peer NetBird vẫn còn; `down` rồi `up`
  kết nối lại trong khoảng 6 giây, không cần đăng nhập. Phiên dashboard chưa kiểm.
- CLI cùng version với server. Sau khi nâng cấp image, phải start server một lần trước khi dùng CLI (cảnh báo trong docs).
- Docs không cung cấp REST API cho admin đặt lại mật khẩu. `PUT /api/users/{userId}/password` cần `old_password` và chỉ dùng cho chính user, nên không dùng được cho reset.
- User `junnio` thuộc group `docker` (tương đương root). Khi chạy `sudo` thì phải nhập mật khẩu. Wrapper chạy qua sudoers, đúng như thiết kế.

## S5: SMB3 + signing qua NetBird, tốc độ Python qua relay so với P2P

**Kết luận: CHƯA THỰC HIỆN ĐƯỢC.** Thiếu điều kiện tiên quyết. Các phát hiện liên quan:

- Samba **đã cài và đang chạy** (`smbd` active), cấu hình đang có (`testparm -s`):
  - `interfaces = lo wt0`, `bind interfaces only = Yes`, `server min protocol = SMB3`, `server signing = required`, `restrict anonymous = 2`
  - `map to guest = Bad User` (thiết kế yêu cầu `never`)
  - `wide links = Yes` (nên tắt)
  - Có sẵn share `[polym]`: `path = /srv/polym-share`, `valid users = @polym-admins`, rw. Thiết kế dùng `/disk/polym/{share,release,tool}` và user `polym`. Cần quyết định giữ hay thay share này.
- **smbd hiện chỉ listen `127.0.0.1:445` và `:139`, không listen trên `100.89.253.110`** (`ss -ltnp`). Có thể smbd khởi động trước khi `wt0` có IP, mà `bind interfaces only` không tự bind lại. Hiện client không tới được SMB qua NetBird. Cách sửa dự kiến: thêm `After=netbird.service` cho `smbd`, hoặc restart smbd sau khi `wt0` lên. Chưa sửa.
  - Cập nhật 2026-12-06 (cài thật lần đầu): drop-in `After=netbird.service` + chờ `wt0` có IPv4 đã chạy đúng, smbd vẫn chỉ nghe `127.0.0.1`. Nguyên nhân không phải thứ tự khởi động: smbd không bind `wt0` theo tên. Đã đổi sang `bind interfaces only = no`, giới hạn 139/445 bằng nftables (research R9).
- Chưa có `/disk/polym`, `/etc/polym` và share theo thiết kế.
- NetBird client trên máy dev đang `Idle` (chưa đăng nhập). Không có máy Windows 10 22H2. Máy dev là Win11 **26H2**, không phải 24H2.
- Firewall host: `nftables`, `ufw`, `firewalld` đều inactive. Cần thêm rule cho cổng 445/7000 (chỉ `wt0`) và cổng onboard.

Việc cần làm để chạy S5:
1. Sửa bind smbd trên `wt0`.
2. Tạo share thử với user `polym`.
3. Kết nối máy dev, chạy `net use T: \\<peer>.<nb-dns>\polym-tool`.
4. Kiểm tra dialect bằng `Get-SmbConnection | Select Dialect,Signed`.
5. Đo `python.exe -B -c "import <lib>"` với kết nối P2P, rồi lặp lại với relay (chặn UDP để ép relay).
6. Lặp lại trên Win10 22H2 và Win11 24H2 Home.

### Kết quả lần chạy 2026-12-06 (sau khi cài `install.sh` lên server)

Đã làm bước 1–4 trên máy dev Win11 26H2, NetBird client 0.84.1, kết nối qua VPN:

- smbd nghe `0.0.0.0:445` và `[::]:445` (`bind interfaces only = no`). nftables chặn 445/7000 từ LAN: `192.168.1.52:445` và `:7000` không kết nối được.
- `net use \\junnio-homelab.netbird.selfhosted\polym-tool` lỗi `System error 67`. Tên NetBird không phân giải được trên máy dev: `wt0` không có DNS server, `Nameservers: 0/0`, không có NRPT rule. Có thể do DNS management tắt, hoặc do Cloudflare WARP. Vì vậy `GET /smb-credential` trả thêm `ip`, và client map share bằng IP.
- `net use \\100.89.253.110\polym-tool` bằng user `polym` thành công. Ghi vào `polym-tool` và `polym-release` bị từ chối. Ghi vào `polym-share` được.
- `Get-SmbConnection`: `Dialect 3.1.1`, `Signed False`. Phía server `smbstatus -b` báo `SMB3_11`, encryption `AES-128-GCM`, signing `AES-128-GMAC`. Phiên được mã hóa, nên Windows báo `Signed=False`. Mã hóa SMB3 đã bảo đảm toàn vẹn. **Đạt** yêu cầu SMB3 + ký.
- Chưa làm: bước 5 (đo import Python qua P2P và qua relay) và bước 6 (Win10 22H2, Win11 24H2 Home).

### Kết quả bước 5 (2026-12-10, E2E 005)

Python 3.12.10 embeddable trên `T:\_runtime\python-3.12`, `requests` 2.34.2 và `Pillow` 13.0.0 đã compileall bằng
chính Python 3.12. `demo/s5.py` import cả hai rồi in thời gian. Đo từ lúc bấm thẻ đến dòng đầu trong tab log (CDP):

| Kết nối | Bấm → dòng đầu (ms) | Thời gian import trong script (s) |
|---|---|---|
| P2P, `host/host` LAN, 0,5 ms | 2993, 1899, 2017, 1952, 1836 | 2,54, 1,71, 1,83, 1,76, 1,66 |
| Relay (`NB_FORCE_RELAY=true`, `rels://vpn.junnio.online:443`) | 4626, 3226, 2758, 2861, 3190 | 3,90, 2,91, 2,44, 2,31, 2,58 |

Lần chạy đầu sau khi gắn ổ (P2P): tổng 3 s. Cùng script trên đĩa local: 0,41 s. **Đạt** SC-005 (P2P < 5 s, relay
< 15 s). Chưa đo P2P qua Internet (hai máy khác mạng) và bước 6.

## S6: Cấu hình Traefik thật và route `/polym/onboard`

**Kết luận: Phương án A làm được. Thiết kế mục 2.1 có 3 chỗ phải sửa:** cổng 8090 đã bị dùng, IP bridge khác, và file dynamic là bind-mount một file.

Cấu hình thật (`/home/junnio/netbird/docker-compose.yml`, service `traefik`, container `netbird-traefik`):

| Mục | Giá trị |
|---|---|
| EntryPoint HTTPS | `websecure` (`:443`). `web` (`:80`) redirect sang `websecure` |
| certResolver | `letsencrypt` (ACME TLS challenge, storage `/letsencrypt/acme.json`) |
| File provider | `--providers.file.filename=/etc/traefik/dynamic.yaml`. Host path `/home/junnio/netbird/traefik-dynamic.yaml`, mount **một file**, `:ro` |
| Nội dung dynamic hiện tại | chỉ có `tcp.serversTransports.pp-v2` (proxy protocol v2 cho `netbird-proxy`) |
| Docker network | `netbird_netbird`, subnet `172.30.0.0/24`, gateway **`172.30.0.1`**. IP Traefik `172.30.0.10` |
| `extra_hosts` | chưa có |
| Router NetBird đang có | `netbird-grpc` và `netbird-backend` (priority 100, `PathPrefix` `/signalexchange.SignalExchange/`, `/management.*`, `/relay`, `/ws-proxy/`, `/api`, `/oauth2`). `netbird-dashboard` (priority 1, chỉ `Host`). TCP `proxy-passthrough` `HostSNI(*)` (priority 1) |
| Hiện trạng `/polym/onboard/health` | `404 text/html` (dashboard trả về). Chưa có route |

Khác với thiết kế:
1. **Cổng 8090 đã bị `filebrowser` chiếm** (`0.0.0.0:8090->80/tcp`). Gateway onboard phải dùng cổng khác. Đề xuất **8091**. Cổng 7000 đang trống.
2. Traefik nằm trong network `netbird_netbird`, không phải bridge mặc định. Trong container, `host-gateway` sẽ trỏ tới `172.17.0.1` (docker0). Cách gọn hơn: gateway listen ở **`172.30.0.1:8091`**, Traefik gọi thẳng IP này. Không cần `extra_hosts`, không phải sửa `docker-compose.yml`.
3. File dynamic là bind-mount **một file**. Nếu trình soạn thảo ghi bằng cách tạo file mới rồi rename (đổi inode, hiện inode là `4063421`), container vẫn thấy bản cũ. Phải ghi đè tại chỗ (`cat new > traefik-dynamic.yaml`), hoặc chạy `docker compose up -d traefik` sau khi sửa.

**Backup đã làm** (không thay đổi file gốc):
```
/home/junnio/polym-backup/traefik-20261206/
  docker-compose.yml          a1f4c1da8eb434e3a498a58375a6fa558efb99db4da375afbd311aa78a5021b1
  traefik-dynamic.yaml        b7850eee5d7a695ae00262c5b5a2d90fc1b815cc3c3bbfb686994053b9aad112
  netbird-traefik.inspect.json
  SHA256SUMS
```
Checksum của bản backup trùng với file gốc tại thời điểm backup.

**Route đề xuất (CHƯA áp dụng).** Nội dung mới đầy đủ của `traefik-dynamic.yaml`, giữ nguyên phần `tcp`:
```yaml
tcp:
  serversTransports:
    pp-v2:
      proxyProtocol:
        version: 2
http:
  routers:
    polym-onboard:
      rule: "Host(`vpn.junnio.online`) && PathPrefix(`/polym/onboard/`)"
      entryPoints: [websecure]
      service: polym-gateway
      tls:
        certResolver: letsencrypt
      priority: 200
  services:
    polym-gateway:
      loadBalancer:
        servers:
          - url: "http://172.30.0.1:8091"
```

Các bước áp dụng (sau khi gateway đã chạy):
1. Ghi đè tại chỗ: `cat traefik-dynamic.new.yaml > /home/junnio/netbird/traefik-dynamic.yaml`.
2. Xem log `docker logs --since 1m netbird-traefik`. Nếu Traefik chưa nhận cấu hình mới thì chạy `docker compose -f /home/junnio/netbird/docker-compose.yml up -d traefik`.
3. Kiểm tra: `curl -s -o /dev/null -w '%{http_code}' https://vpn.junnio.online/polym/onboard/health` phải trả `200`, và dashboard, `/api` vẫn chạy bình thường.
4. Rollback: `cat /home/junnio/polym-backup/traefik-20261206/traefik-dynamic.yaml > /home/junnio/netbird/traefik-dynamic.yaml`.

Lưu ý cho gateway và firewall:
- Bind `172.30.0.1` chỉ thành công khi network Docker đã có. Unit systemd cần `After=docker.service`, `Requires=docker.service`, kèm restart-on-failure. Có thể bật thêm `IP_FREEBIND`.
- Firewall host đang tắt hết. Cần rule: cổng 8091 chỉ nhận từ `172.30.0.0/24`; cổng 445 và 7000 chỉ nhận trên `wt0`.
- `netbird-backend` đã dùng `PathPrefix(/api)`. `/polym/onboard/` không chồng lấn nên chọn priority 200 cho chắc.

---

## Quyết định sau spike (2026-12-06)

- Samba: dùng 3 share theo thiết kế (`polym-share`, `polym-release`, `polym-tool` dưới `/disk/polym`, user `polym`). Không đụng share `[polym]` cũ.
- Onboard listen ở `172.30.0.1:8091`. Giữ nguyên `filebrowser` ở cổng 8090.

Đã cập nhật vào `docs/design.md`: mục 2 (sơ đồ), 2.1, 3.1, 3.2, 3.4, 3.5, 3.6, 3.7, 4.1, 4.3, 6.3, 7.

## E2E của 002-register-and-approve (2026-12-07)

Chủ dự án chạy `specs/002-register-and-approve/quickstart.md` mục 3 trên server thật (chưa có staging server):
**pass, không ghi số.**

- S1: đăng ký bằng mã mời thật qua `GET`/`accept` không cần PAT, chạy được. Đóng cho 002.
- S3: tài khoản mới vào màn Chờ duyệt, admin duyệt xong thì kết nối. Đóng cho 002.
- Không có số đo SC-001 (< 3 phút), SC-002 (< 2 phút), SC-005 (< 3 giây).
- Không ghi lại chuỗi lỗi thật của `netbird up` khi pending/blocked, mã lỗi invite hết hạn, bộ ký tự mã mời.
  Parser vẫn match chuỗi con và có nhánh fallback gọi `/pending`. `docs/design.md` 3.2 giữ nguyên.
- Chưa có fixture thật (`invite-0.84.0-*.json`, `up-0.84.1-pending.txt`, `status-0.84.1-pending.json`,
  `up-0.84.1-blocked.txt`). Test vẫn dùng fixture dựng từ source.

## E2E của 003-password-self-service (2026-12-08)

Chạy `specs/003-password-self-service/quickstart.md` §3 trên server thật (0.85.0), tài khoản local test (role
`user`) trên profile NetBird riêng, máy dev Windows 11, launcher bản release:

| # | Kết quả |
|---|---|
| 1 | Pass. Khoá đăng ký 1,3 giây sau khi vào Connected; có mục `Polym/recovery` |
| 2 | Pass sau khi sửa unit gateway (xem dưới). Đổi qua gateway private; `down` rồi `up` về Connected sau ~6 giây, không mở trình duyệt (S4) |
| 3 | Pass. Đặt lại bằng khoá khi đã ngắt VPN: 6–7 giây từ lúc mở màn đặt lại tới khi xong (SC-001 < 2 phút). Mật khẩu mới vào được dashboard |
| 4 | Pass. Sau `polym-admin revoke-recovery`: `INVALID_KEY` (401), câu "Máy này không còn quyền…", khoá trên máy bị xoá; kết nối lại thì có khoá mới sau 1 giây |
| 5 | Tài khoản Google (`/me` → `idp=google`) và `owner`: không đăng ký khoá, `can_reset=false`. Chưa chụp câu trên màn |

Lỗi tìm thấy:
- **Unit gateway (001)**: `RestrictAddressFamilies`, `ProtectKernelTunables`, `ProtectKernelModules`,
  `LockPersonality` làm systemd bật NoNewPrivileges ngầm cho `User=polym-gw`, `sudo` không chạy được wrapper
  (`The "no new privileges" flag is set`). Đổi mật khẩu theo cả hai đường chưa từng chạy được trên server.
  Đã sửa unit, `install.bats` chặn tái phát (research R18 của 001).
- Server đã tự lên 0.85.0 (image `latest`); `install.sh` từ chối cho tới khi thêm 0.85.0 vào danh sách hỗ trợ.
- Chưa ghi: mật khẩu cũ có bị từ chối sau khi đổi không (chủ dự án chỉ xác nhận mật khẩu mới vào được).

## E2E của 005-tool-panel-runner (2026-12-10 – 2026-12-11)

Chạy `specs/005-tool-panel-runner/quickstart.md` trên máy dev Win11, server 0.85.0, bản `release-launcher`. Từ §5
trở đi điều khiển UI qua CDP của WebView2 (`WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9222`,
`playwright-core` `connectOverCDP`).

| Mục | Kết quả |
|---|---|
| §1 bộ cài | 5.292.543 B = 5,05 MiB (004: 4,19 MiB) |
| §2 | Pass: `hello` (env `POLYM_*`, argv, cwd `T:\demo`), exe (cwd `T:\demo\app`), `child.bat` (`cwd=T:\demo`), không có `__pycache__`, tool `linux` ẩn |
| §3 | Pass: Dừng `child.bat` tắt cả `cmd` và 2 `ping`, `stopped_by_user=true`; `spam` giữ 10.000 dòng, dòng đầu 40001; `fail` mã 3; tool ẩn lỗi lúc cửa sổ đóng có toast; mở từ khay lỗi hiện |
| §3 R9 | Bấm toast KHÔNG mở launcher (như dự đoán) |
| §4 | Pass: title/accent/tool mới + Làm mới; tự nạp sau ~5 phút; `announcement=""`; `approve_pending=false`; lỗi dòng 12 giữ bộ cũ + dải vàng + gói admin, qua khởi động lại vẫn còn; `schema=2`; `foo=1`; icon `lucide:trash-2`, png, svg, file thiếu → mặc định |
| §5 | Pass: `netbird down` thẻ mờ "Ổ công cụ chưa sẵn sàng"; `up` sáng lại, ổ `Keep` |
| §6 | Pass (20 tool): "resize", "anh"/"ẢNH", tên nhóm, không dấu, không khớp, xoá ô |
| §7 | Pass, xem S5 bước 5 |
| §8 | Launcher 9,2 MB private working set (11,1 MB private bytes) sau 2 phút ở Công cụ; 10,9 MB sau `spam`. WebView2 207,5 → 267,1 MB |

Lỗi tìm thấy và đã sửa:
- `lucide:<alias>` (vd. `trash-2`) không tải: glob chỉ lấy `*.svelte`, alias chỉ có `.js` (7dd9855).
- Icon png/svg không hiện: CSP `img-src` thiếu `blob:` (bf7ee04).
- Log của tool console chạy lâu không lên tab tới khi tool xong hoặc đổi tab: `logs` là `$state.raw`, gán
  `logs.byRun` không reactive. Đổi sang `SvelteMap`, test runes chạy với environment `client` (commit
  "refresh a running tool's log tab"). Kiểm lại trên bản cài 2026-12-11: `child.bat` 2 → 7 dòng `Reply` sau 5 s,
  không đổi tab.

Phát hiện khác:
- Exe trên server thiếu bit `x` → Samba từ chối, `TOOL_START_FAILED` win32 5. Đã ghi `docs/design.md` 5.3.
- (002) `netbird service reconfigure` làm daemon Idle → launcher về Welcome; kết nối NetBird từ ngoài launcher thì
  launcher vẫn đứng ở Welcome (Welcome không poll, `supervisor.rs` `poll_interval`). Bấm "Đăng nhập" là vào.
  Đã sửa 2026-12-11: Welcome poll 10 s, chỉ nhận `Connected` (giữ notice). Đạt trên bản cài: `netbird down` rồi
  `netbird up` từ terminal, và sau `service reconfigure`, launcher tự từ Welcome vào Connected, không bấm gì.
- (004) Sau khi đổi relay → P2P, P: `Remap` gặp `DRIVE_IN_USE` (2401), StatusBar "⚠ Ổ P: lỗi". Đã sửa
  2026-12-11: `DRIVE_IN_USE` trong lượt gắn được thử lại 2/4/8/16 s (dò lại ổ mỗi lần) rồi mới báo. Chưa kiểm
  trên máy thật: lần thử 2026-12-11 (Explorer + tiến trình đứng trong `P:\_inbox`) không tái hiện được: `down`/`up`
  và ép relay đều ra `action=Keep`; bỏ ép relay thì launcher không rời Connected và server vẫn `Relayed`, không
  lên P2P, nên không có lượt `Remap`. Chỉ có test `drives_worker` bảo đảm.

Kiểm thêm 2026-12-11 (bản cài có b8b0365), đều đạt:
- Thẻ `child` đang chạy có biểu tượng xoay; bấm lại hiện "Công cụ đang chạy. Chạy thêm một lần nữa?" (Chạy thêm / Thôi).
- Đóng cửa sổ (WM_CLOSE) khi `child.bat` chạy: app và `ping` vẫn sống; chạy lại exe mở cửa sổ, tab "Đang chạy" có
  64 dòng và tiếp tục tăng (69 sau 5 s).
- `fail`: stdout màu chữ thường, stderr đỏ `rgb(197, 48, 48)`, dòng "Kết thúc với lỗi (mã 3)" xám; "Copy log" chép
  2 dòng output; "Thử lại" tạo lần chạy mới.
- Dừng `child` qua nút "Dừng" tắt cả `ping` chạy bằng `start /b`.
- "Thoát" ở khay khi `app.exe` (tool ẩn) đang chạy: launcher thoát hẳn, `app.exe` vẫn chạy.

## Deploy gateway của 006 (T052)

006 chỉ đổi binary `polym-gateway`/`polym-admin` (`GET /users`, `user_id` trong `/peers`); `server/` giống `master`.
Binary lấy từ artifact `polym-gateway-linux-x86_64` của workflow `gateway` trên nhánh `006-p2p-file-transfer`
(build trong `rust:1-bookworm`, khớp glibc Debian 12).

Người dùng chạy trên server:

```sh
cd /disk/polym-launcher && git fetch && git checkout 006-p2p-file-transfer && git pull --ff-only
RUN=$(gh run list -w gateway -b 006-p2p-file-transfer -s success -L 1 --json databaseId -q '.[0].databaseId')
rm -rf /tmp/gw-006 && gh run download "$RUN" -n polym-gateway-linux-x86_64 -D /tmp/gw-006 && chmod 755 /tmp/gw-006/*
mkdir -p ~/polym-backup/gateway-20261213 && cp -a /usr/local/bin/polym-gateway /usr/local/bin/polym-admin ~/polym-backup/gateway-20261213/
sudo ./server/install.sh --dry-run --bin-dir /tmp/gw-006
sudo ./server/install.sh --bin-dir /tmp/gw-006
```

`install.sh` tự backup file nó thay vào `/var/backups/polym/<thời điểm>/` và in dòng `Rollback: sudo … --rollback …`
ở cuối. Rollback:

```sh
sudo ./server/install.sh --rollback /var/backups/polym/<thời điểm>
# hoặc chép tay bản backup ở trên:
sudo install -m 0755 -o root -g root ~/polym-backup/gateway-20261213/polym-* /usr/local/bin/ && sudo systemctl restart polym-gateway
```

Kiểm sau deploy (qua VPN): `GET /users` trả danh sách theo `specs/006-p2p-file-transfer/contracts/gateway-users.md`,
`GET /peers` có `user_id`.

Kết quả 2026-12-13: chạy xong, backup `/var/backups/polym/20261213-230027`, binary cũ còn ở
`~/polym-backup/gateway-20261213/`. Qua VPN: `GET /users` 200, 18 user, sắp theo tên chữ thường, không có người gọi;
`GET /peers` 3 máy, đều có `user_id`. Repo trên server chuyển từ `fix/samba-bind-all` (còn commit `e7249bc` chưa
push, nội dung đã có ở `master`) sang `006-p2p-file-transfer`.

## E2E của 006-p2p-file-transfer (2026-12-13, một máy)

Chỉ có máy dev (không có máy B), client NetBird 0.85.1 (tự cập nhật trong lúc chạy), server 0.85.0, gateway của
006. Bản release `cfdbfa0` cài bằng bộ cài NSIS. UI lái qua CDP; lệnh gửi gọi thẳng `transfer_send_inbox` vì hộp
chọn file là hộp thoại Windows. Profile `test` là tài khoản Google, profile `test1` là user local `test1`.

| # | Kết quả |
|---|---|
| 1 | Đạt: thẻ mời bật hiện; bấm "Bật" → listener `100.89.0.35:47800` trong ~2 s, không chạy elevated. Quy tắc `Netbird`: In, LocalIP `100.89.0.35/32`, Domain/Private/Public, Allow. Chưa nhìn: có UAC không, tooltip khay |
| 2–10 | Chưa kiểm (cần máy B) |
| 11 | Một nửa: tắt "Nhận file" → cổng đóng, `Test-NetConnection` `False`. Gợi ý hộp thư bên gửi cần máy B |
| 12 | Đạt: `default` gửi 2 file (3 MB + `ghi chú.txt`) cho `test1` → `P:\_inbox\<user_id test1>\20261213T160936Z-…\` có 2 file + `polym-meta.json`, mtime hôm nay, sha256 khớp |
| 13 | Đạt: mở launcher dưới `test1` → "Bạn có 2 file từ Junnio" sau ~1,4 s; "Lưu về máy" → `Downloads\Polym\Junnio\`, sha256 khớp, batch trên server bị xoá. Toast chưa nhìn |
| 14 | Đạt: 3 mục ("Nhận từ Junnio" Hoàn tất, 2 lần "Qua hộp thư"). "Mở thư mục" chưa bấm |
| 15, 16 | Chưa kiểm (kéo-thả và nhận P2P cần người/máy B) |

Đo:
- Bộ cài NSIS 5,23 MiB (trước 006: 4,19 MiB; ngưỡng 15 MB). Tăng 1,04 MiB, quá mức ước tính +0,3–0,6 MiB.
- RAM idle 2 phút ở Trang chủ, "Nhận file" bật: `polym-launcher.exe` 11,0 MB private (cổng 80 MB); cả WebView2
  227,8 MB (004: ~174 MB).
- SC-002 (P2P so với SMB): chưa đo, cần máy B.

Ghi chú:
- Danh sách người nhận có user tên `PAT` (không phải service user theo NetBird nên không bị lọc).
- Batch gửi nhầm cho user `test` (không có profile) đã xoá tay trên server.

## E2E của 008-launcher-self-update (2026-12-14, máy dev)

Bản 0.2.2 (`883e2a8`) cài tay, bản 0.2.3 (`chore: version 0.2.3`) phát hành bằng `scripts/release.ps1`. Các kịch bản
cần bản cũ cài lại 0.2.2 bằng bộ cài NSIS rồi sửa `manifest.json` trên server (gói 0.2.3 đã ký giữ nguyên). UI lái
qua CDP.

Lỗi tìm trước E2E: **0.2.0 và 0.2.1 panic lúc khởi động** (`PluginInitialization("updater", "... endpoint must use a
secure protocol like https")`). Sửa ở `a492205` (`dangerousInsecureTransportProtocol`). Bài học: đổi cấu hình
plugin thì mở thử bản build trước khi phát hành. Bộ cài 0.2.0: 5,38 MiB.

| # | Kết quả |
|---|---|
| 1 | Đạt: hộp thoại "Có bản mới 0.2.3" + ghi chú; tải 5,4 MiB và kiểm chữ ký trong 0,7 s; `updates\0.2.3\` đủ byte |
| 2 | Đạt: "Để sau" → StatusBar "Có bản mới"; mở lại launcher thì hộp thoại hiện lại |
| 3 | Đạt: không UAC (người dùng nhìn); "cài bản cập nhật" → "khởi động launcher version=0.2.3" ~2,2 s; "đã cập nhật launcher from=0.2.2" |
| 4 | Đạt: ổ P:/R:/T: `action=Keep` (hook mới không gỡ ổ), credential `100.89.253.110`, `settings.json`, `history.json`, `Polym/recovery` còn; `updates\` được dọn |
| 5 | Đạt: "Bạn đang dùng bản mới nhất (0.2.3)", StatusBar `v0.2.3` |
| 6 | Đạt: `min_supported = 0.2.3` → màn "Cần cập nhật để tiếp tục sử dụng", điều hướng mất, `tool_run` → `UPDATE_REQUIRED`; "Cập nhật" → 0.2.3 ~2,2 s. Cổng 47800 đóng nhưng "Nhận file" đang tắt sẵn |
| 7 | Đạt: "Ping con" đang chạy → "Cập nhật sẽ đóng Polym… Công cụ Ping con", "Vẫn cập nhật"/"Huỷ"; "Huỷ" giữ 0.2.2, tool vẫn chạy. Chưa kiểm tool ẩn sống qua cập nhật |
| 8 | Đạt: gói sửa 1 byte → "Gói cập nhật không hợp lệ. Hãy báo admin.", log `chữ ký không khớp`, `updates\` bị xoá, vẫn 0.2.2. Bấm "Cập nhật ngay" sau đó trả `UPDATE_SIGNATURE`, không tải lại |
| 9 | Một nửa: gói giả 6 GB, `netbird down` ở giây 30 (`.part` 3.131 MB), `netbird up` sau 30 s. Mở lại launcher → `from=3283513800` (tải tiếp đúng). Nhưng không mở lại thì không tải tiếp tới lần thử lại 15 phút: sửa ở `76e7c81` (nối mạng lại → tải tiếp ngay), chưa E2E lại |
| 10 | Đạt: manifest cắt cụt → không hiện gì, không khoá, log `manifest không phải JSON hợp lệ` |
| 11 | Chưa kiểm E2E: chu kỳ 6 giờ cố định, không có biến môi trường rút ngắn. Logic toast/không popup có test `periodic_finds_do_not_prompt` |
| 12 | Không đạt khi ngắt lúc đang chép: diệt `Polym-0.2.3-installer.exe` (`%TEMP%\Polym-0.2.3-updater-*\`) sau 200 ms → `polym-launcher.exe` 0 byte, không mở được (rủi ro đã chấp nhận ở research R7). Bộ cài passive không có nút huỷ, không kịp huỷ trước khi chép. Khôi phục: chạy `R:\launcher\Polym_0.2.3_x64-setup.exe` báo `Access is denied` vì file trên server thiếu bit `x` (Samba chặn chạy). Sửa `77bc5c7` (`release.ps1` đặt `755` cho gói, `644` cho manifest), đã `chmod` tay file đang có; sau đó cài từ R: được, ổ và dữ liệu còn |

Đo:
- Bộ cài NSIS 0.2.2: 5,38 MiB (trước 008: 5,23 MiB; ngưỡng 15 MB).
- `polym-launcher.exe` 11,2 MB private sau 25 s (cổng 80 MB). WebView2 chưa đo lại.
- Từ "Cập nhật ngay" tới khi 0.2.3 chạy: ~2,2 s (SC-003 < 2 phút).

Ghi chú:
- Bộ cài cài đè bằng `/S` (không qua updater) không tự mở lại launcher.
- Manifest trên server giờ `644`; thư mục release vẫn có `default:other::rwx` (file mới tạo ngoài script vẫn ai cũng
  ghi được). Siết qua `server/install.sh` là việc riêng.

## E2E của 007-rename-device (2026-12-14, máy dev)

Bộ cài release `Polym_0.2.3_x64-setup.exe` của nhánh 007 cài đè bằng `/S`. UI lái qua CDP. Tên ban đầu: Windows
`Junnio-PC`, tên trong mạng `Junnio-PC`.

| # | Kết quả |
|---|---|
| 1 | Đạt: hai thẻ, tên trong mạng `Junnio-PC`, tên Windows `Junnio-PC` (khớp `hostname`) |
| 2 | Đạt: `may-test-007` không UAC, "Đã đổi tên trong mạng"; FQDN NetBird đổi ngay (`may-test-007.netbird.selfhosted`); thanh trạng thái đổi sau **5,7 s** (R2 ≤ 10 s, không cần fallback `Command::PeerRenamed`). Chưa kiểm máy thứ hai thấy tên mới (SC-001) |
| 3 | Đạt: `Máy của An` → điều kiện ký tự đỏ, gợi ý `may-cua-an`, "Dùng tên này" điền vào ô |
| 4 | Đạt: `msi` (tên peer khác) → "Tên này đã có máy khác dùng. Hãy chọn tên khác", tên giữ nguyên; log gateway `409 NAME_TAKEN` |
| 5 | Không tái hiện được như mô tả: `netbird down` đưa daemon về Idle, launcher về Welcome; Home (và màn Đổi tên) chỉ hiện khi `Connected`, nên thẻ mạng mờ không xuất hiện trên UI. Logic `Blocked::NotConnected` chỉ có test. Nối lại bằng "Đăng nhập" không cần trình duyệt |
| 6 | Đạt: 16 ký tự, `12345`, `-ab` → nút khoá, đúng điều kiện đỏ |
| 7 | Đạt (tên `TEST-DENY`, rồi `KETOAN-TEST`): một hộp UAC; `NV Hostname` đổi, `Hostname` giữ `Junnio-PC`; tên mạng đồng bộ `test-deny`/`ketoan-test` (FQDN đổi ngay); "Đang chờ khởi động lại để dùng tên …"; cả lần đổi ~2,5–4,5 s tính cả bấm UAC |
| 8 | Đạt: `Stop-Process` rồi mở lại → vẫn "Đang chờ khởi động lại để dùng tên TEST-DENY" |
| 10 | Đạt (`TEST-NO2`, bấm "Không"): "Chưa đổi tên máy vì không được cấp quyền quản trị" + "Thử lại", `NV Hostname` và tên mạng giữ nguyên |
| 11 | Đạt (`MSI`, peer `msi` đã có): `NV Hostname` = `MSI`, dải "Chưa đồng bộ được tên trong mạng thành msi" + "Thử lại", tên mạng giữ `test-no` |
| 9 | Đạt: sau khởi động lại `hostname` = `KETOAN-TEST`, launcher hiện tên Windows `KETOAN-TEST`, không còn dòng chờ. R8: tên peer giữ `ketoan-test` (tên gateway đặt, chữ thường), NetBird không ghi đè bằng hostname `KETOAN-TEST`. Chưa thử trường hợp tên peer khác hẳn hostname sau khởi động lại |
| 12 | Đạt: hộp xác nhận thứ hai "Hãy lưu các file đang mở…", "Huỷ" không khởi động lại (không có sự kiện 1074); lệnh `rename_restart` (nút "Khởi động lại") khởi động lại máy. Sau "Huỷ" màn Đổi tên không còn nút khởi động lại, chỉ còn dòng chờ |

Lỗi nhỏ: dòng log của bước đồng bộ tên mạng sau khi đổi tên Windows ghi `old=` rỗng
(`rename_host` gọi `rename_network(p, None, …)`). Dòng `kind=host` ngay trước vẫn có tên cũ.
| 13 | Đạt: `rename_desktop = false` + Làm mới → mục "Đổi tên" biến mất. Bật lại thì hiện lại sau ~1 phút: hai lần Làm mới đầu đọc `T:\launcher.toml` cũ (cache SMB của Windows), không phải lỗi 007 |
| 14 | Đạt: gói admin có dòng `Đổi tên trong mạng: msi — Mã: NAME_TAKEN — Mã Windows: không có` |
| 15 | Đạt: `rename kind=network old=Junnio-PC new=may-test-007 result=ok win32=-`, `... new=msi result=NAME_TAKEN win32=-` |
| 16 | Chưa kiểm: không có máy Fedora để thử; chỉ dựa vào build RPM của CI |

Đo:
- Bộ cài 5,42 MiB (trước 007: 5,23 MiB; ngưỡng 15 MB). `polym-helper.exe` 249 KiB.
- `polym-launcher.exe` 9,2 MB private working set sau 311 s (cổng 80 MB); tổng kể cả WebView2 216 MB private bytes.

Lỗi tìm khi kiểm CI `master` (job Fedora đỏ ở `4c5e054`): `the_sender_keeps_resume_after_its_own_restart` fail
khoảng 20% số lần, file nhận dài hơn file gốc dù trạng thái `Done`. Hai nguyên nhân: (1) test gọi `send` trên runtime
của test nên A1 không chết khi tắt runtime riêng, vẫn `PUT` song song với A2; (2) bên nhận cho hai `PUT` cùng append
vào một `.part`, hash chỉ kiểm luồng của `PUT` mới. (2) cũng xảy ra được ngoài đời khi kết nối cũ treo nửa chừng. Sửa
ở `fix/transfer-stalled-put` (thế hệ người ghi theo lần truyền), test mới `a_stalled_put_cannot_write_after_a_newer_one`.

## E2E của 009-unslop-ui (2026-12-15, máy dev)

- Kiểm giao diện trên `tauri dev` qua CDP, trạng thái dựng bằng sự kiện `state-changed` giả (không cần mạng):
  11 trạng thái × 960/800 × sáng/tối. Probe `unslop-anything`: 0 lỗi tương phản sau sửa (trước: 4 chỗ, thấp nhất
  2,55:1), 0 chữ bị cắt, 200% (mô phỏng 400×280) không tràn ngang. Chi tiết: `.unslop-anything/visits/`.
- Bộ cài NSIS `release-launcher`: 5,42 MiB (007: 5,42 MiB).
- RAM bản release chạy thẳng từ thư mục build, đo sau 90 s: `polym-launcher.exe` 8,5 MB private working set (cổng
  80 MB); WebView2 con 161,8 MB private bytes.
- Chưa kiểm: Narrator, High Contrast, Fedora, màu nhấn tuỳ chỉnh từ `launcher.toml` trên bản chạy.

## E2E của 011-liquid-glass-ui (2026-12-19, máy dev)

- Kiểm trên `tauri dev` qua CDP (MCP `chrome-devtools`); trạng thái luồng ngoài dựng bằng sự kiện `state-changed` giả.
- Tương phản (SC-001): probe điểm ảnh `G:/DATA/Project/ProjectCache/polym-launcher/uicheck/contrast.mjs` (hai ảnh mỗi
  màn: có chữ / ẩn chữ; lấy phân vị 5 % nền xấu nhất sau mỗi đoạn chữ; ngưỡng 4,5:1, chữ lớn 3:1; bỏ nút bị tắt và chữ
  bị khung cuộn che). Kính sáng/tối × neon/nui/không ảnh + phẳng sáng/tối × 6 màn: 0 chỗ dưới ngưỡng sau sửa. Trước sửa:
  chữ phụ ở kính sáng 2–3,8:1 (`--muted` khai ở `:root` nên không nhận `--lg-ink-muted` của pane), chữ ổ `--ok`
  2,4:1 và link 3,4:1 trên cảnh neon, mặt trăng cảnh `nui` lọt sau chữ ở kính tối 3,1:1.
- Đứng yên 10 s ở Trang chủ (SC-005): 0 lần `requestAnimationFrame`; chấm "máy online" từng lặp vô hạn, nay 3 nhịp.
- Mô phỏng 200 % (400×319): đã sửa tràn ngang ở Ổ mạng, Đổi tên, Tài khoản; thanh trạng thái giữ một dòng.
- Thứ tự Tab Trang chủ và Công cụ giống hệt giữa kính và phẳng. `forced-colors` giả lập: không kính, không nền.
- Nền Trong suốt trên desktop tối: Acrylic mờ phía sau, chữ đọc rõ. Chưa thử trên desktop trắng.
- Bộ cài NSIS `release-launcher`: 5,45 MiB (0.2.4: 5,42 MiB).
- RAM bản release mở thu nhỏ, đo sau 90 s: `polym-launcher.exe` 11,1 MB (kính) / 11,2 MB (phẳng) private working
  set (cổng 80 MB); 6 tiến trình WebView2 cộng private bytes 258 MB (kính) / 331 MB (phẳng), một lần đo mỗi chế độ
  (009 ghi 161,8 MB chỉ cho tiến trình con, cách đo khác).
- Chưa kiểm: khung lộ desktop lúc khởi động (R5, T035) vì màn hình chính đang có cửa sổ khác che launcher; cuộn bằng
  mắt (SC-006); kịch bản 11, 12 trên máy thật (dựa vào test `decideMode`); E2E 002–009 đầy đủ (mới chạy thử: kết nối,
  ổ P:/R:/T:, chạy tool "Chào", danh bạ Gửi file).

## Kiểm lại trên NetBird 0.85.1 (2026-12-17)

Image `netbirdio/netbird-server:latest` tự lên 0.85.1 (`sha256:8d678300c3fc…`, build 2026-12-12). Release note
0.85.1 không nhắc REST API user/invite/PAT, admin CLI, `netbird up`/`status --json` hay luồng đăng nhập; chỉ có IdP
sync (Enterprise) từ chối endpoint nội bộ.

- S1: `GET /api/users` không header → 401; `GET /api/users/invites/<token giả>` → 422 `invalid token length` /
  `checksum does not match`; `POST …/accept` → 422 (kiểm mật khẩu trước token). Vẫn không cần PAT.
- S2: đọc `store.db` chỉ đọc: `user_approval_required = 1`, `peer_approval_enabled = 0`.
- S3: client máy dev 0.85.1 chạy launcher từ 2026-12-14 (E2E 006, 007, 009) không lỗi parse.
- S4: `admin user change-password --help` giống 0.85.0. Chưa đổi mật khẩu thật trên 0.85.1.
- S6: Traefik vẫn đưa `/polym/onboard/*` vào gateway (đường lạ trả 404 rỗng của gateway, không phải trang
  dashboard). Gateway gọi API bằng PAT mới: `/me`, `/peers` trả 200
  (sau sự cố PAT 2026-12-15).
- Thêm 0.85.1 vào `SUPPORTED_NETBIRD_VERSIONS`.

## Việc còn mở

| Việc | Làm ở feature |
|---|---|
| S3: lưu chuỗi lỗi thật của `netbird up` (pending, blocked) và `management.error` làm fixture | lần E2E kế tiếp |
| S1: lưu response invite thật (200, token hết hạn) làm fixture | lần E2E kế tiếp |
| S5: sửa smbd bind `wt0`, test SMB3 + signing trên Win10 22H2 / Win11 24H2, đo Python relay so với P2P | `000-gateway-server` (chặn `004`, `005`) |
| S6: áp dụng route Traefik | `000-gateway-server`, sau khi gateway chạy |
| Tạo service user `polym-gateway` + PAT vào `/etc/polym/pat` | trước `000-gateway-server` (admin làm) |
