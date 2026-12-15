# Data model: 009-unslop-ui

Không có dữ liệu runtime mới. Các thực thể dưới đây là file của quy trình, nằm ở `.unslop-anything/`.

## Chart (`chart.md`)

| Trường | Nội dung | Ràng buộc |
|---|---|---|
| Stack | Tauri 2, Svelte 5, TypeScript 5 | |
| Platforms | Windows desktop 800–960 px, sáng/tối; Fedora chỉ từ mã | Ghi phạm vi thu hẹp (R1) |
| Visits | `on` | |
| Top tasks | Kết nối vào mạng (Welcome → Connecting → Home); mở ổ mạng/công cụ từ Home; xử lý lỗi | 1–3 mục |
| Users and context | Nhân viên văn phòng không rành máy, Windows, chuột và bàn phím | |
| Brand | `--accent` mặc định `#2f6fed`, admin đổi qua `launcher.toml` (R4); Segoe UI | |
| Accepted | Dấu hiệu giữ lại, lý do, người quyết, ngày | Mỗi mục detector cũng vào `config.json` |
| Off limits | `App.svelte` logic chọn màn, `lib/ipc.ts`, `src-tauri/` | |

Dưới một trang. Cập nhật chỉ các dòng lệch với mã hiện tại.

## Config (`config.json`)

`{ "ignoreRules": [<rule-id>], "ignorePaths": [<path>] }`. Chỉ thêm rule khi chart có mục Accepted tương ứng.

## Visit (`visits/<YYYY-MM-DD-HHmm>-<scope>.md`)

Định dạng báo cáo của skill (`reference/report.md`): Verdict, Stack, Reviewed, Score, Performance, các mục theo mức,
Worth keeping, Not checked; sau treat thêm Rewritten; follow-up thêm dòng `<chiều> <trước> -> <sau>`.

- Scope slug đợt 1: `first-run-home`. Đợt 2: `tools-runs`, `transfer`, `drives-rename-update` (không kết thúc bằng số).
- Không ghi đè; trùng tên thì thêm `-2`, `-3`.

## Phát hiện (trong visit)

| Trường | Ràng buộc |
|---|---|
| Vị trí | `file:line` trong `launcher/src/` |
| Mức | Critical, Noticeable, Minor, Ask first |
| Mô tả | Mã hiện làm gì, ai bị ảnh hưởng |
| Cách sửa | Cụ thể |

Vòng đời: mở → đã sửa (visit treat) | chấp nhận giữ (chart Accepted) | chờ hỏi (Ask first).

## Wiring (`wiring.json`)

Do `record.js` ghi trước lượt sửa đầu. `record.js --check` trả `exit 2` khi thiếu mục. Mỗi mục thiếu: khôi phục,
hoặc ghi vào Ask first kèm lý do.

## Hướng sửa (trong visit treat)

5 dòng theo `reference/treatment.md` của skill. Ca nặng: chờ chủ dự án duyệt trước lượt sửa đầu.
