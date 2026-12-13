# Data model: Launcher tự cập nhật

Mọi kiểu nằm trong `polym-core::update` trừ khi ghi khác. Kiểu gửi qua IPC có `Serialize` (snake_case).

## Manifest

File `manifest.json` trong thư mục release ([contracts/update-manifest.md](./contracts/update-manifest.md)).

| Trường | Kiểu | Bắt buộc | Ghi chú |
|---|---|---|---|
| `version` | semver | có | bản mới nhất; chấp nhận tiền tố `v` |
| `min_supported` | semver | có | dưới mức này là bắt buộc |
| `notes` | string | không | văn bản thuần, có xuống dòng; rỗng/thiếu → "Không có ghi chú" |
| `pub_date` | RFC 3339 | không | chỉ ghi log |
| `platforms["windows-x86_64"]` | `{ url, signature }` | không | thiếu → Windows `NoPackage` |
| `fedora` | `{ url }` | không | thiếu → Fedora `NoPackage` |

Quy tắc: `url` là URL `http(s)` tuyệt đối; tên file (phần cuối) qua `valid_file_name` của gateway; `signature` là
base64 không rỗng. Sai bất kỳ trường bắt buộc nào → `ManifestError`, cả manifest bị bỏ qua.

## Target

`Windows` | `Fedora`. Chọn lúc build theo `cfg(target_os)`.

## Decision (kết quả hàm `decide`)

| Biến thể | Khi | Hành vi |
|---|---|---|
| `UpToDate` | `version <= current` | không hiện gì |
| `Optional { version, notes, package }` | `current < version`, `current >= min_supported` | hộp thoại khi mở/bấm kiểm; toast + dấu khi kiểm định kỳ |
| `Required { version, notes, package }` | `current < version`, `current < min_supported` | màn khoá |
| `NoPackage` | thiếu gói cho target | log |

`package`: Windows `{ url, signature, file_name }`; Fedora `{ url }`.

## UpdateView (gửi lên UI, sự kiện `update-changed`)

| Trường | Kiểu | Ghi chú |
|---|---|---|
| `current` | string | bản đang chạy |
| `phase` | `idle` \| `checking` \| `up_to_date` \| `available` \| `downloading` \| `ready` \| `installing` \| `error` | |
| `available` | `{ version, notes, required: bool }` \| null | còn giữ khi đang tải/lỗi |
| `prompt` | bool | true khi bản mới được thấy lúc mở hoặc khi bấm kiểm; false khi chỉ lần kiểm định kỳ thấy (toast, không hộp thoại) |
| `progress` | `{ received, total }` \| null | khi `downloading` |
| `error` | `LauncherError` \| null | khi `error` |
| `disk_needed` | số byte \| null | khi `UPDATE_DISK_FULL`: kích thước gói + 50 MiB |
| `fedora_url` | string \| null | chỉ Fedora |
| `just_updated` | string \| null | "Đã cập nhật lên X", một lần |
| `checked_at` | RFC 3339 \| null | lần kiểm thành công gần nhất |

Chuyển trạng thái:

```text
idle → checking → up_to_date | available | error(silent khi tự động)
available → downloading → ready            (Windows, tự động)
downloading → error(UPDATE_DOWNLOAD | UPDATE_DISK_FULL | UPDATE_SIGNATURE)
ready → installing → (app thoát)            (người dùng bấm)
installing → error(UPDATE_INSTALL)          (plugin trả lỗi trước khi thoát)
```

Lỗi của lần kiểm tự động không đổi `phase` sang `error` nếu trước đó đã có `available`/`ready`; chỉ log.

## Gói đã tải (trên đĩa)

`%LOCALAPPDATA%\Polym\updates\<version>\<file_name>.part` khi đang tải, bỏ `.part` khi đủ byte. File không có `.part`
chỉ được coi là `ready` sau khi `verify` đạt trong phiên hiện tại. Chỉ một thư mục phiên bản tồn tại.

## settings.json (thêm 1 khoá)

| Khoá | Kiểu | Ghi chú |
|---|---|---|
| `updated_from` | string \| null | ghi ngay trước `install`; lúc khởi động so với bản đang chạy để hiện "Đã cập nhật lên X" một lần, rồi xoá |

## Mã lỗi mới (`LauncherError`)

| Mã | Câu cho người dùng | Hiện khi |
|---|---|---|
| `UPDATE_DOWNLOAD` | Không tải được bản cập nhật. Kiểm tra kết nối rồi thử lại. | người dùng đang chờ hoặc bắt buộc |
| `UPDATE_DISK_FULL` | Không đủ chỗ trống để tải bản cập nhật (cần {n}). | `{n}` lấy từ `UpdateView.disk_needed` (mã lỗi không mang dữ liệu) |
| `UPDATE_SIGNATURE` | Gói cập nhật không hợp lệ. Hãy báo admin. | |
| `UPDATE_INSTALL` | Không cài được bản cập nhật. | |
| `UPDATE_REQUIRED` | Cần cập nhật để tiếp tục sử dụng. | lệnh bị chặn khi khoá |

Lỗi manifest và `NoPackage` chỉ ghi log, không có mã cho UI.
