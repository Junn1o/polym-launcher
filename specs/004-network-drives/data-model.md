# Data Model: Ổ mạng tự động

## DriveKind

`share` | `release` | `tool`. Bảng cố định:

| Kind | Share trên máy chủ | Ký tự mặc định | Quyền | Nhãn |
|---|---|---|---|---|
| `share` | `polym-share` | `P` | đọc và ghi | Polym Share |
| `release` | `polym-release` | `R` | chỉ đọc | Polym Release |
| `tool` | `polym-tool` | `T` | chỉ đọc | Polym Tool |

## SmbCredential (từ `GET /smb-credential`)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `host` | String | chỉ hiển thị và chẩn đoán |
| `ip` | Ipv4Addr | dùng cho đường UNC, target credential, vùng Intranet; parse lỗi → `SERVER_ERROR` |
| `user` | String | `polym` |
| `password` | `Secret` | không `Debug`/`Serialize` ra log; không lưu file |

## DriveSettings (thêm vào `settings.json`)

Trong spec gọi là "Cấu hình ký tự ổ" (Key Entities), cộng thêm `server_ip`.

```json
{ "drives": { "letters": { "share": "P", "release": "R", "tool": "T" }, "server_ip": "100.89.253.110" } }
```

- `letters`: chữ `D`–`Z`, ba chữ khác nhau. Giá trị hỏng hoặc trùng → dùng mặc định cho loại bị hỏng.
- `server_ip`: IP lần gắn gần nhất; dùng để nhận ra ổ do launcher gắn (`\\<server_ip>\polym-*`), phát hiện IP
  đổi, và dọn khi gỡ cài đặt. Trống khi chưa gắn lần nào.

## LetterState (đọc từ Windows, đầu vào của reconcile)

- `Free` — ký tự không dùng.
- `Local` — ổ đĩa, USB, CD (không phải ổ mạng).
- `Network { remote: String, available: bool }` — ổ mạng; `available = false` khi Windows nhớ nhưng đang ngắt
  hoặc thử truy cập gốc ổ thất bại/quá 5 s.

## DriveStatus (từng ổ, gửi cho UI)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `kind` | DriveKind | |
| `letter` | char | ký tự đã cấu hình |
| `state` | `connected` \| `connecting` \| `waiting` \| `error` | `waiting` = "Chờ kết nối mạng" |
| `error` | `{ code, win32: u32? }`? | chỉ khi `state = error` |

Chuyển trạng thái:

```text
waiting --(NetBird Connected)--> connecting --(gắn được / đã đúng)--> connected
connecting --(lỗi sau khi hết thử lại)--> error
connected | error --(NetBird rời Connected)--> waiting
error | connected --(Kết nối lại / Đổi ký tự)--> connecting
```

## DrivesSnapshot

`{ drives: [DriveStatus; 3], server: { host, ip }?, busy: bool }`. `null` trên Fedora (UI ẩn mọi phần ổ).

## Action (đầu ra của reconcile, thực thi qua `DriveOs`)

`Keep(kind)` | `Map(kind)` | `Remap(kind)` (gỡ không ép rồi gắn) | `Taken(kind)` (báo `DRIVE_LETTER_TAKEN`).

## Mã lỗi mới (`LauncherError`)

`SMB_UNREACHABLE`, `SMB_AUTH`, `DRIVE_LETTER_TAKEN`, `SMB_CONFLICT`, `DRIVE_IN_USE`, `SMB_DENIED`,
`SMB_SECURITY`, `SMB_OTHER`, `DRIVE_ELEVATED`. Bảng ánh xạ từ mã Win32: [research.md](./research.md) R8.

## Những gì launcher sở hữu trên Windows (để dọn, FR-018)

- `HKCU\Network\<ký tự>` cho ba ký tự đã cấu hình, chỉ khi trỏ tới `\\<server_ip>\polym-*`.
- Credential domain target `<server_ip>`.
- `HKCU\…\Internet Settings\ZoneMap\Ranges\Polym`.
- `HKCU\…\Explorer\MountPoints2\##<server_ip>#polym-{share,release,tool}`.
