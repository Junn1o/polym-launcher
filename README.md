# Polym Launcher

Launcher desktop đưa nhân viên vào mạng nội bộ công ty dựng trên NetBird self-hosted: đăng nhập/đăng ký,
gắn ổ mạng Samba (P: R: T:), chạy công cụ trên ổ mạng, gửi file P2P, đổi tên máy, tự cập nhật.

Tài liệu này dành cho người đã quen Linux, Docker, NetBird và build Rust/Node. Thiết kế đầy đủ ở
[`docs/design.md`](docs/design.md).

## Kiến trúc

```
Internet ──443──► Traefik (của NetBird) ──► netbird-server (mgmt, signal, relay, Dex)
                     │ /polym/onboard/*
                     ▼
                 polym-gateway (systemd, Rust, SQLite)
                   onboard: 172.30.0.1:8091 (qua Traefik, cho máy chưa vào VPN)
                   private: <IP wt0>:7000   (chỉ trong VPN)
                 Samba, chỉ trên wt0: polym-share (rw), polym-release (ro), polym-tool (ro)

Client Windows: NetBird client chính thức + Polym Launcher (Tauri 2) + polym-helper.exe (UAC khi đổi tên máy)
```

| Thành phần | Thư mục |
|---|---|
| Gateway và CLI quản trị `polym-admin` | `gateway/` |
| Script cài server | `server/install.sh`, `server/lib/`, `server/templates/` |
| Logic launcher (không phụ thuộc Tauri) | `crates/polym-core/` |
| App Tauri 2 + Svelte 5 | `launcher/` |
| Helper nâng quyền | `helper/` |
| Parser `launcher.toml` | `crates/polym-toolcfg/` |

## Yêu cầu

### Server

- Debian 12, x86_64, quyền root. Script từ chối bản Debian khác.
- NetBird self-hosted chạy bằng Docker Compose: container `netbird-server` (management, signal, relay, Dex
  gộp chung), dashboard, và Traefik.
  - Phiên bản đã kiểm chứng: **0.84.0, 0.85.0, 0.85.1** (`server/lib/preflight.sh`). Nên ghim tag image, không dùng
    `:latest`, để NetBird không tự lên bản chưa kiểm.
  - Traefik có entryPoint `websecure`, certResolver `letsencrypt`, đọc file provider dynamic (mặc định
    `/home/junnio/netbird/traefik-dynamic.yaml`, bind-mount một file).
  - Docker network `netbird_netbird`, dải `172.30.0.0/24`, gateway `172.30.0.1`.
- Domain có DNS và chứng chỉ Let's Encrypt qua Traefik (mặc định `vpn.junnio.online`).
- NetBird client chạy trên chính host, đã `Connected`, interface `wt0` có IPv4. Host là một peer trong mạng.
- Gói: `samba` (`smbd`, `smbpasswd`, `pdbedit`), `nftables`, `cron`, `curl`, `sudo`, `docker`.
- Ổ dữ liệu mount ở `/disk/polym` (đổi được bằng `POLYM_DISK`).
- Một service user NetBird tên `polym-gateway`, role **admin**, cùng Personal Access Token (PAT) của nó.

### Máy client

- Windows 10/11 x64. WebView2 Runtime (Windows 11 có sẵn).
- NetBird client bản chính thức, cài trước. Launcher hiện chưa tự cài NetBird: nếu thiếu, launcher hiện màn
  "chưa cài NetBird".
- Không cần quyền admin để cài launcher (cài per-user vào `%LOCALAPPDATA%`). Chỉ đổi tên máy Windows mới hỏi UAC.
- Fedora: có gói RPM nhưng chỉ có kết nối, tài khoản, đổi tên. Ổ mạng, công cụ và gửi file bị ẩn.

### Máy build

- Rust stable (`rustup`), `cargo fmt`, `clippy`.
- Node.js LTS và npm.
- Điều kiện build của Tauri 2 cho từng hệ: Windows cần WebView2 và NSIS (Tauri CLI tự tải); Fedora cần
  `gcc gcc-c++ rpm-build` cùng các gói webkit2gtk như CI (`.github/workflows/launcher.yml`).
- Gateway build trên Linux x86_64 (`cargo build --release -p polym-gateway`), hoặc lấy artifact
  `polym-gateway-linux-x86_64` của CI (`.github/workflows/gateway.yml`).

## Cài server

Các lệnh dưới chạy trên host Debian, trong thư mục repo đã clone.

**1. Cài NetBird self-hosted** theo tài liệu NetBird (bản combined + Traefik). Mở dashboard, đăng nhập bằng
tài khoản owner.

