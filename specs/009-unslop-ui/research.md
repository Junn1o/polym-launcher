# Research: 009-unslop-ui

## R1. Profile của skill

- **Decision**: Profile "Web app with source" của `unslop-anything`, thu hẹp theo nền tảng: chỉ desktop, bề rộng
  960 (mặc định) và 800 (tối thiểu), giao diện sáng và tối, zoom 200%. Ghi phạm vi này ở dòng Platforms của chart
  và các bề rộng 375/768/1280/1920 ở mục Accepted.
- **Rationale**: Launcher là webview trong cửa sổ Tauri cố định `minWidth 800` (`tauri.conf.json`). Bề rộng điện
  thoại không bao giờ xảy ra.
- **Alternatives**: Profile "Native app" (sai, không phải iOS/Android); chạy đủ 4 bề rộng (tốn công, không có giá
  trị).

## R2. Chạy bản dev có cổng gỡ lỗi

- **Decision**: Thoát bản Polym đã cài (single-instance), `npm --prefix launcher run helper`, rồi chạy nền
  `$env:WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"; npm --prefix launcher run tauri dev`.
  Nối bằng `playwright-core` `chromium.connectOverCDP("http://127.0.0.1:9222")`, trang đầu của context đầu, không gọi
  `browser.close()`, thoát bằng `process.exit`.
- **Rationale**: Cách đã chạy được ở E2E 007 (handoff mục 6). Biến môi trường kế thừa vào tiến trình con của
  `tauri dev`.
- **Alternatives**: `vite` thuần trong trình duyệt (không có `__TAURI_INTERNALS__`, mọi `invoke` lỗi); bản release
  đã cài (không có thay đổi của nhánh).

## R3. Dựng từng trạng thái màn không cần mạng thật

- **Decision**: Từ trang, phát sự kiện giả `state-changed` (và `drives-changed`, `tools-changed` cho Trang chủ) bằng
  `window.__TAURI_INTERNALS__.invoke("plugin:event|emit", { event, payload })`. Payload theo kiểu `Snapshot` trong
  `launcher/src/lib/ipc.ts`; mẫu cho từng màn ở [contracts/screen-states.md](contracts/screen-states.md). Supervisor
  thật có thể phát đè trạng thái thật: chụp ngay sau khi phát, hoặc phát lại trước mỗi ảnh.
- **Rationale**: `App.svelte` chọn màn chỉ theo `snapshot.state`; không cần sửa Rust hay thêm chế độ mock.
- **Đã xác minh (T005, 2026-12-15)**: `plugin:event|emit` từ trang chạy được với `capabilities/main.json` hiện có;
  màn đổi từ Welcome sang Connecting ngay và giữ sau 3 s (supervisor không phát đè khi trạng thái thật không đổi).
- **Fallback**: Màn không dựng được thì review từ mã, đánh dấu `~` ở Native fit, States, Access và ghi "Not
  checked".
- **Alternatives**: Thêm feature flag mock trong Rust (đổi logic, vi phạm FR-007); đổi trạng thái NetBird thật
  bằng `netbird down/up` (chậm, `netbird down` cần người dùng cho phép, Pending cần tài khoản chờ duyệt).

## R4. Màu nhấn đến từ server

- **Decision**: Coi `--accent` là thương hiệu của từng triển khai, không phải của mã: `App.svelte` ghi đè
  `--accent` bằng `tools.ui.accent` từ `launcher.toml`. Kiểm tương phản với giá trị mặc định `#2f6fed` và ghi trong
  chart rằng admin có thể đổi. Không đổi cơ chế này.
- **Rationale**: Đổi màu nhấn trong `app.css` không có tác dụng khi server đặt màu; đổi cơ chế là đổi luồng dữ liệu.
- **Hệ quả**: `--accent` không có bản riêng cho giao diện tối. Nếu tương phản chữ trên nền nhấn không đạt ở giao
  diện tối, đưa vào "Ask first".

## R5. Chuẩn đối chiếu chữ và hành vi

- **Decision**: Contract `ui-screens.md` của 002, 003, 004, 005, 006, 007, 008 là chuẩn hành vi. Mục chữ nào lệch
  contract sau khi sửa thì hỏi chủ dự án sửa contract hay giữ chữ cũ. Câu hỏi đang mở: nhãn "Đây là tôi" (đã đổi ở
  `ui-unslop-copy`) so với `specs/002-register-and-approve/contracts/`.
- **Rationale**: Hiến chương: tài liệu mâu thuẫn thì phải sửa một bên; không để contract nói khác UI.

## R6. Dữ liệu của skill trong repo

- **Decision**: Commit `.unslop-anything/chart.md`, `config.json`, `visits/`. `wiring.json` commit nếu chỉ chứa
  đường dẫn tương đối; có đường dẫn tuyệt đối thì thêm vào `.git/info/exclude`.
- **Rationale**: Chart và visit là bối cảnh cho phiên sau (follow-up đọc visit mới nhất). Đường dẫn tuyệt đối lộ cấu
  trúc máy dev.

## R7. Bộ kiểm tự động sau mỗi lượt sửa

- **Decision**: Sau mỗi lượt sửa chạy: `node <skill>/scripts/detect.js launcher/src --json`, `node
  <skill>/scripts/record.js --check`, `npm --prefix launcher test`, `npm --prefix launcher run check`. Commit sau
  mỗi lượt (token/component dùng chung, rồi từng màn).
- **Rationale**: Mỗi lượt nhỏ, lùi lại được; detector `exit 1` (lỗi đọc) khác `exit 2` (có phát hiện).

## R8. Kết quả detector đã có (2026-12-15, trước khi sửa)

`status-dot`: `components/PeerList.svelte:135`, `components/StatusBar.svelte:56`, `screens/Home.svelte:325`.
`tracked-caps-label`: `components/StatusBar.svelte:50`. `PeerList` thuộc đợt 2. Chấm ở StatusBar đi kèm chữ trạng
thái nên có thể là status hợp lệ: đối chiếu khi review, không sửa trước.
