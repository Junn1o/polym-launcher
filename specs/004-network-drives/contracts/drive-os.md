# Contract: `DriveOs` và client `smb_credential`

## Gateway: `Private::smb_credential`

Thêm vào trait `Private` (`crates/polym-core/src/private.rs`):

```rust
async fn smb_credential(&self) -> Result<SmbCredential, LauncherError>;
```

- `GET {private_base}/smb-credential`, timeout 10 s như các lệnh khác. Wire:
  `specs/001-polym-gateway-server/contracts/private-api.md`.
- `ip` không parse được thành IPv4, hoặc thiếu trường → `SERVER_ERROR`.
- Lỗi mạng và mã lỗi gateway đi qua `send`/`error_from` có sẵn (log đã dùng `without_url()`).
- `password` deserialize thẳng vào `Secret`.

## `DriveOs` (trait trong `crates/polym-core/src/drives/`)

Đồng bộ (bản Windows gọi Win32 chặn), core gọi qua `spawn_blocking`. Mọi lỗi trả mã Win32 thô (`u32`); core
dịch theo research R8.

| Hàm | Ý nghĩa |
|---|---|
| `is_elevated() -> bool` | token tiến trình elevated (R9) |
| `letter_state(letter) -> LetterState` | `Free` / `Local` / `Network { remote, available }` (R6) |
| `free_letters() -> Vec<char>` | `D`–`Z` không phải ổ cục bộ, không có `HKCU\Network\<ký tự>` |
| `map(letter, unc, password: Option<&Secret>) -> Result<(), u32>` | user `polym`, bền vững; `None` = dùng credential đã lưu |
| `unmap(letter) -> Result<(), u32>` | không ép, xoá khỏi profile |
| `unmap_server(ip) -> Result<(), u32>` | gỡ (không ép) mọi kết nối tới `\\<ip>\…` (nút "Gỡ kết nối cũ") |
| `save_credential(ip, user, password) -> Result<(), u32>` | domain credential target `<ip>` |
| `delete_credential(ip) -> Result<(), u32>` | không có thì coi là thành công |
| `set_zone(ip) -> Result<(), u32>` / `clear_zone()` | khoá `ZoneMap\Ranges\Polym` (R4) |
| `set_label(ip, share, label)` / `clear_label(ip, share)` | `MountPoints2` (R5); lỗi chỉ log |
| `open(letter)` | mở Explorer tại `L:\` (dùng `tauri-plugin-opener` có sẵn ở `src-tauri`) |

`FakeDriveOs` (`crates/polym-core/tests/support/`) giữ bảng ký tự trong bộ nhớ, cho cấu hình mã lỗi trả về
theo từng lần gọi và ghi lại thứ tự lời gọi để test khẳng định "không gỡ ổ không phải của launcher".

## `DriveConfig` (trait trong `crates/polym-core/src/drives/`)

Đọc/ghi `DriveSettings` ([data-model.md](../data-model.md)): `letters() -> Letters`, `set_letter(kind, letter)`,
`server_ip() -> Option<Ipv4Addr>`, `set_server_ip(ip)`. Bản thật ở `launcher/src-tauri/src/settings.rs`; lỗi ghi
chỉ log. `FakeConfig` trong `tests/support/`.

## `drives::Worker` và `DrivesHandle`

- `drives::spawn(deps, snapshot_rx) -> (DrivesHandle, watch::Receiver<DrivesSnapshot>)`.
- `DrivesHandle`: `reconnect(kind?)` (`None` = tất cả), `change_letter(kind, letter)`, `clear_conflict()`,
  `open(kind)`. Lệnh khi đang `busy` được xếp hàng, không chạy song song.
- `cleanup(os, settings)`: hàm đồng bộ cho `--cleanup-drives` (R10).
