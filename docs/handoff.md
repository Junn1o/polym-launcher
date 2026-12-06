# Bàn giao phiên làm việc — 2026-12-06 (phiên 2)

Tài liệu này dành cho phiên làm việc tiếp theo. Đọc hết trước khi làm gì trên repo.

## 1. Trạng thái hiện tại

- Nhánh mặc định của repo là `master`. Repo không có nhánh `main`.
- PR #1 (`001-polym-gateway-server`) đã merge vào `master`.
- **PR #2** (`fix/samba-bind-all` → `master`) đang mở, chưa merge: https://github.com/Junn1o/polym-launcher/pull/2
  - Gồm các bản sửa phát hiện khi cài 001 lên server thật lần đầu (xem §3).
  - CI xanh tới commit `cd19e95`. Các commit sau chỉ sửa docs, nên không kích hoạt CI (workflow lọc theo path).
- Nhánh `002-register-and-approve` đã có sẵn ở local, trùng `master` (`fdc9327`), chưa có commit riêng.
- `.specify/feature.json` vẫn trỏ `specs/001-polym-gateway-server`. Phải đổi sang 002 trước khi chạy speckit cho 002.
- Repo GitHub đã chuyển sang public.

## 2. Quy tắc bắt buộc (từ người dùng)

- Trả lời bằng tiếng Việt, ngắn gọn.
- Tự commit sau mỗi bước, tự tạo nhánh feature khi cần. **Hỏi trước khi push hoặc tạo PR.** Không tự merge PR.
- Commit và PR không có `Co-Authored-By`, không ghi chú AI dưới bất kỳ hình thức nào. Comment trong code cũng vậy.
- Không đưa email người dùng vào request ra dịch vụ ngoài.
- Không commit PAT, mật khẩu Samba, fixture có email thật. Không in mật khẩu Samba ra chat.
- **Server thật:** mọi thay đổi hệ thống chỉ đi qua `server/install.sh`. Người dùng tự chạy lệnh `sudo`.
- PAT không bao giờ dán vào chat. Người dùng tự ghi vào `/etc/polym/pat`.
- Không thêm user `polym-gw` vào group `docker`.

## 3. Việc đã làm trong phiên này (PR #2)

Cài 001 lên server thật (Debian 12, `junnio-homelab`) và sửa các lỗi gặp phải:

| Vấn đề | Cách sửa |
|---|---|
| smbd chỉ nghe `127.0.0.1:445`, kể cả khi `wt0` đã có IP trước lúc smbd start. Giả định "do thứ tự khởi động" trong spike S5 là sai | Khối `[global]` polym đặt `bind interfaces only = no`. nftables chặn 139/445 ngoài `wt0`/`lo`. Người dùng chọn cách này thay vì bind theo IP |
| Port 445 có thể lộ ra LAN trong lúc cài | Bước firewall chạy **trước** bước Samba (firewall là bước 6, samba là bước 7) |
| Binary build trên ubuntu-latest đòi `GLIBC_2.39`, server có 2.36 | Job `rust` trong CI chạy trong container `rust:1-bookworm` |
| shellcheck crash `commitBuffer: invalid argument` khi gặp tiếng Việt | Job `server-scripts` đặt `LANG=C.UTF-8`. Đã sửa SC2015, SC2034, SC2153 |
| Bats "second run changes nothing" fail. Handoff cũ đổ cho NTFS, thực ra không phải | Stub `chown`/`stat` dùng `grep -F " $f"` nên khớp nhầm thư mục con. Đổi sang awk so khớp đúng đường dẫn. CI giờ 22/22 |
| Host tự gọi `172.30.0.1:8091` bị timeout. Traefik vẫn gọi được, và host tự gọi `100.89.253.110:7000` vẫn được. Chưa rõ nguyên nhân (cần `sudo nft list ruleset`), người dùng quyết định không cần tìm | `step_verify` kiểm health qua `https://vpn.junnio.online/polym/onboard/health`. Khi `--skip-traefik` thì vẫn gọi thẳng `ONBOARD_ADDR` |
| `install_file` ghi đè binary đang chạy, gặp `Text file busy` nhưng vẫn báo `[CHANGED]` | File thực thi được ghi ra `<dest>.polym-new` rồi `mv`. File thường vẫn dùng `cat` để giữ inode (Traefik bind-mount `traefik-dynamic.yaml`). Ghi lỗi thì `fail`. `rollback.sh` sửa theo cách tương tự |
| Tên NetBird (`junnio-homelab.netbird.selfhosted`) không phân giải được trên Windows: `wt0` không có DNS, không có NRPT. Có thể do DNS management tắt, hoặc do Cloudflare WARP | `GET /smb-credential` trả thêm `"ip"` (= `server_wt0_ip`). Client map share bằng `ip`. Đã cập nhật contract và `docs/design.md` |

