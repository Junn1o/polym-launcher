# Polym Launcher: Spec chốt build (v2)

> Đây là input cho spec-kit trong Claude Code: `/speckit.constitution` → `/speckit.specify` (từng feature) → `/speckit.plan` → `/speckit.tasks`.
> Khi build, **mọi chi tiết API NetBird phải đối chiếu bằng skill `/netbird-docs`** có trong thư mục project. Nếu docs trong project khác với tài liệu này thì **docs trong project thắng**.
> Bối cảnh: NetBird **self-hosted**, chạy bằng Docker trên Debian, dùng embedded IdP (Dex) và Traefik mặc định. File share nằm cùng server. Client chủ yếu Windows 10/11, chủ server dùng Fedora.
> Kết quả spike S1–S6 (version thật, lệnh, endpoint, bằng chứng) nằm ở `docs/spikes.md`. Tài liệu này đã cập nhật theo các kết luận đó.

---

## 0. Các quyết định đã chốt

| # | Hạng mục | Quyết định |
|---|---|---|
| D1 | Công nghệ launcher | **Tauri 2 (Rust + WebView2)**, cài per-user vào `%LOCALAPPDATA%`, không cần admin |
| D2 | Nâng quyền | `polym-helper.exe` là file riêng, bật UAC **chỉ** khi: cài NetBird, tạo firewall rule cho P2P, đổi hostname Windows. Hiện chỉ có lệnh `rename-computer` (007); 006 bỏ `firewall-p2p` (dùng quy tắc `Netbird` của client), `install-netbird` chưa làm |
| D3 | Server phụ trợ | `polym-gateway` chạy **trên host Debian** (systemd), giữ PAT admin NetBird |
| D4 | Đường cho máy chưa vào VPN | **Phương án A**: thêm route `https://<netbird-domain>/polym/onboard/*` vào **Traefik có sẵn** của NetBird. Không thêm domain, không mở cổng mới |
| D5 | Mọi dịch vụ khác | Chỉ đi qua VPN: gateway private nghe trên IP NetBird của server |
| D6 | Kết nối NetBird | Tự động: chạy `netbird up`, mở trình duyệt để xác thực, poll trạng thái rồi hiện lên UI |
| D7 | Đăng ký | Local user dùng invite link/token. Google SSO thì user vào trạng thái pending |
| D8 | Duyệt tài khoản | **Không bật tự động approve.** Launcher hiện danh sách user đang pending, user bấm "Đây là tôi" để tự duyệt mình |
| D9 | Reset mật khẩu | **Tự phục vụ, không hỏi admin**, áp dụng cho role `user`. Admin/owner bị từ chối. Xác minh bằng IP peer (khi đang kết nối) hoặc khoá khôi phục gắn với máy (khi offline) |
| D10 | Samba | **Một account chung**: đọc được toàn bộ, chỉ ghi được ở `share`. Credential lấy từ gateway qua VPN |
| D11 | Tool | **Chạy thẳng trên ổ mạng** (không copy về). Python dùng runtime embeddable trên share, client không cần cài Python |
| D12 | Đổi tên | Hai lựa chọn: đổi **tên peer NetBird** (ngay lập tức) và đổi **hostname Windows** (UAC + restart) |
| D13 | Danh sách tool và UI | Đọc từ file `tool/launcher.toml` do admin sửa. Icon có thể là file ảnh trên ổ, hoặc tên icon có sẵn trong launcher |
| D14 | Mô hình bảo mật | Coi bản build là tin cậy (không lộ ra ngoài). Không làm allowlist, rate limit hay xác minh bổ sung cho các endpoint onboard. **Ngoại lệ duy nhất**: PAT không bao giờ nằm trong binary |

---

## 1. Yêu cầu

### 1.1 Chức năng
1. **Cài và kết nối NetBird**: phát hiện client đã có chưa. Nếu chưa thì tải bản chính thức đúng OS/arch rồi cài silent. Trỏ đúng management URL, tự `netbird up` (mở trình duyệt), theo dõi và hiện trạng thái.
2. **Đăng ký** bằng invite link/token (local user).
3. **Duyệt tài khoản pending** (thường là user Google SSO): hiện danh sách, user tự duyệt.
4. **Đổi và reset mật khẩu** tự phục vụ.
5. **Map ổ mạng**: `share` (rw), `release` (ro), `tool` (ro).
6. **Kiểm tra bản mới** mỗi lần mở (`release/`).
7. **Chạy tool** Python, Rust exe, .bat trực tiếp từ ổ mạng, theo khai báo của admin.
8. **Gửi file P2P** giữa các user đang online.
9. **Đổi tên** peer NetBird và hostname Windows.

### 1.2 Phi chức năng
- Bộ cài ≤ 15 MB. RAM của tiến trình launcher khi idle ≤ 80 MB (WebView đo riêng, không tính).
- Người dùng không rành máy tính: không phải gõ lệnh, mọi lỗi đều có nút "Thử lại" và "Copy thông tin gửi admin".
- Toàn bộ giao diện bằng tiếng Việt. Log ghi tại `%LOCALAPPDATA%\Polym\logs\` (Windows) hoặc `~/.local/share/polym/logs/` (Fedora).
- Quy mô vài chục user, một server, không cần HA.

---

## 2. Kiến trúc

```
                         Internet
                            │ 443
