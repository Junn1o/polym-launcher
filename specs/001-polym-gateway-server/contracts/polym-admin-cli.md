# Contract: `polym-admin` CLI

- Chạy trên server bằng `sudo polym-admin <lệnh>`. CLI đọc `/etc/polym/gateway.toml`, PAT và DB.
- Exit code: `0` thành công, `1` lỗi nghiệp vụ hoặc kiểm tra, `2` sai tham số, `3` lỗi upstream (NetBird,
  Samba).
- Output mặc định là văn bản cho người đọc. Thêm `--json` thì in JSON một dòng.

| Lệnh | Tham số | Hành vi | Output |
|---|---|---|---|
| `invite <email> <tên>` | `--days N` (mặc định 3), `--group <id>`… | Gọi `POST /api/users/invites` với `{email, name, role:"user", auto_groups, expires_in: N*86400}` | `Link: https://vpn.junnio.online/invite?token=<invite_token>` và `Hết hạn: <invite_expires_at>` |
| `list-pending` | | Giống `GET /polym/onboard/pending` | Bảng: thời gian, idp, email, tên, id |
| `revoke-recovery <email>` | | Xoá mọi recovery key của email (không phân biệt hoa thường) | `Đã thu hồi N khoá` (N có thể bằng 0; exit 0) |
| `smb-rotate` | | Đổi mật khẩu Samba `polym` theo research R8 | `Đã đổi mật khẩu Samba.` Không in mật khẩu |
| `validate-tools` | `[path]` (mặc định `tool_config`) | Gọi `polym_toolcfg::validate` | `Hợp lệ: N công cụ, M nhóm` (exit 0) hoặc từng lỗi `dòng L: <mô tả>` (exit 1) |

Tất cả lệnh ghi audit, trừ `list-pending` và `validate-tools`. Lệnh nào mở DB thì trước khi thoát trả quyền
`gateway.db*` về `polym-gw` (research R17).
