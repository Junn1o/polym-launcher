# Quickstart: kiểm tra launcher tự cập nhật

## 1. Tự động

```powershell
cargo test -p polym-core --test update_manifest --test update_decide --test update_verify --test update_worker
cargo clippy --workspace --all-targets -- -D warnings
npm --prefix launcher run check; npm --prefix launcher test
```

## 2. Chuẩn bị E2E (một lần)

- Sinh khoá thật: `npm --prefix launcher run tauri signer generate -- -w $HOME\.polym\updater.key` (đặt mật khẩu,
  sao lưu khoá ra chỗ an toàn ngoài máy). Khoá công khai vào `tauri.conf.json` và `UPDATE_PUBKEY`, commit.
- Bản "cũ": đặt workspace `version = 0.2.0`, build, cài bằng tay lên máy dev (bản 0.1.0 không có updater).
- Bản "mới": `version = 0.2.1` trên một commit tạm, chạy `scripts/release.ps1 -Version 0.2.1 -MinSupported 0.2.0
  -NotesFile <file> -DryRun` rồi chạy thật.
- Ghi lại `manifest.json` trước đó trên server (script tự giữ bản `manifest.<thời điểm>.json`).

## 3. Kịch bản

| # | Bước | Kết quả mong đợi | Spec |
|---|---|---|---|
| 1 | Mở 0.2.0 khi có 0.2.1 (min 0.2.0) | hộp thoại "Có bản mới 0.2.1" + ghi chú; `updates\0.2.1\` có gói đủ byte | US1 #1, FR-030 |
| 2 | "Để sau" | dùng bình thường; StatusBar "Có bản mới"; mở lại launcher thì hỏi lại | US1 #4 |
| 3 | "Cập nhật ngay" | không UAC; cửa sổ tiến trình NSIS nhỏ; launcher mở lại ở 0.2.1, "Đã cập nhật lên 0.2.1" một lần; < 2 phút | US1 #2–3, SC-003, SC-005 |
| 4 | Sau cập nhật | ổ P:/R:/T:, credential `100.89.253.110`, `settings.json`, lịch sử gửi file, khoá khôi phục còn nguyên | FR-036, R7 hook |
| 5 | Màn Tài khoản → "Kiểm tra cập nhật" | "Bạn đang dùng bản mới nhất (0.2.1)"; StatusBar có `v0.2.1` | US1 #6, FR-042 |
| 6 | Manifest `min_supported = 0.2.2`, `version = 0.2.2`; mở 0.2.1 | màn khoá; điều hướng biến mất; `invoke("tool_run")` trả `UPDATE_REQUIRED`; port 47800 đóng | US2 #1–2, SC-002 |
| 7 | Đang nhận file hoặc tool console đang chạy, bấm "Cập nhật" | hộp xác nhận liệt kê; "Huỷ" giữ nguyên; tool ẩn vẫn chạy sau cập nhật | US2 #5, FR-033 |
| 8 | Sửa 1 byte gói trên server (giữ manifest) | "Gói cập nhật không hợp lệ. Hãy báo admin"; `updates\` bị xoá; vẫn bản cũ | US3 #1, SC-004 |
| 9 | Ngắt VPN khi tải ~50% (`netbird down`, 30 s, `netbird up`) | tải tiếp từ phần đã có (log `from` > 0) | US3 #2 |
| 10 | Manifest JSON hỏng | không hiện gì, không khoá; log ghi lỗi manifest | US3 #3 |
| 11 | Để launcher chạy nền, phát hành bản mới, đặt `period` ngắn bằng biến môi trường test hoặc chờ 6 giờ | toast "Có bản mới" một lần, không popup | FR-012 |
| 12 | Huỷ bộ cài NSIS ngay khi cửa sổ tiến trình hiện (nếu kịp) | bản cũ vẫn mở được | FR-035, SC-006 |

Fedora (nếu có máy): manifest có `fedora.url`; hộp thoại/màn khoá có "Tải bản mới" mở trình duyệt tải RPM.

## 4. Đo

- Bộ cài NSIS (trước 008: 5,23 MiB; ngưỡng 15 MB), RAM `polym-launcher.exe` idle, WebView2.
- Thời gian từ "Cập nhật ngay" tới khi cửa sổ 0.2.1 hiện.
- Ghi vào `docs/spikes.md` mục "E2E của 008".

## 5. Khôi phục khi cập nhật làm hỏng máy

Cài tay `R:\launcher\Polym_<x>_x64-setup.exe` (bộ cài đầy đủ, không UAC). Dữ liệu ở `%LOCALAPPDATA%\Polym\` giữ nguyên.
