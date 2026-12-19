# Research: 012 giao diện Cổ điển

Ngày: 2026-12-19. Mục "chưa xác minh" phải được spike T001–T003 kiểm trước khi làm phần phụ thuộc.

## R1. Font dáng điểm ảnh, đủ dấu tiếng Việt, giấy phép mở

- **Decision**: Ứng viên chính **Fusion Pixel Font** bản 12 px, cắt chỉ còn Latin + Latin Extended Additional (dải dấu
  tiếng Việt U+1EA0–U+1EF9) + ký hiệu dùng trong UI, đóng gói dạng WOFF2 trong `launcher/src/assets/fonts/`. Giấy phép
  SIL OFL 1.1 (cho đóng gói, cho cắt bớt, phải kèm file giấy phép và không dùng tên gốc cho bản sửa nếu font có
  Reserved Font Name). Dự phòng: **GNU Unifont** (OFL 1.1 / GPL+FE, chắc chắn đủ tiếng Việt, nét 16 px thô hơn).
  Font thay thế khi không tải được: `system-ui, sans-serif` (FR-010).
- **Rationale**: Font kiểu MS Sans Serif, Tahoma, "W95FA", "Pixelated MS Sans Serif" là font của Microsoft hoặc bản
  nhái font Microsoft: vi phạm FR-011. Bộ Px437/Oldschool PC chỉ có bảng mã cũ, thiếu dấu chồng tiếng Việt. Font điểm
  ảnh phủ đa ngôn ngữ (Fusion Pixel, Unifont) có dải Latin Extended Additional.
- **Chưa xác minh**: Fusion Pixel 12 px có đủ 134 chữ tiếng Việt dựng sẵn và dấu chồng (ví dụ "ệ", "ở", "Ử") không đè
  dòng trên ở `line-height` 1,3; kích thước sau cắt. Spike T001: tải bản phát hành chính thức, đếm glyph bằng
  `fonttools` theo danh sách dải trên, chụp câu mẫu qua CDP. Không đạt thì dùng Unifont; Unifont cũng không đạt thì dùng
  font thay thế hệ thống và ghi lại.
- **Kết quả spike T001 (2026-12-19, đã xác minh)**: bản `2026.11.10`, gói
  `fusion-pixel-font-12px-proportional-ttf.woff2-v2026.11.10.zip` (SHA-256
  `5dec211c35db7d5aecfe7c482c672313fa122df98510261fea1894c82088d0b3`), file `fusion-pixel-12px-proportional-latin`.
  Đủ toàn bộ chữ tiếng Việt dựng sẵn (gồm Ơ ơ Ư ư Đ đ) và dải U+1EA0–U+1EF9, thiếu 0. OFL không khai Reserved Font
  Name nên giữ tên được. Cắt còn U+0020–007E, 00A0–017F, 01A0–01B0, 0300–0323, 1EA0–1EF9, 2000–206F, 20AB, 2190–2193,
  2713, 25B2–25BC: `launcher/src/assets/fonts/classic.woff2` 7,6 KB (SHA-256
  `792a7511ebaf0315e94b3dbb229b6896ef427b77fb92434f3cd108713670c0e8`). Kèm `OFL.txt` và giấy phép ba font nguồn
  (`LICENSE-ark-pixel.txt`, `LICENSE-cubic-11.txt`, `LICENSE-galmuri.txt`). Số đo: unitsPerEm 1200, ascent 1300,
  descent 300; chữ hoa có dấu chồng (Ấ, Ệ, Ở) cao 1400, vượt ascent 1 px ở cỡ 12 px, nên `line-height` ≥ 1,34
  (16 px) để dấu không đè dòng trên. Kiểm bằng mắt ở T021.
- **Ràng buộc**: font sau cắt ≤ 150 KB (SC-003 ≤ 0,5 MB cho cả feature). Hiển thị ở đúng bội số cỡ gốc (12/24 px) và
  `-webkit-font-smoothing: none` để nét không nhoè; ở phóng to 200 % tự thành 24 px.
- **Alternatives**: vẽ font riêng (tốn công, rủi ro dấu); chỉ dùng font hệ thống (mất dáng 98).

