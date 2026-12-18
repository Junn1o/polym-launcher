# Research: 011-liquid-glass-ui

Không còn mục NEEDS CLARIFICATION. Mỗi mục: Quyết định, Lý do, Phương án đã cân nhắc.

## R1. Nguồn bộ vẽ kính

- **Quyết định**: chép nguyên `liquid-glass.js`, `liquid-glass.css`, `canh-nen.js` từ skill `liquid-glass` (`assets/`)
  vào `launcher/src/vendor/liquid-glass/`, nạp một lần trong `main.ts` (side-effect import, gắn `globalThis.LiquidGlass`),
  kèm một file khai báo kiểu `liquid-glass.d.ts` chỉ cho các hàm app dùng. Thông số khởi đầu `PRESETS.chuan`.
- **Lý do**: các con số và thứ tự trong bộ vẽ là kết quả sửa lỗi thật; skill yêu cầu không viết lại. Ba file ~60 KB
  chưa nén, không thêm dependency npm/crate.
- **Đã cân nhắc**: viết lại bằng Svelte action (mất các bản sửa lỗi); thư viện glassmorphism npm (chỉ làm mờ, không bẻ
  cong, thêm dependency).

## R2. Quyết định Kính hay Phẳng lúc khởi động (FR-008, SC-007)

- **Quyết định**: HTML mặc định là phẳng (không có `data-lg` trên `html`). Chỉ bật kính khi đủ cả:
  lựa chọn người dùng là Kính; tạo được ngữ cảnh WebGL2 với `failIfMajorPerformanceCaveat: true` (dò bằng một canvas
  tạm, huỷ ngay); không `forced-colors: active`; không `prefers-reduced-transparency: reduce`; `caps.transparency_effects`
  từ Rust không bị tắt. Hàm thuần `decideMode(prefs, env)` trả `"glass" | "flat"` + lý do, có test vitest.
- **Lý do**: mặc định phẳng nên không bao giờ nháy kính rồi về phẳng; nếu đủ điều kiện, kính bật trước khi Svelte vẽ
  màn đầu tiên (màn Checking) nên người dùng thường không thấy chuyển. `failIfMajorPerformanceCaveat` loại renderer phần
  mềm (SwiftShader, llvmpipe) đúng nghĩa "không có tăng tốc đồ họa".
- **Đã cân nhắc**: đo FPS (không ổn định, spec chốt chỉ xác định lúc khởi động); để bộ kính tự rơi về engine `css`
  (vẫn là nền trong, spec muốn phẳng đặc).

## R3. Bộ vẽ lỗi giữa chừng (mất ngữ cảnh WebGL)

- **Quyết định**: lắng nghe `webglcontextlost` ở pha capture trên `document`; khi có thì `glass.destroy()`, chuyển
  phẳng tới hết phiên (không ghi vào lựa chọn đã lưu), ghi một dòng log qua IPC có sẵn nếu có, không thì bỏ.
  Sau khi `create`, nếu `glass.engine === "css"` thì cũng coi như lỗi và về phẳng.
- **Lý do**: bộ vẽ tự về engine `css` khi mất ngữ cảnh; spec yêu cầu về phẳng. Phẳng chỉ đổi thuộc tính trên `html`
  nên không mất DOM, không mất thao tác đang làm.

## R4. Lưu lựa chọn giao diện (FR-011)

- **Quyết định**: thêm `appearance` vào `Stored` trong `launcher/src-tauri/src/settings.rs` (`#[serde(default)]`, file
  cũ thiếu trường thì dùng mặc định). Lệnh Tauri `appearance_get`, `appearance_set`. Giá trị lỗi (mức mờ ngoài khoảng,
  tên nền lạ) được làm sạch khi đọc.
- **Lý do**: `settings.json` đã là chỗ lưu theo máy, nằm cạnh thư mục log, sống qua gỡ/cài lại; không đồng bộ.
- **Đã cân nhắc**: `localStorage` của WebView2 (nằm trong thư mục app-data, mất khi gỡ, không nằm "cạnh cài đặt khác").

## R5. Nền "Trong suốt" (FR-013, FR-013a)

> Đổi 2026-12-19 (người dùng chọn): dùng Acrylic thay Mica để nhìn mờ xuyên cả cửa sổ phía sau; ô nội dung đặc 70 %
> (`minFill` trên nền trắng/đen cần 54 % sáng, 66 % tối). Phần dưới là quyết định gốc.

