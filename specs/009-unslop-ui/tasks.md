---

description: "Task list for 009-unslop-ui"
---

# Tasks: Dọn giao diện launcher bằng unslop-anything

**Input**: Design documents from `/specs/009-unslop-ui/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Không viết test mới (spec không yêu cầu). Mỗi lượt sửa chạy bộ kiểm R7
([contracts/review-protocol.md](contracts/review-protocol.md) "Kết quả mỗi lượt sửa") rồi commit.

**Organization**: Theo user story. US2 (chart) làm trước US1 (review) dù cùng P1, vì review đọc chart.

`<skill>` = `C:\Users\nphan\.claude\skills\unslop-anything`. `<scratch>` = thư mục scratchpad của phiên.

## Format: `[ID] [P?] [Story] Description`

---

## Phase 1: Setup

- [X] T001 Ghi mốc trước khi sửa vào `specs/009-unslop-ui/baseline.md`: số test đạt của `npm --prefix launcher test`, số lỗi của `npm --prefix launcher run check`, kích thước bộ cài 007 (5,42 MiB) và RAM 007 (9,2 MB)
- [X] T002 [P] Chạy `node <skill>/scripts/detect.js launcher/src --json`, lưu kết quả vào `<scratch>/detect-before.json`, so với research R8 và ghi lệch (nếu có) vào `specs/009-unslop-ui/baseline.md`
- [X] T003 [P] Cài `playwright-core` trong `<scratch>` và viết `<scratch>/cdp.mjs`: nối `connectOverCDP("http://127.0.0.1:9222")`, hàm `emit(event, payload)` theo [contracts/screen-states.md](contracts/screen-states.md), hàm chụp ảnh, hàm chạy `<skill>/scripts/dom-probe.js`, thoát bằng `process.exit` (không `browser.close()`)

---

## Phase 2: Foundational

**Purpose**: Bản dev chạy được và dựng được từng màn. Chặn US1, US3, US4.

- [X] T004 Thoát Polym đã cài, chạy `npm --prefix launcher run helper`, rồi chạy nền `tauri dev` với `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS="--remote-debugging-port=9222"` theo quickstart §1
- [X] T005 Kiểm research R3 bằng `<scratch>/cdp.mjs`: phát `state-changed` với Snapshot gốc của [contracts/screen-states.md](contracts/screen-states.md) và xem màn có đổi không. Ghi kết quả (đạt, hoặc lỗi quyền emit và fallback) vào mục R3 của `specs/009-unslop-ui/research.md`
- [X] T006 Chụp ảnh "trước" cho 7 màn và màn Error theo bảng biến thể của [contracts/screen-states.md](contracts/screen-states.md), ở 960×640 và 800×560, sáng và tối, lưu vào `<scratch>/before/<màn>-<rộng>-<sáng|tối>.png`

**Checkpoint**: Có ảnh "trước" cho mọi màn dựng được; màn không dựng được đã ghi.

---

## Phase 3: User Story 2 - Hồ sơ dự án (Priority: P1)

**Goal**: `.unslop-anything/chart.md` ghi bối cảnh cố định để review không hỏi lại.

**Independent Test**: Chart đủ các trường `data-model.md` Chart, dưới một trang, khớp `launcher/src/app.css` và `App.svelte`.

- [X] T007 [US2] Viết `.unslop-anything/chart.md` từ mã theo `data-model.md` Chart.Stack, Chart.Platforms (phạm vi thu hẹp của research R1), Chart.Visits, Chart.Top tasks, Chart.Users and context, Chart.Brand (research R4: `--accent` do `launcher.toml` đặt), Chart.Off limits
- [X] T008 [US2] Hỏi chủ dự án tối đa 4 câu mã không trả lời được (việc chính, phần nào là thương hiệu, vùng không đụng), cập nhật `.unslop-anything/chart.md`; ghi các bề rộng 375/768/1280/1920 vào Chart.Accepted kèm lý do và ngày
- [X] T009 [US2] Tạo `.unslop-anything/config.json` theo `data-model.md` Config.ignoreRules, chỉ với rule đã có ở Chart.Accepted; commit `.unslop-anything/`

**Checkpoint**: Chart đã commit.

---

## Phase 4: User Story 1 - Chẩn đoán đợt 1 (Priority: P1) 🎯 MVP

**Goal**: Visit `first-run-home` có điểm /24 cho 7 màn trong phạm vi.

**Independent Test**: Visit có 7 màn, 6 chiều có lý do, mọi phát hiện có `file:line`, mục Not checked (spec SC-001).

- [X] T010 [P] [US1] Đọc luồng lần đầu theo ba kiểu người dùng (lần đầu; quay lại vội, chỉ bàn phím; chữ lớn và trình đọc màn hình) trên `launcher/src/screens/Checking.svelte`, `Welcome.svelte`, `Register.svelte`, `LoggingIn.svelte`, `Connecting.svelte`, `Pending.svelte` và ảnh T006; ghi nháp vào `<scratch>/review-notes.md`
- [X] T011 [P] [US1] Như T010 cho `launcher/src/screens/Home.svelte`, `launcher/src/components/StatusBar.svelte`, `ErrorPanel.svelte`, `PendingCard.svelte`, `PolicyList.svelte`, `NewPasswordForm.svelte`
- [X] T012 [US1] Đối chiếu từng kết quả detector của research R8 trong ngữ cảnh (`StatusBar.svelte:50`, `:56`, `Home.svelte:325`); `PeerList.svelte:135` để đợt 2. Ghi kết luận phát hiện hoặc bỏ qua kèm lý do vào `<scratch>/review-notes.md`
- [X] T013 [US1] Chạy `dom-probe.js` qua `<scratch>/cdp.mjs` trên từng màn dựng được (sáng và tối): tên control, kích thước đích, tương phản, chữ bị cắt, tràn ngang, nghĩa chỉ bằng màu, tooltip; ghi vào `<scratch>/review-notes.md`
- [X] T014 [US1] Tab qua từng màn dựng được, ghi thứ tự focus và chỗ không thấy focus vào `<scratch>/review-notes.md`
- [X] T015 [US1] Viết visit `.unslop-anything/visits/<YYYY-MM-DD-HHmm>-first-run-home.md` theo `data-model.md` Visit (tên, không ghi đè) và `data-model.md` Phát hiện (Vị trí, Mức, Mô tả, Cách sửa); chấm 6 chiều, dấu `~` cho màn chỉ kiểm từ mã; Performance "Not profiled."; Ask first gồm câu hỏi nhãn "Đây là tôi" và contract `specs/002-register-and-approve/contracts/` (research R5)
- [X] T016 [US1] Commit visit; trình chủ dự án bản chẩn đoán và danh sách Ask first

**Checkpoint**: MVP xong. Dừng ở đây được: chủ dự án có chẩn đoán và điểm.

---

## Phase 5: User Story 3 - Sửa theo hướng đã duyệt (Priority: P2)

**Goal**: Sửa phạm vi đợt 1, không mất wiring, không đụng vùng "Không được đổi" của [contracts/review-protocol.md](contracts/review-protocol.md).

**Independent Test**: `record.js --check` `exit 0` (hoặc mục thiếu đã vào Ask first); test và check bằng mốc T001 (spec SC-004, SC-007).

- [X] T017 [US3] Xếp ca (nặng, nhẹ, khoẻ) theo `<skill>/reference/treatment.md`; ca nặng viết hướng sửa 5 dòng (`data-model.md` Hướng sửa) vào cuối visit T015 và **chờ chủ dự án duyệt** trước T019; ca nhẹ ghi danh sách phát hiện sẽ sửa
- [X] T018 [US3] Chạy `node <skill>/scripts/record.js` cho mọi file trong phạm vi plan (Scale/Scope), tạo `.unslop-anything/wiring.json`; xử lý đường dẫn tuyệt đối theo research R6
- [X] T019 [US3] Lượt 1, biến dùng chung trong `launcher/src/app.css` (màu, khoảng cách, cỡ chữ, focus ring) theo hướng đã duyệt; không đổi `--accent` mặc định và font khi chưa hỏi. Bộ kiểm R7, commit
- [X] T020 [P] [US3] Lượt 2a, `launcher/src/components/StatusBar.svelte` (gồm kết luận T012 về chấm trạng thái và chữ hoa giãn chữ). Bộ kiểm R7, commit
- [X] T021 [P] [US3] Lượt 2b, `launcher/src/components/ErrorPanel.svelte`; giữ đủ câu giải thích, "Thử lại", "Copy thông tin gửi admin" (hiến chương VIII). Bộ kiểm R7, commit
- [X] T022 [P] [US3] Lượt 2c, `launcher/src/components/PendingCard.svelte`, `PolicyList.svelte`, `NewPasswordForm.svelte`. Bộ kiểm R7, commit
- [X] T023 [US3] Lượt 3a, `launcher/src/screens/Checking.svelte`, `LoggingIn.svelte`, `Connecting.svelte`. Bộ kiểm R7, commit
- [X] T024 [US3] Lượt 3b, `launcher/src/screens/Welcome.svelte`, `Register.svelte`. Bộ kiểm R7, commit
- [X] T025 [US3] Lượt 3c, `launcher/src/screens/Pending.svelte`. Bộ kiểm R7, commit
- [X] T026 [US3] Lượt 3d, `launcher/src/screens/Home.svelte` (gồm `Home.svelte:325`); không đổi thứ tự, tên mục điều hướng và công tắc. Bộ kiểm R7, commit
- [X] T027 [US3] Chuỗi lỗi đổi trong lượt nào thì sửa ở `launcher/src/lib/messages.ts` và cập nhật `launcher/tests/messages.test.ts` cùng commit; ghi mỗi chuỗi vào danh sách Rewritten (spec FR-010)
- [X] T028 [US3] Theo câu trả lời của chủ dự án ở T016: sửa `specs/002-register-and-approve/contracts/` theo nhãn "Đây là tôi", hoặc trả nhãn về "Đây là tôi – Duyệt" trong màn tương ứng
- [X] T029 [US3] Chạy `node <skill>/scripts/record.js --check`; mục thiếu thì khôi phục hoặc ghi vào Ask first kèm lý do

**Checkpoint**: Mọi lượt đã commit, wiring đạt.

---

## Phase 6: User Story 4 - Kiểm trên bản chạy thật (Priority: P2)

**Goal**: Điểm "sau" có bằng chứng từ bản dev.

**Independent Test**: Visit follow-up có 6 dòng `<chiều> <trước> -> <sau>` (spec SC-002).

- [X] T030 [US4] Khởi động lại bản dev (T004), chụp ảnh "sau" cùng trạng thái, cùng kích thước, cùng chế độ như T006 vào `<scratch>/after/`
- [X] T031 [P] [US4] Tab, Enter, Space, Esc qua từng màn đã sửa ở 960 và 800 px; mọi điểm dừng có focus thấy được, theo thứ tự đọc (spec SC-005)
- [X] T032 [P] [US4] Zoom 200% từng màn đã sửa; không chữ hay nút bị cắt hoặc chồng (spec SC-006)
- [X] T033 [P] [US4] `dom-probe.js` ở giao diện tối và sáng: tương phản ≥ 4.5:1 chữ thường, ≥ 3:1 chữ lớn và icon, với `--accent` mặc định `#2f6fed` (research R4)
- [X] T034 [US4] Chạy lại `detect.js launcher/src --json`; so với `<scratch>/detect-before.json`, không có phát hiện mới ngoài Chart.Accepted
- [X] T035 [US4] Nhờ một sub-agent chỉ xem ảnh "sau" và mô tả một câu của sản phẩm, hỏi màn nào trông như của sản phẩm khác; sửa một lượt theo kết quả, chụp xác nhận một lần
- [X] T036 [US4] Viết visit follow-up `.unslop-anything/visits/<YYYY-MM-DD-HHmm>-first-run-home.md` theo `data-model.md` Visit: điểm trước → sau, Rewritten, Not checked (màn không dựng được, Fedora, hiệu năng); commit