## R2. Khung cửa sổ tự vẽ (phương án C) trong Tauri 2

- **Decision**: `decorations: false` cho cửa sổ `main` (cả `tauri.conf.json` và `tauri.windows.conf.json`). Thanh
  trạng thái (`StatusBar`) làm thanh tiêu đề: vùng trống mang `data-tauri-drag-region` (Tauri tự gọi
  `startDragging`, nhấp đúp tự phóng to/thu về). Ba nút tự vẽ gọi `getCurrentWindow().minimize()`,
  `toggleMaximize()`, `close()`; `close()` đi qua sự kiện `CloseRequested` sẵn có (ẩn xuống khay như hiện nay). Quyền
  thêm vào `capabilities/main.json`: `core:window:allow-start-dragging`, `allow-minimize`, `allow-toggle-maximize`,
  `allow-close`, `allow-is-maximized`, `allow-start-resize-dragging`.
- **Đổi cỡ**: Windows: cửa sổ không viền của tao vẫn có vùng kéo mép/góc (hit-test của tao cho cửa sổ undecorated) và
  bóng cửa sổ Windows 11 (`shadow` mặc định bật). Fedora (GTK): **chưa xác minh** mép kéo được; dự phòng là 8 dải
  `div` mỏng ở mép gọi `startResizeDragging(direction)`, chỉ bật khi không phóng to. Bật hay không do cờ
  `Caps.native_resize` từ Rust quyết định (hiến chương IX), UI không tự dò nền tảng.
- **Snap**: kéo thanh qua `startDragging` dùng vòng lặp di chuyển của hệ điều hành nên kéo ra mép màn vẫn ghép nửa màn;
  Win+mũi tên và Alt+F4 vẫn chạy. Mất ô Snap Layouts khi rê lên nút phóng to (đã chấp nhận khi chọn C). **Chưa xác
  minh** trên máy dev: spike T002.
- **Đường về phương án B (FR-019a)**: một bảng duy nhất `FRAME: Record<Mode, "custom" | "native">` trong
  `lib/appearance.ts`; hôm nay cả ba là `"custom"`. Khi áp dụng giao diện, nếu khung cần thay đổi thì gọi
  `setDecorations(frame === "native")` lúc chạy, và `StatusBar` chỉ vẽ nút cửa sổ + vùng kéo khi `frame === "custom"`.
  Chuyển sang B = đổi `glass`/`flat` thành `"native"` + thêm quyền `allow-set-decorations`; không đụng bố cục.
- **Alternatives**: plugin `tauri-plugin-decorum` (thêm dependency, giữ Snap Layouts nhờ chèn nút native, nhưng hiến
  chương I yêu cầu cân nhắc mỗi dependency; để dành nếu người dùng cần Snap Layouts); tự xử lý `WM_NCHITTEST` (quá
  nhiều code nền tảng).

## R3. Tích hợp hạ tầng Appearance của 011

- **Decision**: thêm giá trị `classic` cho `Mode` (Rust `settings::Mode::Classic`, TS `"classic"`). `decideMode`:
  `classic` không bị chặn bởi thiếu GPU, giảm trong suốt hay High Contrast (FR-013, FR-017) → luôn
  `{ mode: "classic" }`. `apply()` gặp `classic` thì `drop()` kính và đặt `html[data-look="classic"]`; phẳng/kính bỏ
  thuộc tính này. `apply_effects` (Rust) không bật Acrylic khi mode là `classic`.
- **Hạ cấp**: settings dùng `lenient` cho `appearance` nên bản 0.2.5 đọc `"classic"` chỉ trả `appearance` về mặc định,
  không mất device id và ổ mạng (`settings.rs:89`). Chấp nhận.
- **Khung hình đầu (FR-002)**: dùng cơ chế sẵn có của 011 (cửa sổ hiện sau `app_ready`, giao diện áp dụng trước).
- **Bố cục**: CSS phẳng/kính giữ nguyên; toàn bộ CSS cổ điển nằm trong `src/styles/classic.css`, mọi luật có tiền tố
  `:root[data-look="classic"]`, nên không ảnh hưởng hai kiểu kia. Phần bố cục khác hẳn (thanh tác vụ, menu chính,
  thanh menu chữ) là component riêng chỉ render khi `look.decision.mode === "classic"`.