**Lưu ý:** các backup `/var/backups/polym/20261206-*` tạo trước commit `cd19e95` có `rollback.sh` kiểu cũ. Nếu dùng chúng, chạy `sudo systemctl stop polym-gateway` trước khi rollback.

## 4. Kết quả kiểm chứng trên server (T072 phần lớn)

- `install.sh` chạy lần 2: mọi bước `[SKIP]` (SC-004 đạt).
- Sau `sudo reboot`, các service tự lên: `polym-gateway`, `smbd`, `polym-nft`, `netbird` đều active. Health trả `200` (SC-008 đạt).
- Health qua Traefik trả `200`, `/api/users` trả `401`.
- Từ LAN, `192.168.1.52:445` và `:7000` bị chặn.
- Qua VPN: `/me`, `/smb-credential` và `/peers` trả `200`.
- `net use \\100.89.253.110\polym-tool` thành công. `polym-tool` và `polym-release` chỉ đọc, `polym-share` ghi được.
- SMB `3.1.1`, phiên mã hóa `AES-128-GCM`, ký `AES-128-GMAC` (đọc bằng `smbstatus -b`). Windows báo `Signed=False` vì phiên đã mã hóa. Đã ghi vào `docs/spikes.md` S5.

## 5. Việc còn lại

### 001

- **T071:** người dùng chạy `sudo polym-admin list-pending --json` hoặc curl `GET /api/users` bằng PAT. Ẩn email rồi lưu vào `gateway/tests/fixtures/users-0.84.0.json`, và ghi `idp_id` thật vào `docs/spikes.md`.
- **T072**, các mục chưa làm:
  - Đo SC-005: ping liên tục qua VPN trong lúc `install.sh` chạy.
  - Test US1: đăng nhập Google bằng tài khoản test mới, rồi kiểm `pending` và `approve`.
  - Test US3: recovery enroll và reset, cần user local test `polym-e2e`.
  - US5 (`invite`, `smb-rotate`), US7 (`peer-name`), US8 (`release`).
  - Chạy perf test trên server.
  - Mục SC-009: log không lộ secret.
- **T073 (S5):** đo `python.exe -B -c "import …"` qua P2P và qua relay. Test thêm Win10 22H2 và Win11 24H2 Home nếu có máy.
- Merge PR #2 (người dùng tự merge). Sau đó đánh dấu `[X]` trong `tasks.md` cho các phần đã xong.

### 002 — bước tiếp theo

Người dùng đã gọi `/speckit-clarify` cho 002 nhưng bị dừng giữa chừng do context dài. Làm lại theo thứ tự:

1. `git checkout 002-register-and-approve`. Nếu PR #2 đã merge thì `git merge origin/master` trước.
2. Ghi `.specify/feature.json` thành `{"feature_directory": "specs/002-register-and-approve"}`, rồi commit.
3. Chạy `/speckit-clarify` (tối đa 5 câu hỏi), sau đó `/speckit-plan`, `/speckit-tasks`, `/speckit-analyze`, `/speckit-implement`.
4. Stack cho plan: Tauri 2 + Rust, Lucide, helper riêng `polym-helper` (requireAdministrator), NSIS per-user, RPM cho Fedora. **Chưa chốt SolidJS hay Svelte**, cần hỏi người dùng.
5. Launcher map SMB bằng field `ip` của `/smb-credential`, không dùng `host`.

