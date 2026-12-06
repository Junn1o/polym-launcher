# Quickstart: kiểm chứng Polym Gateway end-to-end

Tài liệu này hướng dẫn chạy và kiểm tra, không chứa code. Chi tiết API xem `contracts/`, mô hình dữ liệu
xem `data-model.md`.

## 0. Chuẩn bị (admin, làm một lần)

1. Dashboard: tạo service user `polym-gateway` (role admin), tạo PAT.
2. Trên server, ghi PAT thẳng vào file, không dán vào chat:
   `sudo install -m 0640 -o root -g root /dev/stdin /etc/polym/pat`. Sau khi cài xong, đổi group sang
   `polym-gw`.
3. Tạo user test local `polym-e2e@…` (role user) bằng invite, và có một tài khoản Google test.

## 1. Build và test cục bộ

```bash
cargo test -p polym-toolcfg -p polym-gateway      # unit + contract (mock NetBird)
bats server/tests                                  # wrapper + install idempotent (cần docker)
shellcheck server/install.sh server/lib/*.sh server/sbin/polym-nb-passwd
```

Kỳ vọng: tất cả xanh. `password_reset.rs` phủ đủ ma trận role × idp × key × policy.

## 2. Lưu fixture thật (research R2)

```bash
sudo polym-admin list-pending --json   # chạy sau bước 3, hoặc dùng curl với PAT trên server
```

Lưu `GET /api/users` (đã ẩn email) vào `gateway/tests/fixtures/users-0.84.0.json`. Ghi giá trị `idp_id`
thật vào `docs/spikes.md`.

## 3. Cài lên server

```bash
sudo ./server/install.sh --dry-run    # xem trước các thay đổi
sudo ./server/install.sh
sudo ./server/install.sh              # chạy lần 2: mọi bước phải là [SKIP] (SC-004)
```

## 4. Kiểm chứng theo user story

| # | Lệnh / thao tác | Kỳ vọng |
|---|---|---|
| US2 | `curl -s https://vpn.junnio.online/polym/onboard/health` | `200 {"ok":true,…}` |
| US2 | `curl -s -o /dev/null -w '%{http_code}' https://vpn.junnio.online/api/users` | `401` (route NetBird còn nguyên) |
| US2 | Từ máy LAN ngoài VPN: `nc -zv 192.168.1.52 445`, `nc -zv 192.168.1.52 7000`, `nc -zv 172.30.0.1 8091` | đều bị từ chối hoặc timeout |
| US2 | Từ máy trong VPN: `net use T: \\<host>\polym-tool`, sau đó thử ghi vào `T:` | đọc được, ghi bị từ chối; ghi vào `polym-share` thì được |
| US2 | `ss -ltn \| grep ':445'` | có `0.0.0.0:445` (LAN bị nftables chặn, xem dòng `nc` ở trên) |
| US2 | Lấp đầy `share` bằng `fallocate` tới khi đĩa đầy, chạy `sudo /usr/local/sbin/polym-share-cleanup`, gọi health | Script chạy hết, exit 0; health `200`. Xoá file thử sau đó |
| US2 | `sudo reboot`, chờ 2 phút, gọi lại health | `200` (SC-008) |
| SC-005 | Từ máy trong VPN chạy `ping -t <peer khác>` trong suốt lúc `install.sh` chạy | Gián đoạn dài nhất ≤ 30 s |
| US2 | `curl …/polym/onboard/health` sau khi đổi IP `wt0` giả lập (sửa `private_listen` sai) | `vpn_ip: "mismatch"` |
| US1 | Đăng nhập Google bằng tài khoản test mới, rồi `curl …/polym/onboard/pending` | tài khoản xuất hiện đầu danh sách |
| US1 | `curl -X POST …/polym/onboard/approve -d '{"user_id":"…"}'`, gọi lại lần 2 | lần 1 `200`, lần 2 `409 NOT_PENDING` |
| US4 | Từ máy trong VPN: `curl http://100.89.253.110:7000/me` | đúng user của máy đó |
| US4 | `curl …:7000/smb-credential` | có `host`, `user`, `password` |
| US3 | `curl -X POST …:7000/recovery/enroll -d '{"device_id":"<uuid>"}'` bằng user test | nhận `recovery_key` |
| US3 | `curl -X POST …/polym/onboard/password/reset` với key đúng, sau đó với key sai | `200`, rồi `401 INVALID_KEY`; đăng nhập bằng mật khẩu mới được |
| US3 | Mở dashboard bằng user test trên trình duyệt, reset mật khẩu, rồi tải lại dashboard | Bị yêu cầu đăng nhập lại; mật khẩu cũ bị từ chối (FR-034) |
| US3 | Reset cho tài khoản admin hoặc Google | `403 ADMIN_RESET_FORBIDDEN` hoặc `403 NOT_LOCAL_USER` |
| US5 | `sudo polym-admin invite test2@… "Test 2"` | in link `…/invite?token=nbi_…` |
| US5 | `sudo polym-admin smb-rotate`, rồi `net use` lại bằng mật khẩu mới và mật khẩu cũ | mới được, cũ bị từ chối |
| US5 | `sudo polym-admin validate-tools` với file có lỗi ở dòng 12 | `dòng 12: …`, exit 1 |
| US6 | Hai máy `POST /presence {"receiving":true}`, máy thứ ba `GET /peers` | thấy cả hai với `receiving: true`. Sau 90 s không báo thì `false` |
| US7 | `PUT /peer-name {"name":"may-test"}`, sau đó đặt cùng tên từ máy khác | `200`; máy khác nhận `409 NAME_TAKEN`. SSH và expiration trên dashboard không đổi |
| US8 | Đặt `manifest.json` và gói vào `/disk/polym/release/launcher/`, gọi `curl -r 0-99 …:7000/release/<file>` | `206`, đúng 100 byte; `…/release/..%2Fetc%2Fpasswd` trả `400` |
| SC-007 | `cargo test -p polym-gateway --test perf_private -- --ignored` | p95 `/me`, `/peers` < 1 s |
| SC-009 | `journalctl -u polym-gateway \| grep -E '<mật khẩu test>\|<PAT>\|<key>'` | không có kết quả |

## 5. Rollback

```bash
sudo ./server/install.sh --rollback /var/backups/polym/<timestamp>
```

Kỳ vọng: Traefik, Samba, nftables, cron trở lại như trước. Dashboard NetBird vẫn hoạt động.