**Checkpoint**: Đợt 1 xong; tổng tăng ≥ 4, không chiều nào giảm.

---

## Phase 7: User Story 5 - Đợt sau (Priority: P3)

**Goal**: Các màn còn lại qua cùng quy trình, mỗi đợt một visit.

**Independent Test**: Mỗi đợt có visit review và follow-up riêng; mục Chart.Accepted không bị báo lại.

- [ ] T037 [US5] Thêm biến thể Snapshot và `tools-changed`, `transfers-changed`, `drives-changed` cần cho các màn đợt 2 vào `specs/009-unslop-ui/contracts/screen-states.md`
- [ ] T038 [P] [US5] Review scope `tools-runs`: `launcher/src/screens/Tools.svelte`, `Runs.svelte`, `launcher/src/components/ToolGrid.svelte`, `ToolCard.svelte`, `ToolIcon.svelte`; visit theo `data-model.md` Visit
- [ ] T039 [P] [US5] Review scope `transfer`: `launcher/src/screens/Transfer.svelte`, `launcher/src/components/PeerList.svelte` (gồm `PeerList.svelte:135`), `TransferCard.svelte`, `OfferDialog.svelte`
- [ ] T040 [P] [US5] Review scope `drives-rename-update`: `launcher/src/screens/Drives.svelte`, `Rename.svelte`, `UpdateRequired.svelte`, `launcher/src/components/DriveCard.svelte`, `RuleList.svelte`, `UpdateDialog.svelte`, `ConfirmDialog.svelte`
- [ ] T041 [US5] Mỗi scope: lặp T017–T036 sau khi chủ dự án duyệt hướng sửa của scope đó