- **Quyết định**: chỉ Windows 11 (build ≥ 22000) có lựa chọn này. `tauri.windows.conf.json` đặt `"transparent": true`
  cho cửa sổ `main`; Rust áp `window.set_effects(Mica)` khi nền là Trong suốt và `set_effects(None)` khi không, ở
  `appearance_set` và trong `show_main` (cửa sổ được dựng lại sau khi chạy nền). Ở nền này `html` không vẽ nền,
  bộ kính đặt `lens: false`, `panes: 'solid'`, độ đặc lớp phủ tối thiểu đủ cho 4,5:1 trên cả nền trắng lẫn đen
  (tính bằng `LiquidGlass.minFill` với hai nền cực, chốt số trong code, test vitest).
  Mica khi cửa sổ mất focus thành màu đặc: lớp phủ đã đủ đặc nên vẫn đạt FR-006.
- **Lý do**: Tauri 2 có sẵn `set_effects` (không thêm crate). WebView không đọc được màn hình phía sau cửa sổ nên
  `backdrop-filter` không làm mờ desktop; Mica của hệ điều hành làm việc đó. Windows 10 Acrylic giật khi kéo cửa sổ,
  Fedora không có hiệu ứng tương đương: tắt lựa chọn kèm câu giải thích.
- **Rủi ro (chưa xác minh)**: cửa sổ `transparent` có thể lộ desktop một khung trước khi trang vẽ nền. Fallback:
  chỉ đặt `transparent` khi lựa chọn là Trong suốt (sửa bản sao `WindowConfig` trong `show_main`, cửa sổ đầu tạo bằng
  code với `"create": false`) và đổi sang/ra khỏi Trong suốt thì dựng lại cửa sổ.

## R6. Khả năng của máy (caps) từ Rust

- **Quyết định**: lệnh `appearance_caps` trả `{ transparent_backdrop: bool, transparency_effects: bool }`. Windows:
  build từ `RtlGetVersion` hoặc registry `CurrentBuildNumber`; `transparency_effects` đọc
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency` (thiếu = bật). Fedora: cả hai
  `false`/`true` tương ứng (không có Trong suốt, không chặn kính).
- **Lý do**: `prefers-reduced-transparency` trên WebView2 có theo cài đặt Windows hay không là chưa xác minh; đọc
  registry chắc chắn. Giữ cả media query làm lớp thứ hai.

## R7. Bố cục cửa sổ và nối bộ kính

- **Quyết định**: `App.svelte` thành khung chung: `div.wall` (nền), `StatusBar` = `data-glass="bar"` cố định trên cùng;
  dưới là hàng flex `nav[data-glass="nav"]` + `main` (khối cuộn, không nền đặc). `host` của `LiquidGlass.create` là khối
  nội dung bên trong `main` (ky-thuat.md mục 5). Các màn ngoài Home (Welcome, Register, …) không có nav, nằm trong cùng
  `main`. Thu/mở rail dùng `LiquidGlass.slide({ nav, main, change })`, `change` đổi class đồng bộ (Svelte: `flushSync`).
  Không đặt `transition: width` cho nav.
- **Lý do**: ca "trang cuộn trong khối riêng" và "thu/mở nav" của skill; mép kính dính ô khi cuộn và khi rail mở.

## R8. Màu, tương phản, màu nhấn

- **Quyết định**: nối biến app (`--bg`, `--panel`, `--text`, `--muted`, `--accent`, `--on-accent`) vào nhóm "Nối với
  app" (`--lg-surface`, `--lg-text`, `--lg-accent`, …) cho sáng và tối. `--accent` từ `launcher.toml` tiếp tục đặt
  trên `html` như hiện nay nên vẫn áp dụng ở cả hai chế độ. Chữ phụ trên kính dùng `--muted` đậm hơn bản phẳng.
- **Kiểm tương phản**: test vitest dùng `LiquidGlass.contrast`/`minFill` cho các cặp chữ/nền ở 4 cảnh × ngày/đêm
  (lấy mẫu pixel sáng nhất và tối nhất của bản mờ cảnh), cộng kiểm bằng mắt theo quickstart.

## R9. Kích thước và RAM (hiến chương I)

- **Quyết định**: ước tính bộ cài tăng < 30 KB (JS/CSS nén trong NSIS, cảnh nền là SVG sinh bằng code, không ảnh).
  Đo bộ cài và RAM launcher + WebView ở cả kính và phẳng, ghi vào `docs/spikes.md` mục 011 và mô tả PR.
- **Lý do**: SC-003, SC-004.

## R10. Phạm vi không làm

- Không làm bảng kéo đủ thông số (`rim`, `bend`, …): spec chỉ có Phẳng/Kính, độ mờ, nền, Về mặc định.
- Không có kiểm thử trên Fedora thật; Fedora theo cùng quy tắc tự về phẳng.
- Không đổi khay, toast hệ thống, bộ cài NSIS.
