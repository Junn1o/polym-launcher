# Tasks: Giao diện kính lỏng (Liquid Glass) cho launcher

**Input**: Design documents from `/specs/011-liquid-glass-ui/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: plan.md (Constitution Check X) yêu cầu viết test trước cho `decideMode`, làm sạch `Appearance`, độ đặc tối
thiểu nền Trong suốt. Phần giao diện kiểm bằng mắt theo `quickstart.md`.

**Organization**: Tasks are grouped by user story to enable independent implementation and testing of each story.

## Format: `[ID] [P?] [Story] Description`

- **[P]**: Can run in parallel (different files, no dependencies)
- **[Story]**: US1 kính mọi màn, US2 tự về phẳng, US3 tự chỉnh giao diện

Bộ web gốc: thư mục `assets/` của skill `liquid-glass`
(`~/.claude/plugins/synced/*/liquid-glass/skills/liquid-glass/assets/`). Ca nối đặc biệt: `references/ky-thuat.md` mục 5.

---

## Phase 1: Setup

- [X] T001 Chép nguyên `liquid-glass.js`, `liquid-glass.css`, `canh-nen.js` từ skill vào `launcher/src/vendor/liquid-glass/`, không sửa nội dung (research R1)
- [X] T002 [P] Viết `launcher/src/vendor/liquid-glass/liquid-glass.d.ts` khai báo `globalThis.LiquidGlass` chỉ cho phần app dùng: `create`, `slide`, `PRESETS`, `DEFAULTS`, `minFill`, `contrast`, `scene`, `SCENE_LABELS`, kiểu `Glass` (`set`, `setWallpaper`, `prefs`, `engine`, `frame`, `kick`, `destroy`)
- [X] T003 Nạp vendor trong `launcher/src/main.ts`: `import "./vendor/liquid-glass/liquid-glass.css"` sau `app.css`, rồi `liquid-glass.js`, `canh-nen.js` (side-effect import); `npm --prefix launcher run build` phải qua

---

## Phase 2: Foundational

**⚠️ CRITICAL**: chặn mọi user story

- [X] T004 Test trước trong `launcher/src-tauri/src/settings.rs` (`mod tests`): file không có `appearance` → mặc định; `mode` lạ → `glass`; `blur` ngoài 0–40 → kẹp; `wallpaper` rỗng → `nui` (theo `data-model.md` Appearance.mode, Appearance.blur, Appearance.wallpaper)
- [X] T005 Thêm `Appearance { mode, blur, wallpaper }` vào `Stored` với `#[serde(default)]`, `Settings::appearance()` (làm sạch khi đọc) và `Settings::set_appearance()` trong `launcher/src-tauri/src/settings.rs` (theo `data-model.md` Appearance.mode, Appearance.blur, Appearance.wallpaper); T004 qua
- [X] T006 Thêm lệnh `appearance_get`, `appearance_set` (lỗi ghi file chỉ `tracing::warn!` như `background_set`) trong `launcher/src-tauri/src/commands.rs`, đăng ký trong `launcher/src-tauri/src/main.rs` (contracts/appearance-ipc.md)
- [X] T007 [P] Thêm kiểu `Appearance`, `Caps` và `appearanceGet`, `appearanceSet`, `appearanceCaps` vào `launcher/src/lib/ipc.ts` (contracts/appearance-ipc.md)
- [X] T008 Tạo `launcher/src/lib/appearance.svelte.ts`: state `appearance` + `effective` (`"glass" | "flat"`); `startAppearance()` đọc `appearanceGet`, nếu `mode === "glass"` thì `LiquidGlass.create({ prefs: { ...PRESETS.chuan, blur }, host })` và `setWallpaper(LiquidGlass.scene(wallpaper))`; `stopAppearance()` gọi `destroy()`. Mặc định không đặt `data-lg` (phẳng) cho tới khi `create` chạy (research R2)
- [X] T009 Nối token trong `launcher/src/app.css`: map `--bg`, `--panel`, `--text`, `--muted`, `--border`, `--accent`, `--on-accent` vào nhóm "Nối với app" (`--lg-surface`, `--lg-text`, `--lg-accent`, …) cho sáng và tối; bỏ nền đặc của `body` khi `:root[data-lg]` (research R8)

**Checkpoint**: build qua, app vẫn chạy như 009 khi `mode = flat`

---

## Phase 3: User Story 1 - Dùng launcher với giao diện kính (Priority: P1) 🎯 MVP

**Goal**: mọi màn nằm trên hình nền nhiều mảng màu, các vùng là kính đúng lớp, chức năng không đổi

**Independent Test**: quickstart.md kịch bản 1–6, 15–18

- [X] T010 [US1] Dựng khung chung trong `launcher/src/App.svelte`: `div.wall` nền; `StatusBar` cố định trên cùng; dưới là khối flex chứa `main` cuộn (không nền đặc) bọc `div` nội dung làm `host` cho bộ kính; gọi `startAppearance()` trong `onMount` sau khi khung hiện, `stopAppearance()` khi gỡ (research R7, ky-thuat.md mục 5 "App cuộn trong khối riêng"). Đã làm theo `mockup-home.html` A1: cả trang cuộn, bar và rail `sticky`, host giữ `body` vì `.lg-fade-top` dùng `scroll(root)`
- [X] T011 [P] [US1] Đổi `launcher/src/components/StatusBar.svelte` thành `data-glass="bar"`, `position: sticky`/`fixed` trên cùng, nút trong bar dùng `lg-btn` (FR-019, contracts/glass-layers.md)
- [X] T012 [US1] Đổi `<nav>` trong `launcher/src/screens/Home.svelte` thành rail `data-glass="nav"`: 64 px chỉ icon, mở 108 px khi `:hover`/`:focus-within` với icon trên chữ dưới căn giữa; `aria-label` + `title` mỗi mục; `aria-current="page"` và chấm báo (hộp thư, lỗi tool chưa xem) thấy khi thu; chân cột là avatar chữ viết tắt + tên mở trang Tài khoản (FR-018, contracts/glass-layers.md "Rail")
- [X] T013 [US1] Thu/mở rail bằng `LiquidGlass.slide({ nav, main, change, glass })`, `change` đổi class rồi `flushSync()`; không `transition: width` trên nav; tắt chuyển động khi `html[data-lg-moving]` trong `launcher/src/screens/Home.svelte` (ky-thuat.md mục 5 "Thu / mở nav"). Đổi 2026-12-18 (người dùng chọn): rail cố định 76 px, icon trên chữ dưới, không mở rộng khi hover (mở rộng thì hoặc đẩy làm chữ xuống dòng lại, hoặc che trang)
- [X] T014 [US1] Làm trang `home` trong `launcher/src/screens/Home.svelte` thành lưới 6 cột ô `data-glass="pane"` theo `specs/011-liquid-glass-ui/mockup-home.html`: ô kết nối (tên máy, IP, nút số máy online mở danh sách), Hộp thư, Ổ mạng (chữ cái + tên), Công cụ ghim, Thông báo, công tắc (Chạy nền, Nhận file); ô không có dữ liệu/tính năng ẩn thì không render, lưới tự dồn (FR-020). Giữ nguyên handler và chữ hiện có (FR-014)
- [X] T015 [P] [US1] Gán `data-glass="pane"` cho khối nội dung và `lg-inner`/`lg-item`/`lg-btn`/`lg-field` cho phần trong khối ở `launcher/src/screens/Tools.svelte`, `Runs.svelte`, `Transfer.svelte`, `Drives.svelte`, `Rename.svelte`, `Pending.svelte` và trang `account` trong `Home.svelte` (contracts/glass-layers.md) — trang con nằm trong pane `.page` của `Home.svelte`; nút/ô nhập dùng token `--panel/--hover/--border` đổi theo `data-lg` trong `app.css` thay cho lớp `lg-btn`/`lg-field`
- [X] T016 [P] [US1] Gán lớp như T015 cho các màn luồng ngoài: `launcher/src/screens/Welcome.svelte`, `Register.svelte`, `ResetPassword.svelte`, `LoggingIn.svelte`, `Connecting.svelte`, `Checking.svelte`, `NotInstalled.svelte`, `Blocked.svelte`, `ErrorScreen.svelte`, `UpdateRequired.svelte` — bọc một lần ở `App.svelte` (`main.outer data-glass="pane"`), không sửa từng màn
- [X] T017 [P] [US1] Đổi thẻ con sang lớp tô nhẹ (không phải pane) trong `launcher/src/components/ToolCard.svelte`, `ToolGrid.svelte`, `DriveCard.svelte`, `TransferCard.svelte`, `PendingCard.svelte`, `ErrorPanel.svelte`, `PolicyList.svelte`, `RuleList.svelte`, `PeerList.svelte`, `NewPasswordForm.svelte` — "ngôn ngữ thẻ" (`--text` 4 %, viền 8 %, bo 14 px) thêm cho `PendingCard`, `PeerList`; các thẻ khác đã có hoặc là khối tô màu trạng thái
- [X] T018 [P] [US1] Đổi `launcher/src/components/ConfirmDialog.svelte`, `OfferDialog.svelte`, `UpdateDialog.svelte`, danh sách máy online bung ra và thông báo `.updated` trong `App.svelte` thành `data-glass="pop"`; giữ focus trap và Esc (US1 kịch bản 4) — danh sách máy online giữ bung trong ô trạng thái (người dùng đã duyệt), không thành `pop`
- [X] T019 [US1] Kiểm mỗi vùng tối đa một `lg-btn primary` và `--accent` từ `launcher.toml` vẫn áp cho nút chính/mục đang chọn ở cả kính và phẳng; sửa chỗ thừa trong các file đã đổi ở T011–T018 (FR-015, FR-016) — quy tắc `:has(.error-panel button.primary)` trong `app.css` hạ các nút chính khác cùng vùng; `TransferCard` không còn 2 nút chính khi bị ngắt
- [X] T020 [US1] Chạy quickstart.md kịch bản 1–6 và 15, 17 trên máy dev; chụp sáng/tối × cảnh `nui` và cảnh rối nhất; ghi lỗi lệch/trầy theo `references/loi-da-gap.md` của skill rồi sửa — 2026-12-19 qua CDP: 1, 2 (sáng/tối), 5 (`pop` trên `<dialog>` modal có `backdrop-filter`), 6 (0 rAF/10 s sau khi chấm online thôi lặp vô hạn), 15 (mô phỏng 200 %: sửa tràn ngang Ổ mạng/Đổi tên/Tài khoản, thanh trạng thái 1 dòng), 17 (accent `#f5c400`). 3 và 4 xem T041 (rail không mở rộng theo quyết định của người dùng)

**Checkpoint**: kính chạy trên mọi màn; MVP dùng được với mặc định

---

## Phase 4: User Story 2 - Máy yếu hoặc không có tăng tốc vẫn dùng tốt (Priority: P1)

**Goal**: tự về phẳng từ khung đầu khi không có tăng tốc, High Contrast, giảm trong suốt, bộ vẽ lỗi; bỏ chuyển động khi giảm chuyển động

**Independent Test**: quickstart.md kịch bản 11–14

- [X] T021 [P] [US2] Test trước trong `launcher/src/lib/appearance.test.ts` cho hàm thuần `decideMode(appearance, env, caps)`: mỗi điều kiện ở `data-model.md` "Chế độ hiệu lực" (mode flat, `!webgl`, `forcedColors`, `reducedTransparency`, `!caps.transparency_effects`, đã lỗi trong phiên) cho `flat` kèm lý do; còn lại `glass`
- [X] T022 [P] [US2] Tạo `launcher/src-tauri/src/appearance.rs` với `caps()`: Windows đọc build (≥ 22000 → `transparent_backdrop`) và `HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize\EnableTransparency` (thiếu = bật) qua `windows-sys`; nơi khác `transparent_backdrop: false`, `transparency_effects: true` (theo `data-model.md` Caps.transparent_backdrop, Caps.transparency_effects; research R6)
- [X] T023 [US2] Thêm lệnh `appearance_caps` trong `launcher/src-tauri/src/commands.rs`, đăng ký trong `launcher/src-tauri/src/main.rs`
- [X] T024 [US2] Viết `decideMode` và dò env trong `launcher/src/lib/appearance.svelte.ts`: WebGL2 bằng canvas tạm với `failIfMajorPerformanceCaveat: true` (huỷ ngay, `WEBGL_lose_context`), `matchMedia` cho `forced-colors: active`, `prefers-reduced-transparency: reduce`; `startAppearance()` chỉ `create` khi `decideMode` ra `glass`; T021 qua (research R2)
- [X] T025 [US2] Theo dõi đổi media query lúc chạy (High Contrast, giảm trong suốt) và áp lại; `forcedColors` bỏ cả hình nền trong `launcher/src/lib/appearance.svelte.ts` và `launcher/src/app.css` (`@media (forced-colors: active)` dùng màu hệ thống)
- [X] T026 [US2] Lắng `webglcontextlost` ở pha capture trên `document`; khi có, hoặc `glass.engine === "css"` sau `create`, thì `destroy()` và đặt cờ lỗi phiên (không ghi lựa chọn) trong `launcher/src/lib/appearance.svelte.ts` (research R3)
- [X] T027 [P] [US2] Bỏ chuyển động giao diện khi `prefers-reduced-motion: reduce` cho rail và chuyển trang trong `launcher/src/app.css` và `launcher/src/screens/Home.svelte` (FR-009)
- [X] T028 [US2] So DOM/thứ tự focus kính và phẳng giống hệt (Tab qua Trang chủ, Công cụ, một hộp thoại), rồi chạy quickstart.md kịch bản 11–14 — thứ tự Tab Trang chủ và Công cụ giống hệt giữa kính và phẳng; 13 (`forced-colors` giả lập: không kính, không nền), 14 (`data-reduce-motion` theo Windows và "Luôn bật"); 11, 12 dựa vào test `decideMode` (không đổi cài đặt Windows của người dùng)

**Checkpoint**: US1 + US2 đạt; có thể phát hành với lựa chọn mặc định

---

## Phase 5: User Story 3 - Tự chỉnh giao diện (Priority: P2)

**Goal**: mục "Giao diện" ở trang Tài khoản: Phẳng/Kính, độ mờ, nền (cảnh, Không ảnh, Trong suốt), Về mặc định; áp ngay, lưu theo máy

**Independent Test**: quickstart.md kịch bản 7–10, 16

- [X] T029 [P] [US3] Test trước trong `launcher/src/lib/appearance.test.ts`: độ đặc lớp phủ nền Trong suốt bằng `LiquidGlass.minFill` cho chữ sáng/tối trên nền trắng và đen đều ≥ 4,5:1; hằng số trong code không thấp hơn kết quả (research R5)
- [X] T030 [US3] Thêm `setAppearance(patch)` trong `launcher/src/lib/appearance.svelte.ts`: áp ngay (`glass.set({ blur })`, `setWallpaper(scene | {})`, tạo/huỷ bộ kính khi đổi Phẳng/Kính) rồi gọi `ipc.appearanceSet`; nền `transparent` → `data-wall="transparent"` trên `html`, `glass.set({ lens: false, panes: "solid", solid })` theo hằng ở T029 (theo `data-model.md` Appearance.mode, Appearance.blur, Appearance.wallpaper)
- [X] T031 [P] [US3] Tạo `launcher/src-tauri/tauri.windows.conf.json` đặt `"transparent": true` cho cửa sổ `main` (research R5)
- [X] T032 [US3] Trong `launcher/src-tauri/src/appearance.rs` thêm `apply_effects(window, &Appearance, &Caps)`: `transparent` + hỗ trợ → `set_effects(Mica)`, ngược lại `set_effects(None)`; gọi trong `appearance_set` (`commands.rs`), lúc khởi động và trong `show_main` (`main.rs`) sau khi dựng lại cửa sổ
- [X] T033 [US3] Thêm `html[data-wall="transparent"] { background: transparent }` (cả `body`, `.wall`) trong `launcher/src/app.css`
- [X] T034 [US3] Thêm mục "Giao diện" ở trang `account` trong `launcher/src/screens/Home.svelte`: chọn Phẳng/Kính (`lg-seg`), thanh kéo độ mờ 0–40, danh sách nền từ `LiquidGlass.SCENE_LABELS` + "Không ảnh" + "Trong suốt", nút "Về mặc định"; Kính bị tắt kèm câu giải thích khi `decideMode` ra flat do máy; Trong suốt bị tắt kèm câu giải thích khi `!caps.transparent_backdrop` (FR-010, US3 kịch bản 3, FR-013a). Thêm "Chuyển động": Theo Windows / Luôn bật / Tắt (`Appearance.motion`, người dùng chọn 2026-12-18; "Luôn bật" thắng `prefers-reduced-motion`)
- [ ] T035 [US3] Kiểm lỗ hổng R5: mở app với nền Trong suốt và nền cảnh, xem có khung lộ desktop lúc khởi động/mở lại từ khay; nếu có, áp fallback R5 (`"create": false`, dựng cửa sổ bằng code với `transparent` chỉ khi chọn Trong suốt, dựng lại khi đổi) trong `launcher/src-tauri/src/main.rs` và `tauri.windows.conf.json` — chưa kiểm được: màn hình chính có cửa sổ khác che launcher lúc chụp; cần người dùng nhìn lúc mở (cùng T041)
- [X] T036 [US3] Chạy quickstart.md kịch bản 7–10, 16 — 7 (Phẳng 1 ms, Kính 26 ms), 8 (`settings.json` giữ lựa chọn qua lần mở bản release), 9 (desktop tối), 10. 16 chưa kiểm bằng mắt

**Checkpoint**: cả 3 story đạt độc lập

---

## Phase 6: Polish & Cross-Cutting

- [X] T037 [P] Đo tương phản theo quickstart.md mục "Tương phản" (SC-001); sửa token trong `launcher/src/app.css` chỗ dưới 4,5:1 — probe điểm ảnh (`uicheck/contrast.mjs` trên G:): kính sáng/tối × neon/nui/không ảnh và phẳng sáng/tối × 6 màn, 0 chỗ dưới ngưỡng sau sửa (trước: chữ phụ 2–3,8:1 ở kính sáng)
- [X] T038 [P] Build bộ cài, đo kích thước và RAM launcher + WebView ở kính và phẳng; ghi vào `docs/spikes.md` mục 011 (SC-003, SC-004) — 5,45 MiB; launcher 11,1/11,2 MB; WebView2 258/331 MB (`docs/spikes.md` mục 011)
- [ ] T039 Đứng yên 10 s ở kính, xác nhận không vẽ khung (SC-005); chạy lại E2E 002–009 trên máy dev (SC-002) — SC-005 đạt (0 rAF/10 s); E2E 002–009 mới chạy thử phần chính, chưa đi lại đầy đủ
- [X] T040 `npm --prefix launcher test`, `npm --prefix launcher run check` (nếu có), `cargo test -p polym-launcher`, `cargo clippy` sạch — vitest 44/44, svelte-check 0, `cargo test -p polym-launcher` 7 đạt, clippy `-D warnings` và fmt sạch
- [ ] T041 Nhờ người dùng cuộn thử trên máy thật (SC-006); cập nhật `docs/handoff.md` mục 4h — chờ người dùng

---

## Dependencies & Execution Order

- Setup (T001–T003) → Foundational (T004–T009) → US1, US2, US3.
- US1 (T010–T020) là nền cho kiểm bằng mắt của US2/US3, nhưng US2 T021–T027 chỉ chạm `appearance.*`, `app.css`, Rust nên làm song song được với US1.
- US3 cần T010 (khung) và T024 (`decideMode`) cho T034; T029–T033 làm song song với US1.
- Polish sau cả 3 story.

Trong mỗi story: test trước (T021, T029) → logic → giao diện → kiểm quickstart.

## Parallel Example

```text
# US1 sau T010–T014:
T015 (màn trong Home), T016 (màn luồng ngoài), T017 (thẻ con), T018 (hộp thoại)

# US2 song song với US1:
T021 (test decideMode), T022 (caps Rust), T027 (reduced motion)

# US3:
T029 (test minFill), T031 (tauri.windows.conf.json)
```

## Implementation Strategy

1. MVP: Setup + Foundational + US1 → kính mọi màn với mặc định, kiểm bằng mắt, commit.
2. US2: tự về phẳng → đủ an toàn để phát hành.
3. US3: mục Giao diện + Trong suốt.
4. Polish: đo, tương phản, E2E, handoff. Commit sau mỗi task hoặc nhóm task.

## Notes

- Không sửa nội dung file vendor; chỉnh thông số qua `prefs`.
- FR-014: không đổi chữ, mã lỗi, handler; chỉ class/thuộc tính/CSS và bố cục rail + Trang chủ.
- Trình duyệt tự động không kết luận được độ mượt.
