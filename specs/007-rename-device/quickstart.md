# Quickstart: kiểm tra 007 Đổi tên máy

## 1. Tự động

```powershell
npm --prefix launcher run helper          # build polym-helper, chép vào src-tauri/binaries/
cargo test -p polym-names -p polym-core   # bảng quy tắc tên, rename_network/rename_host với fake, client wiremock
cargo test -p polym-helper                # phân tích tham số, mã thoát
npm --prefix launcher test                # câu chữ lỗi, gợi ý
npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher
```

Kỳ vọng: test xanh; bộ cài ≤ 15 MB và có `polym-helper.exe` trong thư mục cài
(`%LOCALAPPDATA%\Polym\`). Ghi kích thước bộ cài và helper.

## 2. Chuẩn bị E2E

- Máy dev Windows có quyền admin cục bộ, launcher bản release đã cài, đang Connected.
- Một máy/profile NetBird thứ hai để xem danh bạ (profile `test`, xem `docs/handoff.md` mục 6), hoặc xem dashboard
  NetBird.
- Ghi lại tên Windows và tên trong mạng ban đầu để trả lại sau khi test.

## 3. Kịch bản

| # | Bước | Kết quả mong đợi |
|---|---|---|
| 1 | Mở "Đổi tên" | Hai thẻ; tên trong mạng khớp dashboard; tên Windows khớp `hostname` |
| 2 | Tên trong mạng: gõ `may-test-007`, Lưu | Không UAC; "Đã đổi tên trong mạng"; dashboard đổi ngay; thanh trạng thái đổi trong 10 s (R2, ghi số giây thật); máy thứ hai thấy tên mới trong danh bạ ≤ 1 phút (SC-001) |
| 3 | Gõ `Máy của An` | Điều kiện ký tự đỏ, gợi ý `may-cua-an`, "Dùng tên này" điền vào ô |
| 4 | Gõ tên của peer khác (đổi hoa thường), Lưu | "Tên này đã có máy khác dùng…", tên giữ nguyên |
| 5 | `netbird down`, mở lại thẻ | Thẻ mạng mờ kèm lý do. `netbird up` lại |
| 6 | Tên Windows: gõ 16 ký tự; `12345`; `-ab` | Nút khoá, điều kiện tương ứng đỏ |
| 7 | Tên Windows `KETOAN-TEST`, đồng ý UAC, "Để sau" | Đúng một hộp UAC (tên "polym-helper"); thẻ mạng thành `ketoan-test`; thẻ Windows hiện "Đang chờ khởi động lại…" |
| 8 | Thoát hẳn launcher, mở lại | Vẫn hiện tên đang chờ |
| 9 | Khởi động lại máy, mở launcher | Windows tên `KETOAN-TEST`, không còn dòng chờ; ghi tên peer thật trên dashboard vào `docs/spikes.md` (R8: NetBird có tự đổi tên theo hostname không) |
| 10 | Đổi tên Windows, bấm "Không" ở UAC | "Chưa đổi tên máy vì không được cấp quyền quản trị"; `NV Hostname` không đổi; tên trong mạng không đổi |
| 11 | Đổi tên Windows thành tên trong mạng của peer khác (chữ hoa) | Tên Windows đổi; dải "Chưa đồng bộ được tên trong mạng" + "Thử lại" |
| 12 | "Khởi động lại ngay" | Hộp xác nhận thứ hai; "Huỷ" không khởi động lại; "Khởi động lại" khởi động lại máy |
| 13 | `launcher.toml`: `[features] rename_desktop = false`, Làm mới | Mục "Đổi tên" biến mất |
| 14 | Đổi tên lỗi bất kỳ, "Copy thông tin gửi admin" | Gói có dòng rename (loại, tên, mã lỗi, mã Win32 nếu có) |
| 15 | Log launcher | Mỗi lần đổi có một dòng `rename kind=… old=… new=… result=…` |
| 16 | Fedora (nếu có máy): đổi tên máy | Hộp polkit; hostname đổi ngay; tên trong mạng đồng bộ; huỷ polkit thì không đổi gì |

Máy domain (FR-018): không có máy domain để thử; chỉ kiểm bằng test với fake `domain_joined = true`.

## 4. Đo

- RAM `polym-launcher.exe` idle (đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4) ≤ 80 MB.
- Kích thước bộ cài trước/sau.

## 5. Dọn

Đổi tên Windows và tên trong mạng về giá trị ban đầu, khởi động lại. Ghi kết quả vào `docs/spikes.md` mục
"E2E của 007".
