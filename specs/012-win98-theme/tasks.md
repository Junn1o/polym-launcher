# Tasks: Giao diện cổ điển kiểu Windows 98

**Input**: Design documents from `specs/012-win98-theme/`
**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/window-frame.md, contracts/classic-ui.md,
quickstart.md

**Tests**: plan yêu cầu test trước cho `decideMode`/`sanitize`/`FRAME` và serde `Mode::Classic`; còn lại kiểm bằng
quickstart qua MCP chrome-devtools (CDP 9222).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (file khác, không phụ thuộc task chưa xong)
- **[Story]**: US1–US4 theo spec.md

## Path Conventions

Mọi đường dẫn tính từ gốc repo. Trước mọi lệnh cargo có `polym-launcher`: `npm --prefix launcher run helper`.
`TMP`/`TEMP` = `G:/DATA/Project/ProjectCache/polym-launcher/tmp`.

---

## Phase 1: Setup (spike và tài sản)

- [X] T001 Spike font (research R1): tải bản phát hành chính thức Fusion Pixel Font 12 px, kiểm bằng `fonttools` đủ
  134 chữ tiếng Việt dựng sẵn + dải U+1EA0–U+1EF9, cắt còn Latin + Latin-1 + Latin Extended-A/Additional + ký hiệu UI
  thành WOFF2 ≤ 150 KB ở `launcher/src/assets/fonts/classic.woff2`, chép giấy phép `launcher/src/assets/fonts/OFL.txt`,
  ghi phiên bản + SHA-256 + kết quả đếm glyph vào `specs/012-win98-theme/research.md` mục R1 (không đạt → Unifont →
  font hệ thống, ghi lại)
- [ ] T002 Spike khung (research R2): trên bản debug đặt tạm `decorations: false` trong
  `launcher/src-tauri/tauri.windows.conf.json`, kiểm qua chrome-devtools + thao tác tay: kéo `data-tauri-drag-region`,
  nhấp đúp, kéo ra mép màn (Snap), Win+←/→, Alt+F4, kéo mép/góc đổi cỡ, bóng cửa sổ; ghi kết quả "đã xác minh"/"không
  đạt" vào `specs/012-win98-theme/research.md` mục R2 (Fedora ghi "chưa xác minh" nếu chưa có máy)
- [X] T003 [P] Vẽ icon điểm ảnh 16×16 (và 32×32 cho thông tin/cảnh báo/lỗi) theo danh sách research R5, xuất map tên →
  SVG trong `launcher/src/lib/classicIcons.ts` (chỉ `<rect>`, `shape-rendering="crispEdges"`, màu qua `currentColor` và
  biến CSS)

---

## Phase 2: Foundational (chặn mọi user story)

- [X] T004 [P] Test trước (phải đỏ): thêm case vào `launcher/tests/appearance.test.ts` — `sanitize` giữ
  data-model.md `Appearance.mode` = `"classic"` và giữ nguyên `Appearance.blur`, `Appearance.wallpaper`; giá trị lạ →
  `"glass"`; `decideMode` trả `{ mode: "classic" }` dù máy bị chặn kính (bảng data-model.md `Decision`); `FRAME` có đủ
  ba khoá và hôm nay đều `"custom"` (data-model.md `Frame`)
- [X] T005 [P] Test trước (phải đỏ): trong `launcher/src-tauri/src/settings.rs` thêm test round-trip `Mode::Classic`
  (`"classic"`) và test file có `"mode": "classic"` đọc bằng bản enum thiếu biến thể vẫn giữ device id (lenient)
- [X] T006 Thêm `Classic` vào `Mode` trong `launcher/src-tauri/src/settings.rs` (data-model.md `Appearance.mode`); trong
  `launcher/src-tauri/src/appearance.rs` `apply_effects` không bật Acrylic khi mode là `Classic`; T005 xanh
