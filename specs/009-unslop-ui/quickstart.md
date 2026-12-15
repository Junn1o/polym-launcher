# Quickstart: kiểm 009-unslop-ui

`<skill>` = `C:\Users\nphan\.claude\skills\unslop-anything`. Thứ tự bước theo
[contracts/review-protocol.md](contracts/review-protocol.md).

## 1. Chuẩn bị

1. Thoát Polym đã cài ("Thoát" trên khay, hoặc `Stop-Process -Name polym-launcher`).
2. `npm --prefix launcher run helper`.
3. Chạy nền: `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"; npm --prefix launcher run tauri dev`.
4. Trong scratchpad: `npm i playwright-core`; script nối `connectOverCDP("http://127.0.0.1:9222")`.

## 2. Kịch bản

| # | Bước | Kết quả mong đợi |
|---|---|---|
| 1 | Chạy detector trước khi sửa: `node <skill>/scripts/detect.js launcher/src --json` | `exit 2`, 4 phát hiện như research R8 |
| 2 | Lập chart | `.unslop-anything/chart.md` đủ mục của data-model, dưới một trang |
| 3 | Review phạm vi `first-run-home` | Visit có 7 màn, điểm /24, `file:line` mỗi phát hiện, mục Not checked |
| 4 | Dựng từng màn theo [contracts/screen-states.md](contracts/screen-states.md) | Màn đúng trạng thái hiện; nếu emit không được thì ghi fallback |
| 5 | `node <skill>/scripts/record.js <file phạm vi>` | `.unslop-anything/wiring.json` có mục |
| 6 | Sau mỗi lượt sửa: test, check, detector, `record.js --check` | Bảng "Kết quả mỗi lượt sửa" của contract đạt |
| 7 | Tab qua từng màn đã sửa ở 960 và 800 px | Mọi điểm dừng có focus thấy được, theo thứ tự đọc; Esc đóng hộp thoại |
| 8 | Zoom 200% (`Ctrl` `+`) từng màn | Không chữ hay nút bị cắt hoặc chồng |
| 9 | Giao diện tối (Windows Settings → Colors → Dark) | Tương phản chữ ≥ 4.5:1, chữ lớn và icon ≥ 3:1; probe `dom-probe.js` không báo contrast |
| 10 | Follow-up `first-run-home` | Visit mới có 6 dòng `<chiều> <trước> -> <sau>`, tổng tăng ≥ 4, không chiều nào giảm; có Rewritten |
| 11 | Đo RAM (đoạn PowerShell ở `specs/002-register-and-approve/quickstart.md` mục 4) và build bộ cài | Launcher ≤ 80 MB, bộ cài ≤ 15 MB; ghi số WebView2 |

## 3. Dọn sau khi kiểm

Đóng bản dev bằng "Thoát" trên khay. Cổng 9222 chỉ mở khi bản dev chạy với biến môi trường trên; không đặt biến
này cố định.