Bối cảnh: 001 chỉ là phần server. Launcher Windows (`.exe`) bắt đầu từ 002. Spec 002–008 lần lượt là đăng ký/duyệt, mật khẩu, ổ mạng, công cụ, P2P, đổi tên máy, tự cập nhật.

## 6. Truy cập server

- Lệnh `ssh local` (192.168.1.52:2456, user `junnio`) dùng được qua agent của Windows OpenSSH: `/c/Windows/System32/OpenSSH/ssh.exe -o BatchMode=yes local '<lệnh>'`. `ssh` của Git Bash không thấy agent.
- `sudo` trên server đòi mật khẩu, nên Claude chỉ chạy được lệnh không cần root. Lệnh `sudo` do người dùng tự chạy rồi dán kết quả.
- Server đã cài và đăng nhập `gh`. Dùng nó để:
  - đọc log CI: `gh api repos/Junn1o/polym-launcher/actions/jobs/<id>/logs`
  - tải artifact: `gh run download <run> -n polym-gateway-linux-x86_64 -D server/bin`
  - tạo PR: `gh pr create --body-file -`

  Máy dev Windows không có `gh`.
- Repo trên server nằm ở `/disk/polym-launcher`, đang ở nhánh `fix/samba-bind-all`. `server/bin/` chứa binary tải từ CI (untracked). Sau khi tải phải `chmod 0755`, vì artifact zip không giữ bit thực thi.
- Trạng thái CI xem được qua API public, không cần token: `curl https://api.github.com/repos/Junn1o/polym-launcher/actions/runs?branch=<b>`.
- NetBird client trên máy dev là 0.84.1, đã `netbird up` (IP `100.89.0.35`). Máy dev ở cùng LAN với server.

## 7. Mẹo môi trường (Windows dev)

- Shell chính là PowerShell 5.1. Git Bash dùng được cho script POSIX.
- Chạy bats local: `npm i bats@1.11.0` vào scratchpad, rồi `bash <dir>/node_modules/bats/bin/bats <đường dẫn tuyệt đối tới server/tests>`. Lệnh này chạy rất chậm (hơn 5 phút), nên chạy nền hoặc lọc bằng `-f`. Trên NTFS, mode (2775/0600/750) không giữ được, nên test 6 vẫn fail ở local. CI Linux mới là chuẩn.
- Máy dev không có shellcheck. Việc tải binary shellcheck bị chặn bởi quyền, nên chạy shellcheck qua CI.
- Bit thực thi của script đặt bằng `git update-index --chmod=+x <file>`.
- Perf test: `cargo test -p polym-gateway --test perf_private -- --ignored --nocapture`.
- Skill `netbird-docs` tra cứu API NetBird.
- Khi test SMB trên Windows, lỗi `1219` là do còn phiên cũ. Chạy `net use \\100.89.253.110\<share> /delete /y` trước. `Get-SmbConnection` cần PowerShell Admin.

## 8. Bẫy đã gặp

- `tmpfile` gọi trong `$(...)` làm mất mảng dọn dẹp, nên dùng một `TMP_DIR` duy nhất.
- Hàm bash kết thúc bằng `[ -f x ] && …` trả mã khác 0 dưới `set -e`, nên dùng `if`.
- Hàm gọi trong `if install_file …` không còn chịu `set -e`. Lệnh ghi file bên trong phải tự `|| fail`.
- `tr </dev/urandom | head` dính SIGPIPE khi bật `pipefail`. Đọc input hữu hạn bằng `head -c 1024 /dev/urandom`.
- wiremock trả 404 khi không có mock nào khớp. Test PAT sai phải mount mock 401 với priority cao.
- Stub trong bats: so khớp đường dẫn phải chính xác, không dùng `grep -F` theo tiền tố.
- `stat` bị stub trong bats. Lấy inode bằng `ls -i`.