- [X] T007 Sửa `launcher/src/lib/ipc.ts` (data-model.md `Appearance.mode` thêm `"classic"`, xuất type `Mode`) và
  `launcher/src/lib/appearance.ts`: `sanitize`, `decideMode` và type theo data-model.md `Decision` (bảng lựa chọn × máy
  bị chặn), hằng `FRAME` theo data-model.md `Frame` (cách dùng ở `specs/012-win98-theme/contracts/window-frame.md`);
  T004 xanh
- [X] T008 Sửa `launcher/src/lib/appearance.svelte.ts` `apply()`: `classic` → `drop()` kính, đặt
  `html[data-look="classic"]`; glass/flat → bỏ thuộc tính; lưu `frame` hiện tại vào `look` (chưa gọi `setDecorations`
  vì cả ba đều `custom`). Chỉ khi `import.meta.env.DEV`: gắn `window.__polym = { look, setAppearance }` để kiểm qua
  chrome-devtools (quickstart bước chuẩn bị 5); bản release không có
- [X] T009 Tách danh sách màn từ `launcher/src/screens/Home.svelte` sang `launcher/src/lib/nav.ts` (data-model.md
  `Mục điều hướng`: id, label, icon, classicIcon, điều kiện on, dot; thêm `account`); `Home.svelte` dùng lại, rail không
  đổi hành vi
- [X] T010 Khung tự vẽ cho cả ba kiểu (FR-019, FR-019b): `decorations: false` trong
  `launcher/src-tauri/tauri.conf.json` và `launcher/src-tauri/tauri.windows.conf.json`; quyền `core:window:*` theo
  window-frame.md trong `launcher/src-tauri/capabilities/main.json` và `main.json.in`
- [X] T011 Tạo `launcher/src/components/WindowButtons.svelte` (Thu nhỏ, Phóng to/Thu về theo `isMaximized` + `onResized`,
  Đóng → `close()`), `aria-label` tiếng Việt, kiểu 011 (lucide, Đóng hover đỏ)
- [X] T012 Sửa `launcher/src/components/StatusBar.svelte`: khi `frame === "custom"` thêm `data-tauri-drag-region` cho
  vùng nền (không cho nút/link) và `WindowButtons` ở phải; thanh vẫn `sticky` như 011
- [ ] T013 Nếu T002 cho thấy Fedora cần: thêm cờ data-model.md `Caps.native_resize` vào `Caps` trong
  `launcher/src-tauri/src/appearance.rs` (Windows `true`, khác `false`; hiến chương IX: quyết định nền tảng nằm ở Rust),
  thêm vào `AppearanceCaps` trong `launcher/src/lib/ipc.ts`; tạo `launcher/src/components/ResizeEdges.svelte` (8 dải 6 px
  gọi `startResizeDragging`, ẩn khi phóng to), gắn trong `launcher/src/App.svelte` khi `!look.caps.native_resize`. Nếu
  không cần thì ghi lý do vào research R2 và đánh dấu xong
- [ ] T014 Kiểm quickstart #4–#6 ở Phẳng và Kính qua chrome-devtools (`take_snapshot` tên 3 nút, `take_screenshot`
  thanh tiêu đề sáng/tối); `npm --prefix launcher run check`, `npm --prefix launcher run test`,
  `cargo test -p polym-launcher`, clippy `-D warnings`, fmt sạch

**Checkpoint**: Phẳng/Kính chạy với khung tự vẽ; mode `classic` lưu/đọc được, chưa có giao diện.

---

## Phase 3: User Story 1 - Chọn Cổ điển và dùng như bình thường (Priority: P1) 🎯 MVP

**Goal**: mọi màn và thành phần có dáng cổ điển, mọi chức năng giữ nguyên.

**Independent Test**: quickstart #1–#3, #10–#12.

- [X] T015 [US1] Mục Giao diện trong `launcher/src/screens/Home.svelte`: thêm "Cổ điển" vào Kiểu; khi chọn thì ẩn Độ mờ
  và Nền kèm chú thích "Không dùng với kiểu Cổ điển" (FR-016, giữ data-model.md `Appearance.blur`,
  `Appearance.wallpaper`)