**2. Đưa host vào mạng NetBird.**

```sh
netbird up --management-url https://<domain>
netbird status            # cần "Management: Connected"
ip -4 addr show wt0       # ghi lại IP này, gọi là <IP wt0>
```

**3. Tạo service user và PAT.** Trên dashboard: *Team → Service Users → Create*, tên `polym-gateway`, role
`admin`, rồi tạo PAT. Ghi PAT vào server, không xuống dòng thừa:

```sh
sudo install -d -m 0750 /etc/polym
printf '%s' '<PAT>' | sudo tee /etc/polym/pat >/dev/null
sudo chmod 0640 /etc/polym/pat
```

Script sẽ đổi chủ file thành `root:polym-gw` khi tạo group. PAT có hạn: khi PAT hết hạn hoặc bị xoá, gateway trả
`503 UPSTREAM_UNAVAILABLE` cho mọi chức năng cần NetBird (xem phần Xử lý sự cố).

**4. Cài gói hệ thống.**

```sh
sudo apt install samba nftables cron curl
```

**5. Chuẩn bị binary gateway.** Script chép `polym-gateway` và `polym-admin` từ `server/bin/` (hoặc thư mục
truyền qua `--bin-dir`) vào `/usr/local/bin`.

```sh
cargo build --release -p polym-gateway
mkdir -p server/bin
cp target/release/polym-gateway target/release/polym-admin server/bin/
```

**6. Đặt biến cho môi trường của bạn.** Mặc định là của server gốc; đổi bằng biến môi trường:

| Biến | Mặc định | Ý nghĩa |
|---|---|---|
| `POLYM_DOMAIN` | `vpn.junnio.online` | Domain NetBird |
| `POLYM_NETBIRD_DIR` | `/home/junnio/netbird` | Thư mục compose của NetBird |
| `POLYM_TRAEFIK_DYNAMIC` | `$POLYM_NETBIRD_DIR/traefik-dynamic.yaml` | File dynamic của Traefik |
| `POLYM_TRAEFIK_CONTAINER` | `netbird-traefik` | Tên container Traefik |
| `POLYM_NETBIRD_CONTAINER` | `netbird-server` | Tên container NetBird |
| `POLYM_DOCKER_NETWORK` | `netbird_netbird` | Network Docker của NetBird |
| `POLYM_ONBOARD_ADDR` | `172.30.0.1:8091` | Địa chỉ onboard (gateway của network Docker) |
| `POLYM_PROXY_NET` | `172.30.0.0/24` | Dải được gọi onboard |
| `POLYM_PRIVATE_PORT` | `7000` | Cổng API private trên wt0 |
| `POLYM_DISK` | `/disk/polym` | Gốc dữ liệu |
| `POLYM_VPN_IF` | `wt0` | Interface NetBird |

`sudo` bỏ biến môi trường, nên truyền ngay trên dòng lệnh: `sudo POLYM_DOMAIN=vpn.example.com ./server/install.sh`.

Sau lần chạy đầu, sửa `/etc/polym/gateway.toml` nếu cần (mẫu: `server/templates/gateway.toml.example`). Script
tự cập nhật `private_listen`, `server_wt0_ip`, `trusted_proxy` mỗi lần chạy, các khoá khác giữ nguyên.

**7. Chạy thử, rồi cài thật.**

```sh
sudo ./server/install.sh --dry-run
sudo ./server/install.sh
```

Script idempotent, chạy lại an toàn. Thứ tự: kiểm điều kiện → user/group (`polym`, `polym-gw`,
`polym-admins`) → thư mục → gateway (systemd) → wrapper đổi mật khẩu + sudoers → nftables → Samba → route
Traefik → cron dọn `share`. Mọi file bị sửa được backup; cuối lần chạy script in lệnh rollback:

```sh
sudo ./server/install.sh --rollback <thư mục backup>
```

Tuỳ chọn khác: `--skip-traefik`, `--skip-firewall`, `--force-traefik`, `--cleanup-days N` (dọn `share`, mặc định 7),
`--inbox-days M` (dọn `share/_inbox`, mặc định 30), `--bin-dir DIR`.

Cây thư mục sau khi cài:

```
/disk/polym/share            polym:polym          2775  ổ P: (đọc/ghi), _inbox/ cho gửi file
/disk/polym/release/launcher root:polym-admins    2775  ổ R: (chỉ đọc), bộ cài và manifest cập nhật
/disk/polym/tool             root:polym-admins    2775  ổ T: (chỉ đọc), công cụ và launcher.toml
/var/lib/polym/gateway.db    polym-gw                    SQLite của gateway
```