┌───────────────────────────┼──────────────────────────── Debian host ──────┐
│                 ┌─────────▼─────────┐                                     │
│                 │ Traefik (có sẵn)  │                                     │
│                 └──┬─────────────┬──┘                                     │
│   /polym/onboard/* │             │ mọi route NetBird khác                  │
│                    │   ┌─────────▼───────────────────────┐                │
│                    │   │ netbird-server (Docker)         │                │
│                    │   │ mgmt + signal + relay + Dex     │                │
│                    │   └─────────▲───────────────────────┘                │
│        ┌───────────▼────────┐    │ REST API (PAT)                         │
│        │ polym-gateway      │────┘                                        │
│        │ (systemd, Rust)    │── sudo ─► polym-nb-passwd (wrapper          │
│        │ 172.30.0.1:8091    │           docker exec … admin CLI)          │
│        │   onboard          │                                             │
│        │ :7000 private(wt0) │                                             │
│        │ SQLite             │                                             │
│        └────────────────────┘                                             │
│        ┌──────────────────────────────┐                                   │
│        │ Samba (chỉ bind wt0)         │  user chung: polym                │
│        │ polym-share   rw             │  /disk/polym/share                │
│        │ polym-release ro             │  /disk/polym/release              │
│        │ polym-tool    ro             │  /disk/polym/tool                 │
│        └──────────────────────────────┘                                   │
│        netbird client trên host  → peer "polym-server" (100.x.y.z)        │
└───────────────────────────────────────────────────────────────────────────┘
                            ▲ WireGuard overlay
┌───────────────────────────┴─────────────── Windows client ────────────────┐
│ NetBird service + UI (bản chính thức)                                     │
│ Polym Launcher (Tauri)                                                    │
│   core Rust: netbird CLI wrapper · onboard client · SMB mapper ·          │
│              updater · tool runner · P2P send/receive · rename            │
│   polym-helper.exe (UAC khi cần)                                          │
│ Ổ  P: share   R: release   T: tool                                        │
└───────────────────────────────────────────────────────────────────────────┘
```

### 2.1 Cài đặt phương án A (Traefik)
Cấu hình thật (spike S6): Traefik 3.6.25, container `netbird-traefik`, entryPoint `websecure`, certResolver `letsencrypt`, file provider `/etc/traefik/dynamic.yaml` mount từ `/home/junnio/netbird/traefik-dynamic.yaml`. Traefik nằm trong network `netbird_netbird` (`172.30.0.0/24`, gateway `172.30.0.1`). Domain `vpn.junnio.online`.

1. Gateway nghe onboard ở **`172.30.0.1:8091`** (gateway của network `netbird_netbird`). Container Traefik gọi thẳng IP này, không cần `extra_hosts`, không sửa `docker-compose.yml`. Cổng 8090 đã bị `filebrowser` dùng.
2. Thêm vào `traefik-dynamic.yaml`, giữ nguyên khối `tcp.serversTransports.pp-v2` đang có:
   ```yaml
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
3. File dynamic được bind-mount **một file**: phải ghi đè tại chỗ (`cat new.yaml > traefik-dynamic.yaml`), không dùng cách ghi file mới rồi rename. Nếu Traefik không nhận thay đổi thì chạy `docker compose -f /home/junnio/netbird/docker-compose.yml up -d traefik`.
4. Kiểm tra: `curl https://vpn.junnio.online/polym/onboard/health` phải trả `200`, dashboard và `/api` vẫn bình thường.
5. Rollback: ghi đè lại từ backup `/home/junnio/polym-backup/traefik-20261206/traefik-dynamic.yaml`.
6. Firewall host (hiện `nftables`/`ufw`/`firewalld` đều tắt): cổng 8091 chỉ nhận từ `172.30.0.0/24`. Cổng 445 và 7000 chỉ nhận trên `wt0`.
7. Unit systemd của gateway: `After=docker.service`, `Requires=docker.service`, `Restart=on-failure`, vì địa chỉ `172.30.0.1` chỉ tồn tại khi network Docker đã lên.

> Luôn backup trước khi sửa cấu hình Traefik. Nếu server đổi sang Nginx hoặc Caddy thì giữ nguyên ý tưởng, chỉ đổi cú pháp.

---

## 3. Luồng chi tiết

### 3.1 State machine khi khởi động
```
START
 ├─ NetBird chưa cài ──────────────► [S_INSTALL]  tải + helper cài (UAC)
 ├─ management URL sai ────────────► netbird down → netbird up --management-url https://<domain>:443
 ├─ status: Idle | NeedsLogin ─────► [S_WELCOME]  "Đăng nhập" | "Đăng ký bằng link mời"
 ├─ pending approval (xem 3.2) ────► [S_PENDING]  danh sách chờ duyệt (onboard API)
 ├─ user is blocked ───────────────► [S_ERROR]    "Tài khoản bị khoá"
 ├─ status: Connected
 │    ├─ gateway private không gọi được ─► [S_ERROR] "Không tới được máy chủ Polym"
 │    ├─ lưu/cập nhật khoá khôi phục (lần đầu)
 │    ├─ kiểm tra bản mới (release) ─► có thì cập nhật và restart
 │    ├─ đảm bảo map ổ P: R: T:
 │    └─ [S_READY] panel chính
 └─ lỗi khác ─────────────────────────► [S_ERROR] kèm nút Thử lại / Copy log
```

### 3.2 Tự động kết nối NetBird
1. Chạy `netbird up --management-url https://<domain>:443` ở **user context**. Client NetBird tự mở trình duyệt tới trang đăng nhập (Dex: local user hoặc Google).
2. Launcher poll `netbird status --json` mỗi 1,5 giây, timeout 5 phút, và hiện:
   - "Hãy đăng nhập trong cửa sổ trình duyệt vừa mở…", kèm nút "Mở lại trình duyệt"
   - "Đang kết nối…"
   - "Tài khoản đang chờ duyệt" → chuyển sang `S_PENDING`
   - "Đã kết nối ✓": hiện IP NetBird, tên peer, số máy online
   - Lỗi: hết thời gian, sai server, không có mạng, login thất bại → thông báo cụ thể
3. **Map trạng thái (spike S3, client 0.84.1).** `daemonStatus` chỉ có `Idle`, `Connecting`, `Connected`, `NeedsLogin`, `LoginFailed`, `SessionExpired`. Khi user pending hoặc blocked, management trả `PermissionDenied` và client chuyển về `NeedsLogin`, nên `status --json` **không** phân biệt được. Field cần đọc: `daemonStatus`, `management.url`, `management.connected`, `management.error`, `netbirdIp`, `fqdn`, `peers.connected`, `peers.total`.

   | Tín hiệu | State |
   |---|---|
   | `daemonStatus=Connected` | `Connected` |
   | `Connecting` | "Đang kết nối…" |
   | `Idle` hoặc `NeedsLogin`, chưa chạy `up` | `S_WELCOME` |
   | stderr của `netbird up` hoặc `management.error` chứa `pending approval` | `S_PENDING` |
   | stderr chứa `user is blocked` | `S_ERROR` "Tài khoản bị khoá" |
   | `NeedsLogin` ngay sau khi đăng nhập trình duyệt xong, không có chuỗi rõ ràng | gọi `GET /polym/onboard/pending`: có user mới thì `S_PENDING`, không có thì `S_WELCOME` |
   | `LoginFailed` | `S_ERROR` |
   | `SessionExpired` | `S_WELCOME` kèm thông báo hết phiên |

   Match chuỗi con, không phân biệt hoa thường. Luôn giữ nhánh fallback gọi `/pending`. Chuỗi lỗi chính xác mà `netbird up` in ra khi pending **chưa xác minh**, phải test E2E với tài khoản pending thật và thêm vào test parser.
4. Fedora: dùng đúng các lệnh trên. Cài NetBird bằng repo chính thức qua `pkexec`.

### 3.3 Cài NetBird (Windows)
- Lấy release mới nhất từ `https://api.github.com/repos/netbirdio/netbird/releases/latest`, chọn asset `netbird_installer_<VER>_windows_<amd64|arm64>.msi`, verify checksum.
- Gọi `polym-helper.exe install-netbird --msi <path>`: chạy `msiexec /i … /quiet /norestart`, đợi service chạy. Không cần rule P2P riêng: NetBird client tự tạo rule `Netbird` cho IP NetBird (xem 3.9).
- Có tuỳ chọn cấu hình để ghi `HKLM\Software\Policies\NetBird` → `ManagementURL` nhằm khoá server (mặc định: bật).
- **Không dùng setup key** cho máy user, để peer luôn gắn với user.

### 3.4 Đăng ký bằng invite (local user)
1. Admin tạo invite trong Dashboard (*Users → Add User → Invite User*), hoặc bằng `polym-admin invite <email> <tên>` trên server. Gửi link cho user.
2. Launcher, màn "Đăng ký": user dán link hoặc token. Launcher tách token và gọi `GET /api/users/invites/{token}` trên management để hiện email, tên, hạn dùng.
3. User nhập mật khẩu 2 lần. UI kiểm tra policy (≥ 8 ký tự, có chữ hoa, số, ký tự đặc biệt) theo thời gian thực, sau đó gọi `POST /api/users/invites/{token}/accept`.
4. Thành công thì chuyển sang 3.2 (tự `netbird up`).
5. **Spike S1: không cần PAT.** Launcher gọi thẳng `https://vpn.junnio.online/api/users/invites/{token}` và `/accept`, không gửi header `Authorization`. Token có dạng `nbi_` + 36 ký tự (có checksum). Link mời có dạng `https://vpn.junnio.online/invite?token=<token>`. Token sai trả `422` kèm `message` (`invalid invite token: …`).

### 3.5 Duyệt tài khoản pending (D8)
- Server: bật *Require user approval* trong Settings của NetBird.
- Launcher ở `S_PENDING` (hoặc khi user mở mục "Duyệt tài khoản"): gọi `GET /polym/onboard/pending`. Gateway gọi `GET /api/users` và lọc `pending_approval == true`, trả về `id, name, email, idp (google/local), registered_at_estimate` (lấy `last_login`, không có thì thời điểm gateway thấy pending lần đầu), mới nhất trước.
- UI: danh sách thẻ, mỗi thẻ có nút **"Đây là tôi – Duyệt"**. Bấm thì hiện hộp xác nhận: "Duyệt tài khoản a@gmail.com? Chỉ bấm nếu đây đúng là bạn."
- Xác nhận thì gọi `POST /polym/onboard/approve {user_id}`. Gateway gọi `POST /api/users/{id}/approve`, rồi launcher tự chạy lại 3.2.
- Nếu danh sách trống, hiện "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước", kèm nút "Đăng nhập lại" và "Làm mới".
- **Spike S2: đã đủ điều kiện.** Management 0.84.0 và dashboard v2.100.0 (yêu cầu ≥ v0.80.0 và ≥ v2.93.0). `user_approval_required` đã bật. User Google SSO trên server này cũng vào trạng thái pending (đã thấy trong log). User pending có `pending_approval = true` và `blocked = true`.

### 3.6 Đổi và reset mật khẩu (D9)
**Khoá khôi phục**
- Lần đầu launcher ở trạng thái `Connected`, nó gọi private `POST /recovery/enroll`. Gateway sinh 32 byte ngẫu nhiên, lưu `argon2(key)` vào bảng `recovery(user_id, device_id, hash, created_at)`, rồi trả key **một lần**.
- Launcher lưu key vào Windows Credential Manager (target `Polym/recovery`). Trên Fedora lưu vào Secret Service hoặc keyring.
- Mỗi máy có một key. Enroll lại thì key cũ của máy đó bị thay.

**Reset**
| Trường hợp | Gọi | Gateway kiểm tra |
|---|---|---|
| Đang kết nối | private `POST /password/reset {new_password}` | IP nguồn → peer → user |
| Mất kết nối | onboard `POST /polym/onboard/password/reset {email, device_id, recovery_key, new_password}` | Hash key khớp với user của email |
| Cả hai trường hợp | | user phải là local (không phải Google). Role ∉ {owner, admin}, nếu vi phạm trả 403 `ADMIN_RESET_FORBIDDEN`. Mật khẩu phải đúng policy |
- Hợp lệ thì gateway chạy `sudo /usr/local/sbin/polym-nb-passwd <email>`, truyền mật khẩu qua stdin. Wrapper chạy admin CLI (spike S4, đã xác minh trên server 0.84.0):
  ```bash
  docker exec -i netbird-server /go/bin/netbird-server --config /etc/netbird/config.yaml \
    admin user change-password --email "$EMAIL" --password-file -
  ```
  Không dùng `--password` (lộ trong process list). Sau khi nâng cấp image, server phải start một lần trước khi dùng CLI. Unit `polym-gateway.service` không được có mục nào làm systemd bật NoNewPrivileges ngầm, nếu không `sudo` sẽ thất bại.
- Xong thì launcher thông báo "Đã đổi mật khẩu" và chạy lại 3.2. E2E trên 0.85.0: phiên của peer không bị cắt, `up` kết nối lại mà không mở trình duyệt; launcher chỉ hiện câu "cần đăng nhập lại" khi `up` trả link đăng nhập.
- Máy chưa có key và đang mất kết nối: hiện "Không thể tự đặt lại trên máy này. Hãy liên hệ admin."
- Tài khoản Google: ẩn chức năng này, hiện "Mật khẩu do Google quản lý".

**Đổi mật khẩu khi còn nhớ mật khẩu cũ**: dùng chung form reset ở trên (khi đang kết nối). Không bắt nhập mật khẩu cũ, vì IP peer đã đủ để chứng minh danh tính.

### 3.7 Ổ mạng (D10)
- Lấy credential qua private `GET /smb-credential` mỗi lần vào `Connected`, trả về `{host, ip, user:"polym", password}`. Map share bằng `ip` (DNS NetBird có thể tắt trên client). Lưu bằng `CredWriteW` kiểu domain, target `<ip>` (tương đương `cmdkey /add:<ip>`, nhưng mật khẩu không đi qua dòng lệnh).
- `<host>` là tên DNS NetBird của peer server, ví dụ `polym-server.<nb-dns-domain>`; chỉ để hiển thị và chẩn đoán.
- Map ở user context (không elevated) bằng API Win32 (`WNetAddConnection2W` bền vững, gỡ bằng `WNetCancelConnection2W` không ép): `P:` → `\\<ip>\polym-share`, `R:` → `polym-release`, `T:` → `polym-tool`. Ký tự ổ đổi ở màn "Ổ mạng" (không có màn Cài đặt). Nhãn "Polym Share/Release/Tool" qua `HKCU\…\Explorer\MountPoints2\##<ip>#<share>`, giá trị `_LabelFromReg`. Launcher chạy elevated thì không map, báo mở lại bình thường.
- Đưa `<ip>` vào zone Intranet: `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap\Ranges\Polym`, `:Range`=`<ip>`, `file`=1 (`Domains` không khớp IP). Mục đích là tránh cảnh báo bảo mật khi chạy tool.
- Mỗi lần vào `Connected`, launcher kiểm tra ổ; chỉ ổ do launcher gắn (`\\<ip>\polym-*`) mà mất, ngắt hoặc sai đích mới bị gắn lại; ổ khác không đụng. Lỗi SMB được dịch ra tiếng Việt (sai credential, mã hoá/giao thức, không tới được host). Chi tiết: `specs/004-network-drives/research.md`.
- Gỡ cài đặt: hook NSIS chạy `polym-launcher.exe --cleanup-drives` gỡ ổ, credential, mục zone và nhãn launcher đã thêm.
- Fedora: chưa có ổ mạng; launcher ẩn phần này.
- Samba:
  ```ini
  [global]
    bind interfaces only = no   # smbd không bind wt0 theo tên; nftables giới hạn 139/445 ở wt0/lo
    server min protocol = SMB3
    server signing = mandatory
    map to guest = never
    restrict anonymous = 2
  [polym-share]
    path = /disk/polym/share
    valid users = polym
    read only = no
    force user = polym
    create mask = 0664
    directory mask = 2775
  [polym-release]
    path = /disk/polym/release
    valid users = polym
    read only = yes
  [polym-tool]
    path = /disk/polym/tool
    valid users = polym
    read only = yes
  ```
  Admin ghi vào `release` và `tool` trực tiếp trên server (SSH/SFTP), không ghi qua SMB.
- Hiện trạng Samba trên server (spike S5): Samba 4.17.12 đã cài và đang chạy, với share cũ `[polym]` (`/srv/polym-share`, `@polym-admins`). Launcher chỉ dùng 3 share theo thiết kế ở trên. Script cài đặt phải:
  - sửa `[global]` thành `map to guest = never` và thêm `wide links = no` (hiện là `Bad User` và `Yes`);
  - đảm bảo client VPN tới được smbd. Với `bind interfaces only = yes`, smbd chỉ listen `127.0.0.1:445` kể cả khi `wt0` đã có IP. Cách xử lý: `bind interfaces only = no`, nftables chặn 139/445 ngoài `wt0`/`lo` (bước firewall chạy trước Samba), drop-in `After=netbird.service`, kiểm tra sau cài bằng `ss -ltn | grep ':445'`;
  - không đụng share `[polym]` cũ.
- `share/`: cron xoá file cũ hơn N ngày (mặc định 7). Có cấu trúc `share/_inbox/<user_id>/` dùng cho fallback P2P.
- NetBird ACL: group user → peer `polym-server` cho TCP 445 và 7000. Nếu policy mặc định "All" vẫn bật thì không cần thêm.

### 3.8 Chạy tool trực tiếp từ ổ mạng (D11)
- Launcher đọc `T:\launcher.toml` (mục 5.2) để dựng UI.
- **Python**: `T:\_runtime\python-3.12\python.exe` (bản embeddable). File `._pth` đã thêm `Lib\site-packages`, các thư viện đã vendor sẵn. Chạy:
  `python.exe -B <entry> <args>`, với cwd = thư mục tool trên `T:`.
  Biến môi trường: `PYTHONDONTWRITEBYTECODE=1`, `PYTHONNOUSERSITE=1`, `POLYM_SHARE=P:\`, `POLYM_USER=<email>`.
  Admin phải chạy `python -m compileall` trên server sau mỗi lần cập nhật, để client import nhanh từ `.pyc` (client không ghi được cache lên ổ chỉ đọc).
- **exe** (Rust...): chạy trực tiếp, cwd = thư mục tool.
- **bat**: launcher gọi thẳng file `.bat` qua Rust std (std tự đưa qua `cmd.exe` và escape tham số, vá CVE-2024-24576), không tự ghép `cmd.exe /c`. cwd = thư mục tool **trên ổ chữ cái `T:`**, không dùng UNC.
- Mọi tool chạy trong một Windows job object, không mở cửa sổ console. Dừng = kết thúc cả cây tiến trình.
- `console = true`: stdout/stderr hiện trực tiếp trong tab "Đang chạy" của launcher, có nút Dừng. `console = false`: chạy ẩn, stderr ghi ra file; lỗi (exit code ≠ 0) thì báo trong cửa sổ launcher, và hiện toast nếu cửa sổ đang ẩn.
- Tool phải ghi dữ liệu ra `%TEMP%`, Documents hoặc `P:\`, vì thư mục tool chỉ đọc.
- **Cập nhật tool**: admin deploy sang thư mục version mới (`tool/resize/1.5.0/`) rồi sửa `entry` trong `launcher.toml`. Không ghi đè file đang có người chạy.
- Fedora: feature 005 ẩn bảng công cụ ("Công cụ chưa hỗ trợ trên Fedora"). Dự kiến sau này: hỗ trợ `kind = "exe"` khi có `entry_linux`, và Python khi có `runtime_linux` hoặc python3 của hệ thống. Bỏ qua `bat`.

### 3.9 Gửi file P2P
- **Danh bạ**: private `GET /peers` trả về các peer online: tên hiển thị, `user_id`, user, IP NetBird, launcher có đang bật nhận file không (heartbeat 30 giây qua `POST /presence`). `GET /users` trả mọi user đã duyệt, không bị khoá (cho hộp thư).
- **Receiver**: khi launcher mở và "Nhận file" đang bật (mặc định tắt), nó listen `TCP 47800` **chỉ trên IP NetBird**. Không tạo firewall rule: NetBird client tự thêm rule `Netbird` cho phép inbound tới IP NetBird, mọi profile (kiểm trên client 0.85). Launcher đóng ngay kết nối có IP nguồn ngoài `100.64.0.0/10`.
- **Giao thức HTTP/1.1**:
  1. `POST /v1/offer {files:[{name,size,sha256}], resume_of?}` → receiver tra người gửi theo IP nguồn qua `/peers`, hiện popup *Chấp nhận / Từ chối* (60 giây) → trả `{transfer_id, received}` hoặc 403.
  2. `PUT /v1/transfer/{transfer_id}/{index}` gửi stream, header `Content-Range` để resume. `HEAD` để lấy số byte đã nhận. `DELETE /v1/transfer/{id}` để huỷ.
  3. Receiver verify sha256, lưu vào `Downloads\Polym\<sender>\`, rồi thông báo. Chi tiết: `specs/006-p2p-file-transfer/contracts/p2p-protocol.md`.
- Receiver từ chối mọi IP nguồn không thuộc dải NetBird. Tên file được chuẩn hoá (chống path traversal).
- **Fallback offline**: copy vào `P:\_inbox\<user_id NetBird>\<batch>\` kèm `polym-meta.json` (ghi sau cùng). Launcher của người nhận quét inbox khi ổ share sẵn sàng và mỗi 5 phút, báo "Bạn có N file". Cron xoá file `_inbox` sau 30 ngày.
- UI: chọn người nhận (danh bạ) → kéo-thả file → thanh tiến trình. Có lịch sử gửi và nhận.

### 3.10 Đổi tên (D12)
- **Tên trong mạng**: private `PUT /peer-name {name}`. Gateway xác định peer từ IP rồi gọi `PUT /api/peers/{id}` với `name`. Có hiệu lực ngay.
- **Tên máy Windows**: launcher chạy `polym-helper.exe rename-computer <name>` bằng `ShellExecuteExW runas` (một UAC). Helper kiểm lại tên, từ chối máy domain, gọi `SetComputerNameExW(ComputerNamePhysicalDnsHostname)`. Validate (crate `polym-names`): 1–15 ký tự, `A-Z a-z 0-9 -`, không toàn số, không bắt đầu hoặc kết thúc bằng `-`. Tên chờ khởi động lại đọc từ `NV Hostname` (`HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters`). Sau đó hỏi "Khởi động lại ngay / Để sau" (`shutdown /r`). Launcher tự gọi đổi tên trong mạng (chữ thường) cho khớp. Chi tiết: `specs/007-rename-device/research.md`.
- Fedora: `pkexec hostnamectl set-hostname <name>`.

### 3.11 Kiểm tra bản mới
Chi tiết ở `specs/008-launcher-self-update/` (research R1–R13).
- Private `GET /release` trả `manifest.json` (cùng file ở `R:\launcher\`): JSON tĩnh của Tauri, chỉ có
  `platforms["windows-x86_64"]`, thêm `min_supported` và `fedora.url` (contracts/update-manifest.md).
- Kiểm khi kết nối lần đầu trong phiên, mỗi 6 giờ, và nút "Kiểm tra cập nhật" ở màn Tài khoản. Thấy bản mới thì tải nền
  vào `%LOCALAPPDATA%\Polym\updates\<v>\` (tải tiếp bằng `Range`) và kiểm chữ ký ngay.
- Cài bằng `tauri-plugin-updater` (`install(bytes)` kiểm chữ ký lần hai), NSIS passive per-user, không UAC, tự mở lại.
- Dưới `min_supported`: màn khoá, chặn chạy công cụ và gửi file, tắt nhận file tạm thời.
- Fedora chỉ thông báo; "Tải bản mới" mở RPM trên gateway bằng trình duyệt.
- Phát hành: `scripts/release.ps1` trên máy dev, khoá ký riêng có mật khẩu chỉ nằm trên máy dev.

---

## 4. Hợp đồng API của polym-gateway

Hợp đồng chi tiết (thứ tự kiểm tra, mã lỗi, ví dụ) nằm ở `specs/001-polym-gateway-server/contracts/`. Mục này
là bản tóm tắt. Mọi lỗi có dạng `{"error": {"code", "message"}}`.

### 4.1 Onboard (public qua Traefik, tiền tố `/polym/onboard`)
| Method | Path | Body | Trả về |
|---|---|---|---|
| GET | `/health` | | `{ok, version, upstream, vpn_ip}` |
| GET | `/pending` | | `[{id,name,email,idp,registered_at_estimate}]` |
| POST | `/approve` | `{user_id}` | `{ok}`. Chỉ chấp nhận user đang `pending_approval`; lỗi `NOT_FOUND`, `NOT_PENDING` (409) |
| POST | `/password/reset` | `{email, device_id, recovery_key, new_password}` | `{ok}`, hoặc lỗi `BAD_REQUEST`, `WEAK_PASSWORD`, `INVALID_KEY` (401), `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`, `UPSTREAM_UNAVAILABLE` (503, kể cả khi chờ lượt kiểm tra key quá 10 giây) |

Không có endpoint invite: spike S1 xác nhận launcher gọi thẳng management mà không cần PAT.

### 4.2 Private (chỉ trên IP NetBird của server, cổng 7000)
Danh tính lấy từ IP nguồn → `GET /api/peers` → peer → user (cache 60 giây). IP không thuộc peer nào thì mọi
endpoint trả 403 `UNKNOWN_PEER`.

| Method | Path | Mô tả |
|---|---|---|
| GET | `/me` | `{user_id, email, name, role, idp, peer_id, peer_name, ip}` |
| POST | `/recovery/enroll` | `{device_id}` → `{recovery_key}` (`Cache-Control: no-store`). Từ chối owner/admin và user không phải local |
| POST | `/password/reset` | `{new_password}` → `{ok}`. Lỗi như onboard, bỏ bước key |
| GET | `/smb-credential` | `{host, ip, user, password}` (`Cache-Control: no-store`) |
| GET | `/peers` | `[{peer_id, peer_name, user_name, email, ip, receiving}]`: peer online có user, trừ máy gọi |
| POST | `/presence` | `{receiving: bool}` → `{ok}`. Hết hạn sau 90 giây |
| PUT | `/peer-name` | `{name}` → `{ok, name}`. Tên chuyển chữ thường; trùng thì 409 `NAME_TAKEN` |
| GET | `/release`, `/release/{file}` | Manifest và file cập nhật (hỗ trợ `Range`, `HEAD`); tên file chứa `/`, `\`, `..` thì 400 |

### 4.3 Thành phần server
- `/etc/polym/gateway.toml`: domain (`vpn.junnio.online`), đường dẫn PAT (`/etc/polym/pat`, 0640 root:polym-gw), mật khẩu Samba, địa chỉ listen (onboard `172.30.0.1:8091`, private `<IP wt0>:7000`), `trusted_proxy` (IP Traefik), tên container `netbird-server`. `server/install.sh` cập nhật `private_listen`, `server_wt0_ip`, `trusted_proxy` mỗi lần chạy.
- `/usr/local/sbin/polym-nb-passwd`: đọc email (argv, regex email) và mật khẩu (stdin), rồi `docker exec -i netbird-server … admin user change-password …`.
- `/etc/sudoers.d/polym`: `polym-gw ALL=(root) NOPASSWD: /usr/local/sbin/polym-nb-passwd`.
- `polym-admin` (binary riêng, cùng crate): `invite`, `list-pending`, `revoke-recovery <email>`, `smb-rotate`, `validate-tools`. Exit code 0/1/2/3 theo `contracts/polym-admin-cli.md`.
- PAT thuộc một **service user** NetBird tên `polym-gateway`, role admin. Service user này chưa tồn tại (spike S2), phải tạo trước khi chạy gateway.

---

## 5. Thiết kế giao diện

### 5.1 Nguyên tắc
- Người dùng không rành máy tính: mỗi màn hình **một hành động chính**, nút to (cao ≥ 40 px), chữ ≥ 14 px, từ ngữ đời thường ("Kết nối mạng công ty", không dùng "netbird up").
- **Thanh trạng thái luôn ở trên cùng**: xanh = Đã kết nối, vàng = Đang xử lý hoặc Chờ duyệt, đỏ = Lỗi kèm nút "Sửa giúp tôi" (chạy lại state machine).
- **Lần đầu mở là wizard 4 bước** có thanh tiến độ: ① Cài đặt → ② Đăng nhập/Đăng ký → ③ Duyệt tài khoản (chỉ khi pending) → ④ Kết nối ổ mạng → Xong.
- Lỗi nào cũng có: một câu giải thích, nút "Thử lại", và liên kết "Copy thông tin gửi admin" (copy mã lỗi, version, 50 dòng log cuối).
- Theme sáng/tối theo hệ thống. Màu nhấn lấy từ `launcher.toml`.
- Cửa sổ 960×640, kích thước tối thiểu 800×560. Launcher có icon ở system tray (menu "Mở Polym", "Thoát").
  Chế độ "Chạy nền khi đóng cửa sổ" (mặc định bật, tắt được ở Trang chủ): đóng cửa sổ thì huỷ WebView và
  launcher chạy tiếp dưới khay; tắt thì đóng cửa sổ là thoát hẳn.

### 5.2 Bố cục panel chính
```
┌───────────────────────────────────────────────────────────────────┐
│ ◉ POLYM        ● Đã kết nối · may-cua-an · 12 máy online    [⚙]   │
├──────────────┬────────────────────────────────────────────────────┤
│ 🏠 Trang chủ  │  🔍 Tìm công cụ…                                   │
│ 🧰 Công cụ    │  Thiết kế                                          │
│ 📤 Gửi file   │  ┌───────┐ ┌───────┐ ┌───────┐ ┌───────┐           │
│ 💾 Ổ mạng     │  │ [icon]│ │ [icon]│ │ [icon]│ │ [icon]│           │
│ 👤 Tài khoản  │  │Resize │ │Export │ │Render │ │  …    │           │
│ ✅ Duyệt TK   │  └───────┘ └───────┘ └───────┘ └───────┘           │
│ 🖥 Đổi tên    │  Tiện ích                                          │
│              │  ┌───────┐ ┌───────┐                               │
│              │  │ [icon]│ │ [icon]│                               │
├──────────────┴────────────────────────────────────────────────────┤
│ v1.3.0 · Ổ P: R: T: ✓ · Nhận file: Bật                            │
└───────────────────────────────────────────────────────────────────┘
```
| Mục | Nội dung |
|---|---|
| **Trang chủ** | Thẻ trạng thái (NetBird, ổ mạng, phiên bản), tool được ghim (`home_pinned`), file nhận gần đây, thông báo từ admin (`ui.announcement`) |
| **Công cụ** | Lưới thẻ theo `category`, ô tìm kiếm, tooltip hiện `description`. Bấm thì chạy, đang chạy thì có badge xoay |
| **Gửi file** | Trái: danh bạ online (avatar chữ cái, tên, chấm xanh nếu đang nhận). Phải: vùng kéo-thả, danh sách file, nút Gửi. Bên dưới là tab lịch sử |
| **Ổ mạng** | Trạng thái 3 ổ, nút "Mở", "Kết nối lại", đổi ký tự ổ |
| **Tài khoản** | Email, loại tài khoản (Local/Google), nút "Đổi/Đặt lại mật khẩu", "Đăng xuất", "Đăng nhập lại", phiên bản và "Kiểm tra cập nhật" (không có màn Cài đặt: công tắc nằm ở mục liên quan) |
| **Duyệt TK** | Danh sách pending dạng thẻ (tên, email, icon Google/Local, "tạo 3 phút trước") và nút "Đây là tôi – Duyệt" |
| **Đổi tên** | Thẻ 1 "Tên trong mạng" (đổi ngay). Thẻ 2 "Tên máy Windows" (cảnh báo cần khởi động lại, có biểu tượng khiên UAC) |
| **Popup nhận file** | "An muốn gửi bạn 3 file (120 MB)", danh sách tên file, nút Chấp nhận / Từ chối, đếm ngược 60 giây |

Các mục `send_file`, `rename_desktop`, `approve_pending` ẩn hoặc hiện theo `[features]`.

### 5.3 File khai báo của admin: `/disk/polym/tool/launcher.toml`
```toml
schema = 1

[ui]
title = "Polym"
accent = "#2F6FED"
announcement = "Bảo trì server 22h thứ 7"   # để trống thì ẩn
home_pinned = ["resize", "render"]

[features]
send_file = true
rename_desktop = true
approve_pending = true

[runtimes]
"python-3.12" = "_runtime/python-3.12/python.exe"

[[category]]
id = "design"
name = "Thiết kế"
order = 1

[[category]]
id = "util"
name = "Tiện ích"
order = 2

[[tool]]
id = "resize"
name = "Resize ảnh"
description = "Giảm kích thước ảnh hàng loạt"
category = "design"
order = 1
icon = "icons/resize.png"       # file trên ổ tool: png/svg/ico, khuyến nghị 128×128
kind = "python"                 # python | exe | bat
runtime = "python-3.12"
entry = "resize/1.5.0/main.py"
args = ["--gui"]
console = false
platforms = ["windows"]         # windows | linux

[[tool]]
id = "cleanup"
name = "Dọn file tạm"
category = "util"
icon = "lucide:trash-2"         # icon có sẵn trong launcher (bộ Lucide)
kind = "bat"
entry = "cleanup/run.bat"
console = true
```
Quy tắc:
- Icon: nếu bắt đầu bằng `lucide:` thì dùng icon có sẵn. Ngược lại là đường dẫn tương đối trên ổ tool. Không tải được ảnh thì dùng icon mặc định theo `kind`.
- Launcher đọc lại file khi mở, khi bấm "Làm mới", và mỗi 5 phút. File lỗi thì giữ bản hợp lệ gần nhất và hiện banner vàng "Cấu hình công cụ có lỗi (dòng X)".
- Tool có `platforms` không khớp OS thì bị ẩn.
- File `.exe` (và `python.exe` của runtime) trên server phải có bit thực thi (`chmod 755`). Thiếu bit này Samba từ chối, launcher báo `TOOL_START_FAILED` với mã Windows 5.
- Admin có thể chạy `polym-admin validate-tools` trên server để kiểm tra trước khi lưu.

---

## 6. Prompt cho spec-kit

### 6.1 `/speckit.constitution`
```
Hiến chương Polym Launcher:
1. Nhẹ: bộ cài Windows ≤15 MB, RAM idle của tiến trình launcher ≤80 MB.
2. Đặc quyền tối thiểu: thao tác thường ngày không cần admin. Chỉ polym-helper được bật UAC, cho đúng 3 việc: cài NetBird, tạo firewall rule P2P, đổi hostname. Map ổ mạng luôn chạy ở user context.
3. PAT admin NetBird chỉ nằm trên server (polym-gateway), không bao giờ có trong binary hay repo.
4. Danh tính trong mạng = NetBird: IP nguồn → peer → user. Không xây hệ đăng nhập riêng.
5. Mọi dịch vụ Polym chỉ đi qua VPN, ngoại trừ /polym/onboard/* trên domain NetBird (Traefik có sẵn).
6. NetBird cài từ release chính thức, có kiểm checksum. Bản cập nhật launcher phải đúng chữ ký Tauri updater.
7. Khi làm việc với NetBird, luôn tra skill /netbird-docs trong project trước khi viết code gọi API hoặc CLI.
8. Người dùng không rành máy: toàn bộ UI tiếng Việt, mọi lỗi có giải thích kèm nút Thử lại và Copy log.
9. Windows 10/11 là ưu tiên. Fedora đạt tính năng tương đương ở mức có thể.
10. Test-first cho: parser `netbird status`, parser launcher.toml, giao thức P2P, logic reset mật khẩu của gateway. Test tích hợp với server NetBird staging.
```

### 6.2 Feature cho `/speckit.specify` (mỗi khối là một lần chạy)

**000-gateway-server**
```
Xây polym-gateway: service Rust (axum, SQLite) chạy systemd trên host Debian cạnh NetBird self-hosted (Docker, Traefik có sẵn). Giữ PAT của service user NetBird. Có hai listener. Onboard (public qua route Traefik /polym/onboard/*): health, liệt kê user pending_approval, approve user pending, reset mật khẩu bằng recovery key gắn máy. Private (chỉ trên IP NetBird của server): /me, recovery/enroll, password/reset (xác định user qua IP peer), smb-credential (một account Samba chung), peers + presence cho P2P, peer-name, release. Reset mật khẩu chạy admin CLI của netbird-server qua wrapper sudo giới hạn, từ chối role owner/admin và user không phải local. Kèm CLI polym-admin (invite, list-pending, revoke-recovery, smb-rotate, validate-tools). Kèm script cài đặt server: Samba (3 share, bind wt0, SMB3 signing bắt buộc, share rw, release/tool ro), route Traefik, firewall, cron dọn share. Hợp đồng API theo mục 4 của tài liệu thiết kế.
```

**001-netbird-bootstrap-connect**
```
Khi mở launcher: kiểm tra NetBird client. Nếu chưa có thì tải MSI chính thức mới nhất đúng arch, kiểm checksum, cài silent qua polym-helper (UAC), ghi policy ManagementURL. Đảm bảo management URL là https://<domain>:443. Tự chạy netbird up để mở trình duyệt xác thực. Poll netbird status --json và hiện trạng thái rõ ràng (chờ đăng nhập, đang kết nối, chờ duyệt, đã kết nối, lỗi) với timeout và nút thử lại. Điều hướng theo state machine: chưa đăng nhập → màn chào; pending → màn duyệt tài khoản; đã kết nối → panel chính. Fedora cài qua repo chính thức bằng pkexec.
```

**002-register-and-approve**
```
Người dùng dán link hoặc token mời, xem email/tên/hạn, đặt mật khẩu đúng policy (kiểm tra trực tiếp) và chấp nhận lời mời, sau đó launcher tự kết nối. Người dùng đăng nhập Google mà đang chờ duyệt thì thấy danh sách tài khoản pending (tên, email, nguồn, thời gian tạo, mới nhất trước), bấm "Đây là tôi – Duyệt", xác nhận, và launcher tự kết nối lại. Có làm mới và thông báo khi danh sách trống.
```

**003-password-self-service**
```
Lần đầu kết nối, launcher đăng ký recovery key gắn máy và lưu an toàn (Credential Manager / keyring). Người dùng đổi hoặc đặt lại mật khẩu mà không cần admin: nếu đang kết nối thì xác thực qua mạng, nếu mất kết nối thì dùng recovery key của máy. Tài khoản admin/owner bị từ chối kèm hướng dẫn. Tài khoản Google không có chức năng này. Máy không có key mà đang offline thì hướng dẫn liên hệ admin. Sau khi đổi, launcher tự kết nối lại.
```

**004-network-drives**
```
Sau khi kết nối, launcher lấy credential Samba chung từ gateway, lưu vào Credential Manager, map 3 ổ (share rw, release ro, tool ro) theo tên DNS NetBird của server, thêm host vào zone Intranet, tự map lại mỗi lần mở. Có màn Ổ mạng để xem trạng thái, mở, kết nối lại, đổi ký tự ổ. Lỗi SMB được dịch ra tiếng Việt.
```

**005-tool-panel-and-runner**
```
Launcher đọc launcher.toml trên ổ tool để dựng giao diện: tiêu đề, màu nhấn, thông báo, tool ghim, bật/tắt tính năng, category, tool (tên, mô tả, icon là file ảnh trên ổ hoặc icon Lucide có sẵn, kind python|exe|bat, runtime, entry, args, console, platforms). Chạy tool trực tiếp từ ổ mạng: Python bằng runtime embeddable trên ổ (không cài Python ở client, -B, PYTHONDONTWRITEBYTECODE), exe trực tiếp, bat bằng cmd với thư mục làm việc trên ổ chữ cái. console=true thì mở cửa sổ log trực tiếp có nút Dừng. Tự đọc lại cấu hình, giữ bản hợp lệ gần nhất khi file lỗi. Có ô tìm kiếm.
```

**006-p2p-file-transfer**
```
Người dùng chọn một máy đang online trong danh bạ và gửi nhiều file. Người nhận thấy popup Chấp nhận/Từ chối (60 giây). File truyền trực tiếp qua IP NetBird, có tiến trình, resume, kiểm sha256. Receiver chỉ nghe trên IP NetBird khi đang bật Nhận file, và chỉ nhận từ dải NetBird. Người nhận offline thì có thể gửi vào hộp thư trên ổ share, và người nhận được báo khi mở launcher. Có lịch sử gửi/nhận.
```

**007-rename**
```
Hai chức năng đổi tên: tên trong mạng NetBird (qua gateway, có hiệu lực ngay, không cần admin) và hostname Windows (UAC, validate NetBIOS, hỏi khởi động lại, rồi đồng bộ tên trong mạng). Fedora dùng hostnamectl qua pkexec.
```

**008-self-update**
```
Mỗi lần mở, launcher kiểm tra manifest phiên bản do gateway phục vụ từ thư mục release. Có bản mới thì hiện ghi chú và cho cập nhật. Dưới min_supported thì bắt buộc. Gói cập nhật phải đúng chữ ký, cài xong tự khởi động lại.
```

### 6.3 Ghi chú cho `/speckit.plan`
```
Stack:
- Launcher: Tauri 2 + Rust (tokio, reqwest/rustls, serde, toml, windows-rs cho Credential Manager/registry/net use), frontend SolidJS hoặc Svelte + Lucide icons. Plugin: updater, single-instance, notification, dialog.
- polym-helper: binary Rust riêng, manifest requireAdministrator, lệnh: install-netbird, firewall-p2p, rename-computer.
- polym-gateway + polym-admin: Rust axum + sqlx(SQLite) + argon2, verify JSON qua serde, systemd unit.
- Server: Samba 4, Traefik dynamic route, cron, wrapper polym-nb-passwd, sudoers.
- Đóng gói: NSIS per-user (Windows), RPM (Fedora). CI: GitHub Actions windows-latest + fedora container.
- Cấu trúc repo: /launcher (tauri), /helper, /gateway, /server (scripts, config mẫu), /docs.

Spike (kết quả chi tiết ở docs/spikes.md, dùng làm nguồn research cho plan):
S1: Xong. Invite get/accept không cần PAT, launcher gọi thẳng management.
S2: Xong. Management 0.84.0, dashboard v2.100.0, user approval đã bật. Chưa có service user polym-gateway.
S3: Xong một phần. Pending/blocked hiện ra là NeedsLogin trong status --json; nhận biết qua lỗi của netbird up hoặc fallback /pending. Còn mở: chuỗi lỗi thật khi pending, test trong 001/002.
S4: Xong. admin user change-password --email … --password-file - trong container netbird-server.
S5: Còn mở, chặn 004 và 005. Làm trong 000 sau khi smbd listen được trên wt0. Cần Win10 22H2 và Win11 24H2 Home/Pro, đo Python qua relay so với P2P.
S6: Xong. websecure, letsencrypt, traefik-dynamic.yaml (mount một file), onboard ở 172.30.0.1:8091. Đã backup, chưa áp dụng route.
```

---

## 7. Quyền và thông tin cần bạn cung cấp khi build

| # | Cần | Dùng cho |
|---|---|---|
| 1 | SSH vào Debian bằng user có sudo | Cài Samba, gateway, route Traefik, wrapper, kiểm tra version |
| 2 | ~~Thư mục cài NetBird và domain NetBird~~ Đã có: `/home/junnio/netbird`, `vpn.junnio.online` | Spike S2, S4, S6 |
| 3 | Tạo service user `polym-gateway` (role admin) trong Dashboard và lấy PAT, **đặt thẳng vào `/etc/polym/pat` trên server**, không dán vào chat | Gateway gọi API |
| 4 | Google connector đã cấu hình trong Dashboard (nếu chưa có) | Đăng nhập Google |
| 5 | DNS domain của mạng NetBird và tên peer của server | Map ổ, zone Intranet |
| 6 | Một máy Windows 10 và một máy Windows 11 để test, cộng máy Fedora của bạn | Test E2E |
| 7 | Repo Git và GitHub Actions (hoặc runner Windows) | Build/CI |
| 8 | Skill `/netbird-docs` trong project | Nguồn tham chiếu API chính |
| 9 | *(Tuỳ chọn)* Chứng chỉ code signing | Tránh cảnh báo SmartScreen |

---

## 8. Nguồn
- NetBird Local User Management: https://docs.netbird.io/selfhosted/identity-providers/local
- NetBird Users API: https://docs.netbird.io/api/resources/users
- NetBird Admin CLI: https://docs.netbird.io/selfhosted/maintenance/admin-cli
- NetBird Pending approval: https://docs.netbird.io/help/troubleshooting-account-access
- NetBird Windows install: https://docs.netbird.io/how-to/installation/windows
- NetBird GPO / policy registry: https://docs.netbird.io/manage/peers/mdm-deployment/windows-gpo-deployment
- NetBird External reverse proxy: https://docs.netbird.io/selfhosted/external-reverse-proxy
- NetBird Combined container (Traefik + netbird-server): https://docs.netbird.io/selfhosted/migration/combined-container
- Microsoft SMB signing (Win11 24H2): https://learn.microsoft.com/windows-server/storage/file-server/smb-signing