- [X] T016 [US1] Tạo `launcher/src/styles/classic.css` (import trong `launcher/src/main.ts` sau `app.css`):
  `@font-face` từ T001 + font thay thế, token sáng/tối theo `specs/012-win98-theme/contracts/classic-ui.md` chọn theo
  data-model.md `Appearance.theme` (qua `data-theme` + `prefers-color-scheme` như 011), nền
  `--c-face`, tắt nền cảnh/kính; mọi luật có tiền tố `:root[data-look="classic"]`
- [X] T017 [US1] Trong `launcher/src/styles/classic.css`: nút (nổi khối, nhấn đảo viền, nút mặc định viền đậm), ô
  nhập/select/textarea lõm, công tắc `role="switch"` thành ô chọn vuông, thanh tiến trình khối, chú thích nền vàng
- [ ] T018 [US1] Trong `launcher/src/styles/classic.css`: `data-glass="pane"` thành khung nhóm (tiêu đề `h2`/`.w-head`
  cắt viền), thẻ con `--tile`, tab nối thân (Gửi file, Đang chạy), thanh cuộn 16 px kiểu cổ điển
- [ ] T019 [US1] Hộp thoại kiểu cổ điển cho `data-glass="pop"`: thanh tiêu đề xanh + nút Đóng (tái dùng icon T003), nút
  đáy phải, Enter = nút mặc định, Esc = Hủy, trong `launcher/src/components/ConfirmDialog.svelte`,
  `UpdateDialog.svelte`, `OfferDialog.svelte` và `launcher/src/styles/classic.css` (không đổi chữ/hành vi ở glass/flat)
- [X] T020 [US1] Thanh tiêu đề ở Cổ điển trong `launcher/src/components/StatusBar.svelte`: gradient `--c-title`, icon
  Polym 16 px + "Polym – <tên màn>" (tên từ `launcher/src/lib/nav.ts`; luồng ngoài theo `snapshot.state`), nút cửa sổ
  nổi khối 16×14
- [ ] T021 [US1] Màn luồng ngoài và màn chính: rà từng file trong `launcher/src/screens/` qua chrome-devtools
  (`take_screenshot` sáng/tối), sửa chỗ vỡ chỉ bằng luật trong `launcher/src/styles/classic.css`; `ErrorPanel` giữ "Thử
  lại" + "Copy thông tin gửi admin". Kiểm font thay thế (FR-010): chặn `classic.woff2` bằng chrome-devtools (chặn URL
  hoặc đổi tên tạm), chụp màn, bố cục không vỡ
- [ ] T022 [US1] Kiểm quickstart #1–#3, #10–#12, #24; ghi ảnh/kết quả vào `docs/spikes.md` mục 012

**Checkpoint**: Cổ điển dùng được trọn vẹn (điều hướng vẫn là rail cũ khoác dáng cổ điển).

---

## Phase 4: User Story 2 - Thanh tác vụ và menu chính (Priority: P1)

**Goal**: thay rail bằng thanh tác vụ + menu "Polym" ở Cổ điển.

**Independent Test**: quickstart #7, #8, #16.

- [X] T023 [P] [US2] Lệnh `app_quit` (gọi `app.exit(0)` như mục "Thoát" của khay) trong
  `launcher/src-tauri/src/commands.rs`, đăng ký ở `launcher/src-tauri/src/main.rs`, thêm vào `launcher/src/lib/ipc.ts`
- [X] T024 [US2] Tạo `launcher/src/components/StartMenu.svelte`: dải dọc chữ "Polym", mục từ `launcher/src/lib/nav.ts`
  (chỉ mục `on`, có chấm `dot`), gạch ngang, "Thoát" → `app_quit`; `role="menu"`, ↑↓ Home End Enter Esc, bấm ngoài
  đóng, focus trả về nút; chuyển động mở menu theo data-model.md `Appearance.motion` (tắt khi `data-reduce-motion`)
