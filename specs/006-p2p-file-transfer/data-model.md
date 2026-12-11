# Data model: Gửi file trực tiếp giữa các máy

## Danh bạ

- **PeerEntry** (từ `GET /peers`): `peer_id`, `peer_name`, `user_id`, `user_name`, `email`, `ip`, `receiving`.
- **UserEntry** (từ `GET /users`, mới): `user_id`, `name`, `email`.
- **DirectoryView**: `peers: PeerEntry[]`, `others: UserEntry[]` (user không có máy nào online, dùng cho hộp thư),
  `share_ready: bool`.
- Chữ cái đầu tính ở UI từ `user_name` (rỗng thì email).

## Cài đặt nhận (settings.json)

| Khoá | Kiểu | Mặc định |
|---|---|---|
| `receive_files` | bool | `false` |
| `receive_dir` | đường dẫn \| null | null = `Downloads\Polym` |
| `receive_invite_dismissed` | bool | `false` |

File cũ thiếu khoá thì dùng mặc định (như các khoá 004).

## Offer (bên nhận, trong bộ nhớ)

`offer_id`, `from: PeerEntry`, `files: {name, size, sha256}[]`, `total`, `deadline` (60 s), `resume_of`. Kết quả:
`Accepted(transfer_id) | Declined | TimedOut`. Tối đa 8 offer chờ.

## Transfer

Lưu `%LOCALAPPDATA%\Polym\transfers\<transfer_id>.json` khi chưa xong (R7).

| Trường | Ghi chú |
|---|---|
| `id` | UUID v4 |
| `direction` | `Send` \| `Receive` |
| `via` | `Direct` \| `Inbox` |
| `peer` | `peer_id`, tên máy, tên người (bên gửi trực tiếp và bên nhận); `user_id` với hộp thư |
| `files[]` | `name`, `size`, `sha256`; bên gửi thêm `path`, `modified`; mỗi file có `state`, `done_bytes`, `saved_as` |
| `root` | bên nhận: thư mục nhận gốc lúc chấp nhận |
| `state` | xem dưới |
| `error` | mã lỗi khi `Failed`/`Interrupted` |
| `updated_at` | lần hoạt động cuối, để dọn sau 24 giờ |

`done_bytes` của bên nhận lấy từ độ dài `.part`, không lưu.

### Trạng thái

```text
Send:    Preparing → WaitingAccept → Sending ⇄ Reconnecting → Done
                         │               │          │
                         ├→ Declined     ├→ Cancelled
                         ├→ TimedOut     └→ Interrupted ──"Gửi tiếp"──→ WaitingAccept
                         └→ Failed(code)        (quá 5 phút, hoặc launcher thoát)
Receive: Receiving ⇄ Waiting → Done | Cancelled | Interrupted
Inbox (gửi): Preparing → Copying → Done | Failed
```

- File trong lần truyền: `Pending → Transferring → Done | Failed(code)`. Một file `Failed` không dừng các file khác
  (FR-025). Lần truyền `Done` khi mọi file `Done`; có file lỗi thì `Done` kèm số file lỗi.
- `Cancelled`, `Declined`, `TimedOut`, `Done` không lưu file trạng thái, chỉ ghi lịch sử.
- Quá 24 giờ từ `updated_at` ở `Interrupted` → xoá file trạng thái và phần dở, ghi lịch sử `Interrupted`.

## TransfersView (gửi UI)

`supported`, `receiving`, `receive_dir`, `invite`, `offers: OfferView[]`, `active: TransferView[]` (cả đang chạy và
đã xong chưa đóng), `inbox: InboxView`. `TransferView` có tổng, từng file, `rate` (B/s, trung bình 5 s), `eta` (s).

## Hộp thư

- Thư mục: `<P:>\_inbox\<user_id>\<batch>\` + `polym-meta.json`.
- **Meta** (`version: 1`): `from: {user_id, name, email, peer_name}`, `sent_at` (RFC 3339), `files: {name, size,
  sha256}[]`. Ghi sau cùng; batch không có meta thì bị bỏ qua.
- **InboxView**: `by_sender: {name, files, bytes, batches: batch_id[]}[]`, `hidden` (đã "Bỏ qua" trong lần chạy
  này).
- Batch hết file sau khi lưu → xoá meta và thư mục batch. Không xoá `_inbox\<user_id>` (cron cần giữ, 001 FR-055).

## Lịch sử

`%LOCALAPPDATA%\Polym\transfers\history.json`, mới nhất trước, ≤ 500 mục và ≤ 90 ngày.

`HistoryEntry`: `id`, `direction`, `via`, `peer_name` (người kia), `files: {name, size, saved_as?}[]`, `total`,
`at`, `status` (`Done | Declined | TimedOut | Interrupted | Failed | Cancelled | Inbox`), `error?`, `folder?`.

## Tên file và thư mục (R6)

- `safe_name` cho tên file và tên thư mục người gửi.
- Đường cuối: `<root>\<safe_name(sender)>\<unique(safe_name(file))>`.
- Phần dở: `<root>\.polym-incoming\<transfer_id>\<index>.part`.