- **Độ mờ / Nền (FR-016)**: mục Giao diện ẩn hai mục này khi Kiểu = Cổ điển; `sanitize` giữ nguyên `blur`, `wallpaper`.

## R4. Bảng màu và tương phản

- **Decision** (sáng): mặt `#c0c0c0`, sáng `#ffffff`, tối `#808080`, rất tối `#000000`, nền ô nhập `#ffffff`, chữ
  `#000000`, vùng chọn `#000080` chữ trắng, thanh tiêu đề đang hoạt động `#000080 → #1060a8` chữ trắng, không hoạt
  động `#606060 → #808080` chữ trắng. Gradient kiểu 98 gốc kết thúc ở `#1084d0` (chữ trắng ~4,0:1, trượt FR-009) và
  thanh không hoạt động gốc `#808080 → #c0c0c0` (chữ trắng < 3:1), nên cả hai được làm tối hơn. Số cuối cùng do probe
  `contrast.mjs` quyết định.
- **Tối** (tự thiết kế): mặt `#3a3a3a`, sáng `#5c5c5c`, tối `#1e1e1e`, rất tối `#000000`, ô nhập `#202020`, chữ
  `#ececec`, vùng chọn `#2a4a8a`, tiêu đề `#0a246a → #2a5aa0`.
- **Chữ khắc chìm (lệnh vô hiệu)**: được miễn ngưỡng 4,5:1 theo WCAG 1.4.3 (thành phần không hoạt động), vẫn ghi vào
  báo cáo probe.
- **High Contrast**: trong `@media (forced-colors: active)` bỏ màu tự đặt, dùng `ButtonFace`, `ButtonText`,
  `Highlight`, `HighlightText`, `CanvasText`; viền nổi khối vẽ bằng `ButtonText`.
- **Màu nhấn admin**: chỉ thay vùng chọn và đầu gradient tiêu đề khi tương phản chữ trắng ≥ 4,5:1 (dùng `onAccent`
  sẵn có để kiểm), không thì giữ `#000080`.

## R5. Icon tự vẽ

- **Decision**: ~18 icon SVG lưới 16×16 (và 32×32 cho hộp thoại), vẽ tay theo dáng điểm ảnh (`shape-rendering:
  crispEdges`, chỉ dùng hình chữ nhật), gộp thành `src/lib/classicIcons.ts` (map tên → chuỗi path). Danh sách: logo
  Polym, trang chủ, công cụ, đang chạy, gửi file, duyệt tài khoản, ổ mạng, đổi tên, tài khoản, đã kết nối, mất kết
  nối, thông tin, cảnh báo, lỗi, thư mục, làm mới, thu nhỏ/phóng to/thu về/đóng.
- **Rationale**: không có tài sản Microsoft (FR-011); dưới 15 KB; đổi màu theo bảng màu được.
- **Alternatives**: bộ icon pixel giấy phép mở (ví dụ Pixelarticons, MIT): dùng được nếu vẽ tay mất quá nhiều thời
  gian; ghi giấy phép vào `THIRD-PARTY` nếu dùng.

## R6. Thoát từ menu chính

- **Decision**: khay đã có mục "Thoát" gọi `app.exit(0)` (`main.rs:380`) nhưng chưa có lệnh IPC. Thêm lệnh
  `app_quit` làm đúng việc đó; không thêm hành vi mới.

## R7. Kiểm UI bằng chrome-devtools

- **Decision**: bản debug mở CDP 9222 (đã có, `main.rs` `cfg(debug_assertions)`). MCP chrome-devtools: `list_pages` →
  chọn trang launcher → `evaluate_script` đặt `setAppearance({ mode: "classic" })` → `take_screenshot` từng màn,
  `take_snapshot` kiểm cây a11y (tên nút cửa sổ, `aria-current`, menu `role="menu"`), `press_key` kiểm bàn phím.
  Probe tương phản `G:/DATA/Project/ProjectCache/polym-launcher/uicheck/contrast.mjs` thêm biến `ONLY=classic/light`,
  `classic/dark`.