**8. Kiểm tra.**

```sh
systemctl is-active polym-gateway smbd polym-nft
curl -s -o /dev/null -w '%{http_code}\n' https://<domain>/polym/onboard/health   # 200
```

Từ một máy đã vào VPN: `curl http://<IP wt0>:7000/me` trả JSON tài khoản của máy đó.

**9. Cấu hình công cụ (tuỳ chọn).** Tạo `/disk/polym/tool/launcher.toml`:

```toml
schema = 1

[ui]
title = "Tên công ty"
accent = "#2f6fed"
announcement = ""
home_pinned = ["hello"]

[features]
send_file = true
rename_desktop = true
approve_pending = true

[runtimes]
"python-3.12" = "_runtime/python-3.12/python.exe"

[[category]]
id = "util"
name = "Tiện ích"

[[tool]]
id = "hello"
name = "Hello"
description = "Ví dụ"
category = "util"
kind = "python"          # python | exe | bat
runtime = "python-3.12"
entry = "demo/hello.py"  # đường dẫn tương đối trong ổ T:
console = true           # true: log hiện trong tab "Đang chạy"; false: chạy ẩn
```

Python dùng bản embeddable đặt trong `tool/_runtime/`, client không cần cài Python. Sau khi cập nhật code Python,
chạy `python -m compileall` trên server vì client không ghi được `.pyc` lên ổ chỉ đọc. Cập nhật công cụ bằng cách
đặt bản mới vào thư mục version mới rồi sửa `entry`, đừng ghi đè file đang có người chạy. Kiểm file trước khi
lưu:

```sh
polym-admin validate-tools /disk/polym/tool/launcher.toml
```

### Vận hành

```sh
polym-admin invite <email> "<Tên>" [--days 3] [--group <tên>]   # link mời tài khoản local
polym-admin list-pending                                         # tài khoản Google chờ duyệt
polym-admin revoke-recovery <email>                              # thu hồi khoá khôi phục mật khẩu
polym-admin smb-rotate                                           # đổi mật khẩu Samba dùng chung
```

Thêm `--json` để lấy kết quả một dòng. Thêm admin vào group `polym-admins` để họ ghi được vào `release/` và `tool/`.

**Nâng cấp NetBird:** chạy lại các spike trong [`docs/spikes.md`](docs/spikes.md) trên bản mới, rồi thêm
version vào `SUPPORTED_NETBIRD_VERSIONS` trong `server/lib/preflight.sh`. Bỏ qua tạm thời (chưa kiểm chứng):
`sudo SUPPORTED_NETBIRD_VERSIONS="0.84.0 0.85.0 0.85.1 <bản mới>" ./server/install.sh`.

## Build launcher

Domain, địa chỉ gateway private và khoá cập nhật được đóng vào binary lúc build. Với server khác server gốc:

1. Đặt biến khi build: `POLYM_DOMAIN=<domain>`, `POLYM_PRIVATE_BASE=http://<IP wt0>:7000`. Đổi IP wt0 của server thì
   phải build lại.
2. Tạo khoá ký cập nhật và **giữ khoá riêng ngoài repo**:
   ```sh
   npm --prefix launcher run tauri signer generate -- -w ~/.polym/updater.key
   ```
   Đặt khoá công khai vào `plugins.updater.pubkey` trong `launcher/src-tauri/tauri.conf.json` và hằng
   `UPDATE_PUBKEY` (`crates/polym-core/src/update/verify.rs`); test giữ hai chỗ khớp nhau. Sửa
   `plugins.updater.endpoints` thành `http://<IP wt0>:7000/release`.

Build bộ cài Windows (NSIS):

```sh
npm --prefix launcher ci
npm --prefix launcher run helper     # build polym-helper.exe; bắt buộc trước mọi cargo build/test của launcher
npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher
```

Bộ cài ở `target/release-launcher/bundle/nsis/`. Gói Fedora: `--bundles rpm`, chạy trên Fedora.

Chạy bản dev: thoát Polym đã cài (app chỉ cho một instance), `npm --prefix launcher run helper`, rồi
`npm --prefix launcher run tauri dev`.

Kiểm tra trước khi commit:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace          # chạy lâu, nên chạy nền
npm --prefix launcher run check
npm --prefix launcher test
```

## Cài trên máy client

Gửi người dùng link `https://<domain>/polym/download/` (công khai, không cần VPN) cùng link mời. Trang có link tải
NetBird, bộ cài Polym mới nhất theo `manifest.json` (`/polym/download/windows`, `/polym/download/fedora`) và các bước dưới.

