# Contract: NetBird API mà gateway gọi (upstream)

- Nguồn: `/netbird-docs` (`ipa/resources/users.mdx`, `peers.mdx`) và `docs/spikes.md`.
- Server: NetBird 0.84.0.
- Header: `Authorization: Token <PAT>`, `Accept: application/json`. Timeout 10 s.

| Gọi | Dùng cho | Ghi chú |
|---|---|---|
| `GET /api/users` | pending, identity, reset, list-pending | Có `pending_approval`, `is_blocked`, `idp_id`, `role`, `last_login`. **Không có `created_at`** (R3) |
| `POST /api/users/{userId}/approve` | approve | |
| `GET /api/peers` | identity, `/peers`, smb host | Có `ip`, `user_id`, `dns_label`, `connected` |
| `GET /api/peers/{peerId}` | đổi tên (đọc cờ hiện tại) | |
| `PUT /api/peers/{peerId}` | đổi tên | Body bắt buộc: `name`, `ssh_enabled`, `login_expiration_enabled`, `inactivity_expiration_enabled`; giữ `approval_required` (R4) |
| `POST /api/users/invites` | `polym-admin invite` | Body bắt buộc: `email`, `name`, `role`, `auto_groups`; tuỳ chọn `expires_in` (giây). Response có `invite_token`, `invite_expires_at` |

Admin CLI trong container, gọi qua wrapper (spike S4):

```bash
printf '%s\n' "$PW" | docker exec -i netbird-server /go/bin/netbird-server \
  --config /etc/netbird/config.yaml admin user change-password --email "$EMAIL" --password-file -
```

## Chưa xác minh (phải lưu fixture thật trước khi code dựa vào)

- Giá trị `idp_id` cho user local và user Google (R2).
- Hình dạng lỗi khi PAT sai hoặc hết hạn (dự kiến 401 `{"message","code"}`).
