# Implementation Plan: Dọn giao diện launcher bằng unslop-anything

**Branch**: `009-unslop-ui` | **Date**: 2026-12-15 | **Spec**: [spec.md](spec.md)

**Input**: Feature specification from `/specs/009-unslop-ui/spec.md`

## Summary

Chạy skill `unslop-anything` trên `launcher/src` theo 4 bước: `chart` (hồ sơ dự án), `review` (chẩn đoán có
điểm), `treat` (sửa theo hướng đã duyệt), `follow-up` (điểm sau). Đợt đầu: luồng lần đầu và Trang chủ. Kiểm trên bản
`tauri dev` qua cổng CDP của WebView2, dựng từng trạng thái màn bằng cách phát sự kiện `state-changed` giả từ trang
(research R3). Không đổi Rust, không đổi `ipc.ts`, không thêm dependency. Chỉ sửa CSS, markup và chuỗi chữ trong
`launcher/src/`.

## Technical Context

**Language/Version**: TypeScript 5, Svelte 5 (runes), CSS thuần trong `app.css` và `<style>` của từng component

**Primary Dependencies**: Có sẵn: `@lucide/svelte`, `@tauri-apps/api`. Công cụ ngoài repo: skill `unslop-anything`
(`detect.js`, `record.js`, `dom-probe.js`), `playwright-core` cài trong scratchpad (không vào `package.json`)

**Storage**: File markdown/JSON trong `.unslop-anything/` (chart, config, visits, wiring)

**Testing**: `npm --prefix launcher test` (vitest), `npm --prefix launcher run check` (svelte-check), detector chạy
lại, `record.js --check`, kiểm tay qua CDP

**Target Platform**: Windows 10/11, WebView2; cửa sổ mặc định 960×640, tối thiểu 800×560. Fedora (WebKitGTK) chỉ
kiểm từ mã

**Project Type**: desktop-app (Tauri 2)

**Performance Goals**: Không đổi; không thêm animation chạy liên tục

**Constraints**: Hiến chương I: bộ cài ≤ 15 MB, RAM launcher idle ≤ 80 MB, đo WebView2 mỗi PR đổi giao diện.
Hiến chương VIII: tiếng Việt đời thường, một hành động chính mỗi màn, lỗi có "Thử lại" và "Copy thông tin gửi
admin". Không đổi logic, điều hướng, `--accent`, font khi chưa hỏi

**Scale/Scope**: Đợt 1: 7 màn (Checking, Welcome, Register, LoggingIn, Connecting, Pending, Home) và 5 component
(StatusBar, ErrorPanel, PendingCard, PolicyList, NewPasswordForm), cùng `app.css`. Đợt 2: 6 màn còn lại

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá |
|---|---|
| I. Nhẹ | Đạt. Không thêm dependency vào bộ cài; `playwright-core` chỉ ở scratchpad. FR-015 đo RAM và bộ cài trước PR. |
| II. Đặc quyền tối thiểu | Không liên quan. Không đụng helper hay UAC. |
| III. PAT chỉ trên server | Không liên quan. |
| IV. Danh tính = NetBird | Không liên quan. Không đổi luồng đăng nhập. |
| V. Chỉ qua VPN | Không liên quan. Cổng CDP 9222 chỉ mở lúc test trên máy dev (đã ghi ở handoff). |
| VI. Nguồn cài đáng tin | Không liên quan. |
| VII. Tra `/netbird-docs` | Không liên quan. Không gọi NetBird mới. |
| VIII. Người không rành máy | Trung tâm của feature. Mọi chữ viết lại vẫn tiếng Việt; ErrorPanel giữ đủ 3 thành phần; contract `ui-screens.md` các feature trước là chuẩn đối chiếu (R5). |
| IX. Windows trước | Đạt. Kiểm Windows; Fedora chỉ kiểm từ mã và ghi "Not checked". |
| X. Test-first phần rủi ro | Không có phần rủi ro mới. Test hiện có (`messages.test.ts`, ...) phải giữ xanh; chữ đổi trong `messages.ts` thì sửa test cùng lúc. |

Kết quả: đạt, không cần Complexity Tracking.

Sau Phase 1: không đổi. Contract mới chỉ là quy ước quy trình (`contracts/`), không thêm giao diện ra ngoài.

## Project Structure

### Documentation (this feature)

```text
specs/009-unslop-ui/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── review-protocol.md   # các bước, cổng duyệt, điều không được đổi
│   └── screen-states.md     # payload giả để dựng từng màn qua CDP
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
.unslop-anything/
├── chart.md
├── config.json              # ignoreRules đã chấp nhận
├── wiring.json              # record.js ghi
└── visits/<YYYY-MM-DD-HHmm>-<scope>.md

launcher/src/
├── app.css                  # biến màu, chữ, khoảng cách dùng chung (sửa trước)
├── App.svelte               # không đổi logic chọn màn
├── components/              # StatusBar, ErrorPanel, PendingCard, PolicyList, NewPasswordForm
├── screens/                 # Checking, Welcome, Register, LoggingIn, Connecting, Pending, Home
└── lib/messages.ts          # chuỗi lỗi dùng chung (sửa chữ tại đây)

launcher/tests/messages.test.ts   # cập nhật nếu chuỗi đổi
```

**Structure Decision**: Không tạo thư mục mã mới. Sửa tại chỗ trong `launcher/src/`. Dữ liệu của skill nằm ở
`.unslop-anything/` gốc repo và được commit (trừ `wiring.json` nếu chứa đường dẫn tuyệt đối, xem R6).

## Complexity Tracking

Không có vi phạm.