- [X] T025 [US2] Tạo `launcher/src/components/Taskbar.svelte`: nút "Polym" (mở StartMenu), một nút cho mỗi màn đã mở (FR-005a/b: màn đang xem lún,
  `aria-current="page"`, nút × đóng màn, Trang chủ không đóng được), vùng thông báo: icon kết nối theo `snapshot.status_bar.tone` + chú thích (chữ, số máy online,
  ổ mạng), nút cập nhật khi có, nút "Sửa" khi lỗi, đồng hồ HH:MM cập nhật mỗi phút (FR-018); `role="toolbar"`
- [ ] T026 [US2] `launcher/src/screens/Home.svelte`: khi `look.decision.mode === "classic"` không render `nav.side`,
  render `Taskbar` (page/setPage, items) ở đáy; bố cục `.shell` cổ điển (nội dung cuộn trong, taskbar cố định) trong
  `launcher/src/styles/classic.css`
- [X] T027 [US2] `launcher/src/App.svelte`: màn luồng ngoài ở Cổ điển có `Taskbar` tối giản (menu chỉ "Thoát", vùng
  thông báo); `StatusBar` ở Cổ điển chỉ còn thanh tiêu đề, phần trạng thái chuyển sang vùng thông báo
- [ ] T028 [US2] Hẹp < 720 px / 200 %: nút màn đang mở chỉ icon + chú thích; menu không vượt cửa sổ — trong
  `launcher/src/styles/classic.css`
- [ ] T029 [US2] Kiểm quickstart #7, #8, #16 qua chrome-devtools (`press_key`, `take_snapshot`)

**Checkpoint**: US1 + US2 = bố cục cổ điển đủ dùng.

---

## Phase 5: User Story 3 - Thanh menu chữ (Priority: P2)

**Goal**: thanh menu File / Menu / Trợ giúp dưới thanh tiêu đề.

**Independent Test**: quickstart #9.

- [X] T030 [US3] Tạo `launcher/src/components/MenuBar.svelte` theo contracts/classic-ui.md: File (Làm mới khi màn có
  `RefreshButton`, Thoát), Menu (màn từ `lib/nav.ts`), Trợ giúp (Phiên bản x.y.z vô hiệu; bỏ "Copy thông tin gửi admin" vì
  lệnh đó cần mã lỗi, xem contracts/classic-ui.md); `role="menubar"`, Alt gạch chân, ←→ ↑↓ Enter Esc; lệnh vô hiệu khắc chìm; chuyển động mở menu theo
  data-model.md `Appearance.motion` (tắt khi `data-reduce-motion`)
- [X] T031 [US3] Gắn `MenuBar` dưới `StatusBar` ở Cổ điển trong `launcher/src/App.svelte`; "Làm mới" gọi đúng hàm của
  màn đang mở qua callback đăng ký từ màn (không thêm chức năng mới, FR-007)
- [ ] T032 [US3] Kiểm quickstart #9 qua chrome-devtools

---

## Phase 6: User Story 4 - Đọc tốt, bàn phím, High Contrast (Priority: P2)

**Goal**: tương phản, focus, forced-colors, 200 %.

**Independent Test**: quickstart #13–#15, #18.

- [ ] T033 [US4] Focus `outline: 1px dotted` lệch vào 3 px cho mọi phần tử tương tác ở Cổ điển trong
  `launcher/src/styles/classic.css`
- [ ] T034 [US4] `@media (forced-colors: active)` cho Cổ điển trong `launcher/src/styles/classic.css`: màu hệ thống
  `ButtonFace`/`ButtonText`/`Highlight`/`HighlightText`/`CanvasText`, viền nổi khối bằng `ButtonText`
- [ ] T035 [US4] Màu nhấn admin ở Cổ điển (contracts/classic-ui.md): chỉ thay `--c-select` và đầu `--c-title` khi
  `onAccent` cho chữ trắng ≥ 4,5:1, trong `launcher/src/lib/appearance.svelte.ts` (cạnh `apply()`, đọc `--accent` do
  `App.svelte` đặt)
