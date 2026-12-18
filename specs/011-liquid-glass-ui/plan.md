# Implementation Plan: Giao diện kính lỏng (Liquid Glass) cho launcher

**Branch**: `011-liquid-glass-ui` | **Date**: 2026-12-18 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/011-liquid-glass-ui/spec.md`

## Summary

Thay chất liệu monochrome của 009 bằng kính lỏng trên mọi màn launcher, giữ nguyên chức năng. Dùng nguyên bộ web của
skill `liquid-glass` (chép vào `launcher/src/vendor/liquid-glass/`, thông số `PRESETS.chuan`): canvas WebGL chung cho
`pane`/`nav`, `backdrop-filter` + bản đồ SVG cho `bar`/`pop`, 4 cảnh nền SVG ngày/đêm. HTML mặc định là phẳng; kính chỉ
bật khi lựa chọn là Kính và máy đủ điều kiện (WebGL2 có tăng tốc, không High Contrast, không giảm trong suốt), nên
không bao giờ nháy kính rồi về phẳng. Khung cửa sổ mới: thanh trạng thái kính trên cùng, rail trái 64/108 px
(`LiquidGlass.slide`), Trang chủ là lưới ô A1. Lựa chọn (Phẳng/Kính, độ mờ, nền) lưu trong `settings.json`; nền
"Trong suốt" dùng Mica qua `set_effects` của Tauri, chỉ Windows 11.

## Technical Context

**Language/Version**: Rust 2024 (workspace 0.2.4), TypeScript 5.9, Svelte 5.60

**Primary Dependencies**: Tauri 2 (`set_effects`, có sẵn), Vite 8, `@lucide/svelte`; bộ web skill `liquid-glass`
(3 file JS/CSS chép vào repo, không phải dependency npm); `windows-sys` (đã có `Win32_System_Registry`)

**Storage**: `settings.json` cạnh thư mục log (thêm trường `appearance`)

**Testing**: vitest (`npm --prefix launcher test`), `cargo test -p polym-launcher`; kiểm bằng mắt theo `quickstart.md`

**Target Platform**: Windows 10/11 (WebView2) trước; Fedora (webkit2gtk) cùng quy tắc tự về phẳng, không có nền Trong suốt

**Project Type**: desktop app (Tauri 2 + Svelte 5)

**Performance Goals**: đứng yên không vẽ khung nào; cuộn không rung (mép kính cùng khung hình); đổi lựa chọn < 1 s

**Constraints**: bộ cài ≤ 15 MB, tăng ≤ 1 MB so với 0.2.4; RAM launcher idle ≤ 80 MB; chữ ≥ 4,5:1 mọi nền; trần
5 triệu điểm ảnh của bộ vẽ giữ nguyên

**Scale/Scope**: 17 màn + 3 hộp thoại + StatusBar + rail; khoảng 25 file Svelte đổi class/thuộc tính, 1 module mới
phía web, ~3 lệnh Tauri mới

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá |
|---|---|
| I. Nhẹ | Đạt. Không dependency mới; ~60 KB JS/CSS chưa nén, cảnh nền là SVG sinh bằng code. Đo bộ cài và RAM launcher + WebView ở kính và phẳng, ghi lại (R9) |
| II. Đặc quyền tối thiểu | Không liên quan; không lệnh helper mới |
| III. PAT chỉ trên server | Không liên quan |
| IV. Danh tính = NetBird | Không liên quan |
| V. Chỉ qua VPN | Không liên quan; ảnh nền nội bộ, không tải ngoài |
| VI. Nguồn cài đáng tin | Không liên quan |
| VII. Tra `/netbird-docs` | Không gọi NetBird |
| VIII. Người không rành máy | Đạt. Mục "Giao diện" tiếng Việt; lựa chọn bị tắt có câu giải thích; chữ ≥ 4,5:1; mỗi vùng một nút chính; không đổi chữ/mã lỗi hiện có |
| IX. Windows trước | Đạt. Code nền tảng (đọc build, registry, Mica) trong `src-tauri` sau `appearance_caps`; Fedora ẩn có chủ đích lựa chọn Trong suốt |
| X. Test-first phần rủi ro | Không chạm các phần trong danh sách. Vẫn viết test trước cho `decideMode`, làm sạch `appearance`, độ đặc tối thiểu nền Trong suốt |

Không vi phạm. Re-check sau Phase 1: không đổi.

## Project Structure

### Documentation (this feature)

```text
specs/011-liquid-glass-ui/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── appearance-ipc.md
│   └── glass-layers.md
├── mockup-home.html
├── checklists/
└── tasks.md             # /speckit-tasks
```

### Source Code (repository root)

```text
launcher/
├── src/
│   ├── vendor/liquid-glass/      # MỚI: liquid-glass.js, liquid-glass.css, canh-nen.js (chép từ skill), liquid-glass.d.ts
│   ├── lib/
│   │   ├── appearance.svelte.ts  # MỚI: decideMode, tạo/huỷ bộ kính, áp lựa chọn, theo dõi media query, mất ngữ cảnh
│   │   ├── appearance.test.ts    # MỚI
│   │   └── ipc.ts                # + appearanceGet/Set/Caps, kiểu Appearance, Caps
│   ├── app.css                   # token sáng/tối nối vào --lg-*, khung wall/bar/rail/main, kiểu phẳng
│   ├── main.ts                   # nạp vendor CSS/JS
│   ├── App.svelte                # khung chung: wall, StatusBar (bar), main cuộn + host bộ kính
│   ├── components/               # StatusBar → bar; ConfirmDialog/OfferDialog/UpdateDialog → pop; thẻ con → lg-inner
│   └── screens/                  # Home: rail + lưới A1 + mục Giao diện ở trang Tài khoản; màn khác: khối → pane
└── src-tauri/
    ├── tauri.windows.conf.json   # MỚI: "transparent": true cho cửa sổ main (R5)
    └── src/
        ├── settings.rs           # + Appearance trong Stored, get/set, làm sạch, test
        ├── appearance.rs         # MỚI: caps (build Windows, EnableTransparency), áp set_effects
        ├── commands.rs           # + appearance_get/set/caps
        └── main.rs               # đăng ký lệnh; áp hiệu ứng lúc khởi động và trong show_main
docs/spikes.md                    # số đo bộ cài/RAM của 011
```

**Structure Decision**: giữ cấu trúc launcher hiện có. Logic giao diện phía web gom trong một module
`lib/appearance.svelte.ts` theo kiểu các store `*.svelte.ts` sẵn có; phần phụ thuộc nền tảng (Mica, registry) nằm ở
`src-tauri` sau một lệnh chung `appearance_caps` (hiến chương IX).

## Thứ tự làm (gợi ý cho tasks)

1. Rust: `Appearance` trong settings (test trước), `appearance.rs`, 3 lệnh, `tauri.windows.conf.json`, áp Mica trong `show_main`.
2. Web nền: chép vendor, `decideMode` (test trước), `appearance.svelte.ts`, nối token trong `app.css`.
3. Khung: `App.svelte` (wall, bar, main cuộn, host), StatusBar thành `bar`.
4. Home: rail 64/108 px + `LiquidGlass.slide`, lưới A1 theo `mockup-home.html`.
5. Các màn còn lại và hộp thoại: gán lớp theo `contracts/glass-layers.md`.
6. Mục "Giao diện" ở trang Tài khoản.
7. Kiểm theo `quickstart.md`, đo, ghi `docs/spikes.md`; nhờ người dùng thử độ mượt trên máy thật.

## Complexity Tracking

Không có vi phạm cần giải trình.
