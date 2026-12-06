# Contract: `server/install.sh`

Cách gọi:

```bash
sudo ./server/install.sh [--dry-run] [--skip-traefik] [--skip-firewall] [--force-traefik]
                         [--cleanup-days N] [--inbox-days M] [--rollback <backup-dir>]
```

## Điều kiện tiên quyết (FR-057)

Script dừng với exit 2 kèm hướng dẫn nếu thiếu một trong các điều kiện:
- Chạy bằng root, trên Debian 12.
- Có `/etc/polym/pat` và PAT gọi `GET /api/users` thành công.
- `netbird status` trên host báo `Connected`, và `wt0` có IPv4.
- Container `netbird-server` chạy, và version (từ log) nằm trong danh sách đã kiểm chứng ở `docs/spikes.md`
  (hiện `0.84.0`).
- `/home/junnio/netbird/traefik-dynamic.yaml` tồn tại, và Traefik có entryPoint `websecure` cùng
  certResolver `letsencrypt`.
- Lấy được IP Traefik trên `netbird_netbird` bằng `docker inspect`. Nếu compose không đặt `ipv4_address`
  tĩnh thì chỉ cảnh báo, không dừng.

## Các bước (mỗi bước idempotent)

| # | Bước | Thay đổi |
|---|---|---|
| 1 | backup | Chép mọi file sắp sửa vào `/var/backups/polym/<timestamp>/` kèm `SHA256SUMS` và `rollback.sh` |
| 2 | users | Tạo system user `polym-gw`, group `polym`, user Samba `polym` (nologin). Mật khẩu Samba sinh lần đầu, **không đổi nếu đã có** |
| 3 | dirs | `/disk/polym/{share,release,tool}`, `share/_inbox`, `release/launcher`. Quyền: share `polym:polym 2775`; release và tool `root:polym-admins 2775` |
| 4 | gateway | Cài binary vào `/usr/local/bin/`, `/etc/polym/gateway.toml`: chưa có thì tạo; có rồi thì chỉ cập nhật `private_listen`, `server_wt0_ip`, `trusted_proxy` theo IP `wt0` và IP Traefik hiện tại, restart gateway khi đổi (research R20), `/var/lib/polym`, unit `polym-gateway.service` |
| 5 | wrapper | `/usr/local/sbin/polym-nb-passwd` (0755 root), `/etc/sudoers.d/polym` (0440, kiểm tra bằng `visudo -c`) |
| 6 | firewall | `/etc/nftables.d/polym.nft` và `polym-nft.service`. Kiểm tra `nft list table inet polym` |
| 7 | samba | `/etc/samba/polym.conf`, dòng `include`, khối marker trong `[global]`, drop-in smbd. Chạy `testparm -s`, restart smbd, rồi kiểm tra `ss -ltn` có `0.0.0.0:445`. Bước này chạy sau bước firewall |
| 8 | traefik | Ghép khối router/service giữa marker `# BEGIN polym`/`# END polym`, ghi đè tại chỗ. Khối hiện tại khác hash đã lưu (bị sửa tay) thì `[FAIL]` + diff, trừ khi có `--force-traefik`. Kiểm tra 3 URL (research R11); thất bại thì tự rollback bước này |
| 9 | cron | `/usr/local/sbin/polym-share-cleanup`, `/etc/default/polym-cleanup` (`CLEANUP_DAYS=7`, `INBOX_DAYS=30`), `/etc/cron.d/polym-share-cleanup` (hằng ngày 03:30). Theo research R19: file ngoài `_inbox` quá N ngày, file trong `_inbox/<user>/` quá M ngày; giữ `_inbox` và `_inbox/<user>/` |
| 10 | verify | Gọi `curl` tới health onboard qua `https://<domain>` (trực tiếp `ONBOARD_ADDR` khi `--skip-traefik`, vì host tự gọi IP bridge bị timeout) và private, kiểm tra Samba nghe `:445`, in tóm tắt |

## Đầu ra

- Mỗi bước in một trong `[OK]`, `[SKIP] đã đúng`, `[CHANGED]` hoặc `[FAIL] <lý do>`.
- Kết thúc in đường dẫn backup và lệnh `sudo ./server/install.sh --rollback /var/backups/polym/<ts>`.
- Exit code: `0` OK, `1` một bước thất bại (dừng ngay, in hướng dẫn rollback), `2` thiếu điều kiện tiên quyết.

## Không bao giờ làm

- Sửa `docker-compose.yml`, flush nftables, sửa share `[polym]` cũ, đổi mật khẩu Samba đã có (việc đó dành
  cho `smb-rotate`), hoặc in secret ra màn hình.