- [ ] T036 [US4] Thêm chế độ `classic/light`, `classic/dark` vào probe
  `G:/DATA/Project/ProjectCache/polym-launcher/uicheck/contrast.mjs`; chạy, sửa token trong
  `launcher/src/styles/classic.css` tới khi 0 chữ < 4,5:1 (trừ lệnh vô hiệu); chốt số trong contracts/classic-ui.md
- [ ] T037 [US4] Kiểm quickstart #13–#15, #18

---

## Phase 7: Polish & Cross-Cutting

- [ ] T038 [P] Rà tài sản (FR-011, quickstart #19): không chữ "Start"/"Windows"/"Microsoft" trong nhãn phần mới
  (`rg -i "start|windows|microsoft" launcher/src/components/{Taskbar,StartMenu,MenuBar,WindowButtons}.svelte
  launcher/src/styles/classic.css launcher/src/lib/nav.ts`; chữ có sẵn như "Theo Windows" được giữ), giấy phép font trong
  `launcher/src/assets/fonts/OFL.txt` và mục font trong `THIRD-PARTY` (tạo nếu chưa có)
- [ ] T039 Đứng yên 10 s ở Cổ điển (`performance_start_trace`/`stop_trace`): không khung hình ngoài đồng hồ (quickstart
  #17); ghi `docs/spikes.md` mục 012
- [ ] T040 Build release, đo bộ cài, RAM idle tiến trình và WebView ở Phẳng và Cổ điển (quickstart #20); ghi
  `docs/spikes.md` mục 012
- [ ] T041 E2E 002–009 với Cổ điển bật (quickstart #21)
- [ ] T042 Fedora: kéo, đổi cỡ, menu, font (quickstart #22) hoặc ghi "chưa xác minh" + lý do
- [ ] T043 Cập nhật `README.md` (mục giao diện: kiểu Cổ điển, khung tự vẽ) và `docs/handoff.md`
- [ ] T044 Người dùng xem máy thật (quickstart #23, SC-008)

---

## Dependencies & Execution Order

### Phase Dependencies

- Phase 1 không phụ thuộc. T001 chặn T016; T002 chặn T010–T013; T003 chặn T019, T020, T024, T025.
- T004–T009 không chờ Phase 1. Phase 2 chặn mọi user story.
- US1 (Phase 3) sau Phase 2. US2 cần T016 (token) và T020 (thanh tiêu đề). US3 cần US2 (bố cục). US4 làm sau US1, tốt
  nhất sau US2/US3 để đo cả thành phần mới.
- Polish sau mọi story.

### Within Each User Story

- Test (T004, T005) đỏ trước T006–T008.
- CSS token (T016) trước các khối CSS (T017, T018).
- Component trước chỗ gắn (T024, T025 trước T026, T027; T030 trước T031).

### Parallel Opportunities

- T003 song song T001, T002.
- T004 ‖ T005.
- T023 ‖ T024.
- T038 ‖ T039.
- T017, T018, T033, T034 cùng sửa `classic.css`: làm tuần tự.

## Parallel Example: User Story 1

```text
T019 hộp thoại (ConfirmDialog / UpdateDialog / OfferDialog)   ‖   T020 thanh tiêu đề (StatusBar)
```

## Implementation Strategy

### MVP First

Phase 1 → Phase 2 → US1: có kiểu Cổ điển dùng được (rail cũ khoác dáng cổ điển) và khung tự vẽ cho cả ba kiểu. Dừng,
cho người dùng xem.

### Incremental Delivery

US2 (thanh tác vụ) → US3 (thanh menu) → US4 (trợ năng) → Polish. Mỗi bước commit + kiểm quickstart tương ứng qua
chrome-devtools.

## Notes

- Không sửa vendor `launcher/src/vendor/liquid-glass/`.
- Không đổi chữ, luồng, mã lỗi của 002–011.
- Comment theo `~/.claude/CLAUDE.md` mục Code comments.
