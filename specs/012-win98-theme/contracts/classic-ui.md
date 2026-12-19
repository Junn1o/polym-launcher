# Contract: giao diện Cổ điển

## Thuộc tính gốc

- `html[data-look="classic"]` khi `decision.mode === "classic"`; không có thuộc tính ở glass/flat.
- `data-theme` (light/dark) và `data-reduce-motion` của 011 giữ nguyên ý nghĩa.
- Mọi luật CSS cổ điển nằm trong `src/styles/classic.css`, bắt đầu bằng `:root[data-look="classic"]`.

## Token

| Token | Sáng | Tối |
|---|---|---|
| `--c-face` | `#c0c0c0` | `#3a3a3a` |
| `--c-light` | `#ffffff` | `#5c5c5c` |
| `--c-shadow` | `#808080` | `#1e1e1e` |
| `--c-dark` | `#000000` | `#000000` |
| `--c-field` | `#ffffff` | `#202020` |
| `--c-text` | `#000000` | `#ececec` |
| `--c-select` / `--c-select-text` | `#000080` / `#ffffff` | `#2a4a8a` / `#ffffff` |
| `--c-title` | `#000080 → #1060a8` | `#0a246a → #2a5aa0` |
| `--c-title-off` | `#606060 → #808080` | `#2a2a2a → #444444` |
| `--c-tip` | `#ffffe1` chữ đen | `#3a3a20` chữ `#ececec` |

Số cuối cùng chốt bằng probe tương phản (research R4). Màu nhấn admin thay `--c-select` và đầu `--c-title` chỉ khi chữ
trắng đạt ≥ 4,5:1.

## Thành phần sẵn có → dáng cổ điển (chỉ CSS)

| Sẵn có | Dáng cổ điển |
|---|---|
| `button`, `.primary` | nổi khối 2 lớp viền; nhấn = đảo viền + lệch chữ 1 px; nút mặc định viền đen thêm 1 px |
| `input`, `select`, `textarea`, danh sách | lõm 2 lớp, nền `--c-field` |
| khối nội dung `data-glass="pane"` | khung nhóm: viền khắc 2 px, tiêu đề (`h2`/`.w-head`) cắt ngang viền trên |
| tab (Gửi file, Đang chạy) | tab nối liền thân, tab chọn cao hơn 2 px |
| `role="switch"` | ô chọn vuông 13 px có dấu ✓ điểm ảnh |
| thanh tiến trình | khối `--c-select` rời nhau |
| `data-glass="pop"` (hộp thoại, thông báo) | cửa sổ con: thanh tiêu đề xanh + nút Đóng, nút xếp đáy phải |
| thanh cuộn | `::-webkit-scrollbar` 16 px: rãnh caro, khối kéo nổi, nút mũi tên hai đầu |
| focus | `outline: 1px dotted` lệch vào trong 3 px |
| `title`/chú thích | nền `--c-tip` viền đen 1 px |

## Component mới (chỉ render khi classic)

| Component | Vai trò | A11y / bàn phím |
|---|---|---|
| `Taskbar` | đáy cửa sổ, cao 28 px: nút "Polym", một nút cho mỗi màn đã mở (màn đang xem lún; nút × đóng màn, trừ Trang chủ), vùng thông báo (icon kết nối, đồng hồ HH:MM, nút cập nhật nếu có) | `role="toolbar"`, `aria-label="Thanh tác vụ"` |
| `StartMenu` | mở phía trên nút "Polym": dải dọc chữ "Polym" bên trái, mục theo `lib/nav.ts`, gạch ngang, "Thoát" | `role="menu"`/`menuitem`; ↑↓ Home End, Enter, Esc trả focus; bấm ngoài đóng |
| `MenuBar` | dưới thanh tiêu đề: File (Làm mới khi màn có, Ngắt kết nối, Thoát), Menu (các màn), Trợ giúp (Phiên bản x.y.z — vô hiệu; không có "Copy thông tin gửi admin" vì lệnh đó cần một mã lỗi, chỉ có trong khung lỗi) | `role="menubar"`; Alt bật gạch chân; ←→ giữa menu, ↑↓ trong menu |
| `WindowButtons` | 3 nút cửa sổ (cả ba kiểu, xem window-frame.md) | `aria-label` tiếng Việt |

Thanh tiêu đề ở Cổ điển: icon Polym 16 px + "Polym – <tên màn>" (tên từ `lib/nav.ts`; luồng ngoài dùng tên màn của
luồng). Thông tin trạng thái kết nối, ổ mạng, phiên bản, nút cập nhật của `StatusBar` chuyển xuống vùng thông báo của
`Taskbar` và chú thích của icon; tông `warning`/`error` hiện bằng icon vùng thông báo + nút "Sửa" giữ nguyên chữ.

## Bố cục

```text
┌ thanh tiêu đề (StatusBar, kéo được) ─────────── _ □ × ┐
│ File  Menu  Trợ giúp              (MenuBar)            │
├────────────────────────────────────────────────────────┤
│ nội dung màn (cuộn bên trong, khung nhóm)              │
├────────────────────────────────────────────────────────┤
│ [Polym] [■ Trang chủ]                ◈  12:34 (Taskbar)│
└────────────────────────────────────────────────────────┘
```

Rail trái của 011 không render. Hẹp < 720 px hoặc 200 %: nút màn đang mở chỉ còn icon, chữ ở chú thích.