---

## Phase 8: Polish & Cross-Cutting

- [ ] T042 Build bộ cài (`npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`), đo kích thước và RAM launcher idle, WebView2 theo `specs/002-register-and-approve/quickstart.md` mục 4; ghi vào `docs/spikes.md` mục "E2E của 009" (spec SC-008, hiến chương I)
- [ ] T043 [P] Cập nhật `docs/handoff.md`: thay mục 4f bằng mục 009 (trạng thái, việc còn lại, đợt nào xong)
- [ ] T044 Đánh dấu task trong `specs/009-unslop-ui/tasks.md`; hỏi chủ dự án trước khi push nhánh và mở PR `009-unslop-ui` → `master`

---

## Dependencies & Execution Order

- Setup (T001–T003) → Foundational (T004–T006) → US2 (T007–T009) → US1 (T010–T016) → US3 (T017–T029) → US4 (T030–T036) → US5 (T037–T041) → Polish (T042–T044).
- US1 chạy được không cần US2 (skill suy từ mã), nhưng làm US2 trước để review không báo lại ngoại lệ.
- US3 chặn bởi duyệt hướng sửa ở T017 (cổng của chủ dự án).
- US4 cần US3 xong. US5 cần US2 (chart) và nên sau US4 (quy trình đã chạy trơn).
- Trong US3: T019 trước T020–T022; T020–T022 song song; các lượt màn T023–T026 tuần tự (dùng chung bản dev để kiểm).

## Parallel Example

```text
Setup:   T002 và T003 cùng lúc.
US1:     T010 và T011 cùng lúc (khác file), rồi T012–T014.
US3:     T020, T021, T022 cùng lúc sau T019.
US4:     T031, T032, T033 cùng lúc sau T030.
US5:     T038, T039, T040 cùng lúc (chỉ review, không sửa).
```

## Implementation Strategy

1. MVP = Setup + Foundational + US2 + US1: có chart và bản chẩn đoán có điểm. Dừng, trình chủ dự án.
2. Sau khi duyệt: US3 theo lượt nhỏ, mỗi lượt một commit, lùi lại được.
3. US4 đo điểm sau; đạt SC-002 thì đóng đợt 1.
4. US5 từng scope một, mỗi scope một vòng review → duyệt → sửa → follow-up.
5. Polish trước khi hỏi mở PR.
