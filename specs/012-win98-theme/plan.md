# Implementation Plan: Giao diện cổ điển kiểu Windows 98

**Branch**: `012-win98-theme` | **Date**: 2026-12-19 | **Spec**: [spec.md](spec.md)
**Input**: Feature specification from `specs/012-win98-theme/spec.md`

## Summary

Thêm kiểu giao diện thứ ba "Cổ điển" (phong cách máy tính cuối thập niên 90) vào hạ tầng Appearance của 011, và bỏ
khung cửa sổ hệ điều hành ở cả ba kiểu: thanh trạng thái thành thanh tiêu đề tự vẽ (phương án C, giữ đường về B qua bảng
`FRAME` theo kiểu). Ở Cổ điển: CSS riêng có tiền tố `:root[data-look="classic"]` cho mọi thành phần sẵn có; bố cục
riêng gồm thanh tác vụ dưới đáy + menu chính "Polym" thay rail trái, thanh menu chữ dưới thanh tiêu đề; font điểm ảnh
giấy phép mở đủ dấu tiếng Việt; icon tự vẽ. Không đổi chức năng, dữ liệu, mã lỗi của 002–011. Kiểm UI qua MCP
chrome-devtools trên CDP 9222.

## Technical Context

**Language/Version**: Rust 2024 (workspace), TypeScript 5.9, Svelte 5.60
**Primary Dependencies**: Tauri 2 (`@tauri-apps/api` 2.13, cửa sổ `decorations: false`), Vite 8, vendor `liquid-glass`
(011, không sửa); không thêm dependency runtime mới. Công cụ dev: `fonttools` (cắt font, chạy một lần, không vào bộ cài)
**Storage**: `settings.json` per-user (`appearance.mode` thêm `"classic"`), đọc `lenient`
**Testing**: vitest (`lib/appearance.test.ts`, thêm case classic + bảng `FRAME`), `cargo test -p polym-launcher`
(serde `Mode::Classic`, `apply_effects`), svelte-check, probe tương phản `contrast.mjs` qua CDP, quickstart thủ công
qua MCP chrome-devtools
**Target Platform**: Windows 10/11 (ưu tiên), Fedora (tương đương; mép đổi cỡ dự phòng)
**Project Type**: desktop app (Tauri + Svelte), chỉ phần `launcher/`
**Performance Goals**: đổi kiểu < 1 s (SC-005); đứng yên 10 s không vẽ lại ngoài đồng hồ (SC-007)
**Constraints**: bộ cài ≤ 15 MB và tăng ≤ 0,5 MB so với 0.2.5; RAM idle ≤ 80 MB; WebView ở Cổ điển ≤ Phẳng + 10 %;
font + icon ≤ 170 KB
**Scale/Scope**: 17 màn + 16 component hiện có được phủ CSS; ~5 component mới; 1 enum Rust; 1 file cấu hình quyền

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá |
|---|---|
| I. Nhẹ | Không dependency runtime mới. Font cắt + icon SVG ≤ 170 KB. Đo bộ cài và RAM (T040) trước merge. **Đạt** |
| II. Đặc quyền tối thiểu | Không lệnh helper mới, không quyền admin. Quyền cửa sổ Tauri chỉ cho cửa sổ `main`. **Đạt** |
| III. PAT chỉ trên server | Không chạm. **Đạt** |
| IV. Danh tính = NetBird | Không chạm. **Đạt** |
| V. Chỉ qua VPN | Không chạm. **Đạt** |
| VI. Nguồn cài đáng tin | Font tải từ bản phát hành chính thức, ghi checksum + giấy phép trong `research.md`/`THIRD-PARTY`. **Đạt** |
| VII. Tra netbird-docs | Không gọi NetBird. **N/A** |
| VIII. Người không rành máy | Nhãn tiếng Việt đời thường ("Cổ điển", "File", "Menu", "Trợ giúp", "Thoát"); lỗi giữ "Thử lại" + "Copy thông tin gửi admin". **Đạt** |
| IX. Windows trước, Fedora tương đương | Khung tự vẽ chạy cả hai; mép đổi cỡ Fedora có dự phòng (R2). **Đạt, chưa xác minh Fedora** |
| X. Test-first phần rủi ro | Không thuộc phần rủi ro liệt kê; vẫn viết test `decideMode`/`sanitize`/`FRAME` trước code. **Đạt** |

Sau Phase 1: không đổi đánh giá.

## Project Structure

### Documentation (this feature)

```text
specs/012-win98-theme/
├── plan.md
├── research.md          # R1–R7
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── window-frame.md  # khung tự vẽ, bảng FRAME, quyền
│   └── classic-ui.md    # thuộc tính DOM, token màu, component, bàn phím
├── checklists/requirements.md
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
launcher/
├── src-tauri/
│   ├── tauri.conf.json, tauri.windows.conf.json   # decorations: false
│   ├── capabilities/main.json (+ main.json.in)    # quyền core:window:*
│   └── src/
│       ├── settings.rs        # Mode::Classic
│       ├── appearance.rs      # apply_effects bỏ qua classic; Caps.native_resize (nếu Fedora cần mép tự vẽ)
│       ├── commands.rs        # lệnh app_quit (gọi app.exit(0) như mục "Thoát" của khay)
│       └── main.rs            # đăng ký app_quit
└── src/
    ├── assets/fonts/          # font điểm ảnh đã cắt + OFL.txt
    ├── styles/classic.css     # mọi luật :root[data-look="classic"]
    ├── lib/
    │   ├── appearance.ts            # Mode classic, FRAME, decideMode, sanitize
    │   ├── appearance.svelte.ts     # data-look, setDecorations theo FRAME; window.__polym chỉ ở bản dev
    │   ├── classicIcons.ts          # icon SVG tự vẽ
    │   └── nav.ts                   # danh sách màn dùng chung rail / menu chính (tách từ Home.svelte)
    ├── components/
    │   ├── StatusBar.svelte         # thêm vùng kéo + WindowButtons khi FRAME custom
    │   ├── WindowButtons.svelte     # thu nhỏ / phóng to-thu về / đóng
    │   ├── ResizeEdges.svelte       # chỉ Fedora khi cần (R2)
    │   ├── Taskbar.svelte           # thanh tác vụ + vùng thông báo + đồng hồ
    │   ├── StartMenu.svelte         # menu chính "Polym"
    │   └── MenuBar.svelte           # thanh menu chữ File / Menu / Trợ giúp
    ├── screens/Home.svelte          # ẩn rail, render Taskbar khi classic; mục Giao diện: thêm "Cổ điển", ẩn Độ mờ / Nền
    └── App.svelte                   # Taskbar tối giản cho màn luồng ngoài khi classic
```

**Structure Decision**: chỉ sửa `launcher/`. Cổ điển là lớp CSS + vài component bố cục, không nhân đôi màn: mọi màn
giữ markup hiện có, chỉ đổi khung và điều hướng.

## Complexity Tracking

Không có vi phạm hiến chương cần biện minh.
