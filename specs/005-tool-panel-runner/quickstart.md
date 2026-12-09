# Quickstart: kiểm tra 005 trên máy thật

Server thật chỉ đọc với Claude; mọi file trên `/disk/polym/tool/` do admin (người dùng) chép lên. Kiểu dữ liệu và
câu chữ: [data-model.md](./data-model.md), [contracts/](./contracts/).

## 1. Chuẩn bị

1. Kiểm cục bộ: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
   `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`.
2. Build: `npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`. Ghi cỡ bộ cài
   (≤ 15 MB).
3. Admin chuẩn bị trên ổ tool (`/disk/polym/tool/`):
   - `_runtime/python-3.12/` bản embeddable, `._pth` có `Lib\site-packages`, vendor `requests` và `Pillow`, rồi
     `python -m compileall` trên server.
   - `demo/hello.py` (in `POLYM_SHARE`, `POLYM_USER`, `sys.argv`, `os.getcwd()`, đọc `data.txt` cùng thư mục).
   - `demo/fail.py` (in ra stderr rồi `sys.exit(3)`), `demo/spam.py` (in 50.000 dòng, mỗi dòng có số thứ tự),
     `demo/child.bat` (mở `ping -t 127.0.0.1` rồi chờ), `demo/s5.py` (import `requests`, `PIL`, in thời gian).
   - Một exe nhỏ bất kỳ (ví dụ bản build của công cụ nội bộ) ở `demo/app/`.
   - `launcher.toml` có hai nhóm, công cụ cho từng file trên, một công cụ `platforms = ["linux"]`, `home_pinned`,
     `announcement`, `accent`.
4. `polym-admin validate-tools /disk/polym/tool/launcher.toml` trả OK.

## 2. Chạy công cụ (US1)

| Bước | Kỳ vọng |
|---|---|
| Máy không có Python (`where python` không ra gì), bấm `hello` | Chạy; log in đúng `P:\`, email, tham số theo thứ tự, cwd `T:\demo` |
| Bấm công cụ exe | Mở, cwd `T:\demo\app` |
| Bấm `child.bat` (console) | Tab log mở, cwd là `T:\demo`, không phải `\\…` |
| Thẻ khi đang chạy | Có biểu tượng xoay; bấm lại → hỏi "Chạy thêm một lần nữa?" |
| `T:\demo\__pycache__` sau khi chạy | Không có thư mục mới, không có lỗi ghi |
| Công cụ `platforms = ["linux"]` | Không hiện |

## 3. Log và Dừng (US3)

| Bước | Kỳ vọng |
|---|---|
| `child.bat`, bấm "Dừng" | Trong ≤ 5 s cả `cmd.exe` và `ping.exe` biến mất (Task Manager); tab ghi "Đã dừng" |
| `spam.py` | Launcher không đơ; tab giữ 10.000 dòng cuối (dòng đầu tiên là 40.001) |
| `fail.py` có log | Stderr màu khác; kết thúc "Kết thúc với lỗi (mã 3)"; "Copy log" chép đủ; có "Thử lại" (mở tab mới) và "Copy thông tin gửi admin" |
| `fail.py` ẩn, cửa sổ đang mở | Thông báo "… gặp lỗi"; "Thử lại" chạy lại; "Xem chi tiết" có dòng stderr; "Copy thông tin gửi admin" có `Công cụ: … — Mã thoát: 3` |
| `fail.py` ẩn, cửa sổ đã đóng xuống khay | Toast Windows "… gặp lỗi". Bấm toast: ghi lại có mở launcher không (R9). Mở từ khay: lỗi hiện ngay |
| Đóng cửa sổ khi `child.bat` chạy, mở lại | Tab log vẫn còn, log tiếp tục |
| "Thoát" ở khay khi một công cụ ẩn đang chạy | Công cụ vẫn chạy |
| Log launcher | Mỗi lần chạy có dòng bắt đầu và kết thúc, mã thoát, `stopped_by_user` |

## 4. Cấu hình (US2, US5)

| Bước | Kỳ vọng |
|---|---|
| Đổi `title`, `accent`, thêm công cụ, bấm "Làm mới" | Tiêu đề cửa sổ, màu, thẻ mới hiện ngay |
| Đổi lại, không bấm gì | Áp dụng trong ≤ 5 phút |
| `announcement = ""` | Khung thông báo ẩn |
| `approve_pending = false`, "Làm mới" | Mục Duyệt TK ẩn |
| Gây lỗi cú pháp dòng 12, "Làm mới" | Thẻ cũ còn và chạy được; dải vàng "(dòng 12)" có "Làm mới" và "Copy thông tin gửi admin" (gói có dòng lỗi) |
| Thoát hẳn rồi mở lại launcher khi file vẫn lỗi | Vẫn hiện bộ cũ (cache) và dải vàng |
| `schema = 2` | Dải vàng "phiên bản cấu hình không được hỗ trợ" |
| Thêm trường lạ `foo = 1` | Không lỗi |
| Sửa lại đúng | Dải vàng biến mất |
| Xoá `%LOCALAPPDATA%\Polym\tools\`, file lỗi, mở launcher | "Chưa có công cụ nào. Hãy báo admin" và dải vàng |
| Icon `lucide:trash-2`, icon ảnh png/svg, icon trỏ file không có | Icon đúng; file không có thì icon mặc định theo kiểu |

## 5. Ổ chưa sẵn sàng

| Bước | Kỳ vọng |
|---|---|
| `netbird down`, mở "Công cụ" | Thẻ mờ, "Ổ công cụ chưa sẵn sàng", bấm không chạy; launcher không đơ |
| `netbird up` | Thẻ sáng lại sau khi ổ `Connected` |

## 6. Tìm kiếm (US4)

Với ≥ 20 công cụ: gõ "resize", "anh", "ẢNH", tên nhóm, chuỗi không khớp, rồi xoá ô. Kết quả theo spec US4.

## 7. S5: tốc độ Python từ ổ mạng (SC-005)

1. Kiểm kết nối tới server: `netbird status -d`, tìm peer server, ghi `Connection type: P2P` hay `Relayed`.
2. Chạy `s5.py` (console) 5 lần, ghi thời gian từ lúc bấm đến dòng đầu tiên trong tab log. Lần đầu sau khi gắn
   ổ ghi riêng (cache SMB nguội).
3. Ép relay: theo `docs/spikes.md` mục S5 (chặn UDP trực tiếp tới peer server hoặc dùng mạng khác), lặp bước 2.
4. Kỳ vọng: P2P < 5 s, relay < 15 s. Ghi số đo vào `docs/spikes.md` mục S5 và mục "E2E của 005". Không đạt thì ghi
   rõ và đề xuất feature sau (chép về máy hoặc cache).

## 8. Số đo

- Cỡ bộ cài NSIS (so với 4,19 MiB của 004; chênh do chunk icon Lucide và plugin notification).
- RAM `polym-launcher.exe` (private working set) sau 2 phút ở màn Công cụ, và sau khi chạy `spam.py`; cổng 80 MB.
- RAM WebView2 (tổng private bytes của `msedgewebview2.exe`) ở cùng hai thời điểm; ghi lại, không chặn (hiến chương I).
  Đoạn PowerShell đo ở `specs/002-register-and-approve/quickstart.md` mục 4.
