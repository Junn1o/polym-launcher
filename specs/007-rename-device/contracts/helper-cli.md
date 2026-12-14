# Contract: `polym-helper.exe`

Binary Windows riêng, manifest `requireAdministrator`, cài cạnh `polym-launcher.exe`. Hiến chương II cho phép ba lệnh;
007 chỉ làm `rename-computer`.

## Gọi

```text
polym-helper.exe rename-computer <name>
```

- Launcher chạy bằng `ShellExecuteExW` verb `runas`, ẩn cửa sổ, chờ tiến trình kết thúc, đọc mã thoát.
- Không đọc stdin, không ghi file, không có output mà launcher dựa vào.
- Không tin tham số: kiểm lại `<name>` bằng `polym_names::check(Windows, name)` (bỏ điều kiện `Changed`).

## Mã thoát

| Mã | Ý nghĩa | Mã lỗi launcher |
|---|---|---|
| 0 | Đã đặt tên, có hiệu lực sau khởi động lại | — |
| 2 | Sai cú pháp: lệnh lạ, thiếu hoặc thừa tham số | `RENAME_FAILED` |
| 3 | Tên không hợp lệ theo quy tắc Windows | `RENAME_FAILED` |
| 4 | Máy đã gia nhập domain | `RENAME_DOMAIN_JOINED` |
| 1000 + n | `SetComputerNameExW` hoặc `NetGetJoinInformation` lỗi Win32 `n` | `RENAME_FAILED` (mã `n` vào gói admin) |

Lỗi trước khi helper chạy (do launcher thấy):

| Tình huống | Mã lỗi launcher |
|---|---|
| Không có `polym-helper.exe` cạnh launcher | `RENAME_HELPER_MISSING` |
| `ShellExecuteExW` → `ERROR_CANCELLED` (1223) | `RENAME_CANCELLED` |
| `ShellExecuteExW` lỗi khác | `RENAME_ELEVATION_BLOCKED` |

## Test

- Logic nằm ở `helper/src/lib.rs` với unit test cho phân tích tham số, kiểm tên và mã thoát (không gọi Win32).
  Bin `[[bin]] test = false`: harness test của bin mang manifest `requireAdministrator` sẽ đòi UAC (lỗi 740).
- Test `#[ignore]` thật chỉ chạy tay (đổi tên máy thật): không có trong CI.