1. Cài NetBird client bản chính thức cho Windows.
2. Chạy `Polym_<version>_x64-setup.exe`. Không cần quyền admin. Bộ cài chưa ký Authenticode: Windows báo
   "Windows protected your PC" thì bấm "More info", rồi "Run anyway".
3. Mở Polym:
   - Tài khoản local: chọn "Đăng ký", dán link mời từ `polym-admin invite`, đặt mật khẩu.
   - Tài khoản Google: bấm "Đăng nhập", xác thực trên trình duyệt, rồi bấm "Đây là tôi" ở danh sách chờ duyệt.
4. Khi đã kết nối, launcher tự gắn `P:` (share), `R:` (release), `T:` (tool) và đọc công cụ từ `T:\launcher.toml`.

Bản đầu tiên phải cài tay. Các bản sau launcher tự kiểm cập nhật khi kết nối, mỗi 6 giờ, và khi bấm "Kiểm tra
cập nhật" ở mục Tài khoản.

## Phát hành bản mới

Tăng version workspace (`Cargo.toml`, rồi `cargo update -q --workspace`), commit và merge vào `master`.

### Qua GitHub Actions (workflow `release`)

Khoá ký chỉ nằm trên server; GitHub build bộ cài, runner trên server ký và phát hành.

Chuẩn bị một lần trên server (user chạy runner phải đọc được, `0600`; thiếu file thì Docker tạo thư mục rỗng cùng tên):

```sh
sudo install -m 600 -o junnio -g junnio updater.key /etc/polym/updater.key
printf '%s' '<mật khẩu khoá>' | sudo install -m 600 -o junnio -g junnio /dev/stdin /etc/polym/updater.pass
```

Trên GitHub: Settings → Environments → tạo `release`, bật "Required reviewers" và giới hạn nhánh `master`.

Phát hành: Actions → `release` → "Run workflow" trên `master`, nhập `min_supported` và ghi chú. Workflow từ chối nếu
tag `v<version>` đã có. Xong thì có tag `v<version>`, bộ cài và `manifest.json` mới ở `/disk/polym/release/launcher/`;
log bước "Publish" in lệnh rollback.

### Từ máy dev

Trên máy build Windows có khoá ký:

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\release.ps1 `
  -Version <x.y.z> -MinSupported <x.y.z> -NotesFile <ghi-chú.md>
```

Script build, ký, chép bộ cài và `manifest.json` lên `/disk/polym/release/launcher/` qua SSH (host `local`, đổi
bằng `-Server`), giữ bản manifest cũ. `-MinSupported` cao hơn bản client đang chạy thì client buộc phải cập nhật.

## Xử lý sự cố

| Triệu chứng | Nguyên nhân thường gặp | Cách xử lý |
|---|---|---|
| Mọi chức năng báo lỗi, log launcher có `status=503 code=UPSTREAM_UNAVAILABLE`; ổ mạng báo `SMB_AUTH` | PAT của gateway hết hạn hoặc bị xoá; log `netbird-server` có `token invalid` | Tạo PAT mới cho `polym-gateway`, ghi vào `/etc/polym/pat`, `sudo systemctl restart polym-gateway` |
| `install.sh` dừng ở `NetBird <x> chưa được kiểm chứng` | Image NetBird tự lên bản mới | Xem mục Nâng cấp NetBird |
| `onboard/health` không trả 200 | Route Traefik chưa nạp | Kiểm `traefik-dynamic.yaml`; `docker compose up -d traefik` trong thư mục NetBird |
| Ổ mạng báo `SMB_CONFLICT` (1219) | Windows còn phiên SMB cũ tới server | Bấm "Gỡ kết nối cũ và thử lại" trên màn Ổ mạng |
| Launcher báo chạy bằng quyền admin | Mở launcher bằng "Run as administrator" | Mở lại bình thường; ổ gắn ở phiên admin không hiện trong Explorer |

Log:

- Launcher Windows: `%LOCALAPPDATA%\Polym\logs\launcher.<ngày>.log`, cài đặt ở `%LOCALAPPDATA%\Polym\settings.json`.
- Launcher Fedora: `~/.local/share/polym/logs/`.
- Gateway: `sudo journalctl -u polym-gateway`.
- NetBird server: `docker logs netbird-server`.

Mỗi màn lỗi của launcher có nút "Copy thông tin gửi admin": gói gồm mã lỗi, phiên bản, hệ điều hành, NetBird và
50 dòng log cuối (token đã được che).
