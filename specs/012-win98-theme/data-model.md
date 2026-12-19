# Data Model: 012 giao diện Cổ điển

## Appearance (sửa, `settings.json` per-user)

| Trường | Kiểu | Đổi ở 012 |
|---|---|---|
| `mode` | `"glass" \| "flat" \| "classic"` | thêm `"classic"` |
| `blur` | 0–40 | không dùng khi `classic`, giữ nguyên giá trị |
| `wallpaper` | tên cảnh \| `"none"` \| `"transparent"` | không dùng khi `classic`, giữ nguyên giá trị |
| `motion` | `"system" \| "on" \| "off"` | áp dụng cho menu/hộp thoại cổ điển |
| `theme` | `"system" \| "light" \| "dark"` | chọn bảng màu sáng/tối của Cổ điển |

Quy tắc:
- `sanitize`: `mode` không thuộc ba giá trị → `"glass"` (mặc định 011).
- Bản cũ (≤ 0.2.5) đọc `"classic"` → `appearance` về mặc định nhờ `lenient`; các trường khác của settings không mất.

## Decision (sửa, chỉ trong bộ nhớ)

`{ mode: "glass" } | { mode: "flat"; reason } | { mode: "classic" }`

| Lựa chọn | Máy bị chặn kính (GPU, High Contrast, giảm trong suốt, lỗi) | Kết quả |
|---|---|---|
| glass | không | glass |
| glass | có | flat + lý do |
| flat | bất kỳ | flat (`user` hoặc lý do máy) |
| classic | bất kỳ | classic |

## Frame (mới, hằng số)

`FRAME: Record<Mode, "custom" | "native">` — 012: `{ glass: "custom", flat: "custom", classic: "custom" }`.
Đổi một giá trị sang `"native"` là chuyển kiểu đó về khung hệ điều hành (phương án B), xem
[contracts/window-frame.md](contracts/window-frame.md).

## Caps (sửa, lệnh `appearance_caps`)

Thêm `native_resize: bool` — `true` khi hệ điều hành tự cho kéo mép cửa sổ không viền (Windows), `false` thì UI vẽ
`ResizeEdges`. Chỉ thêm nếu spike T002 cho thấy Fedora cần (T013).

## Mục điều hướng (tách ra, `lib/nav.ts`)

`{ id, label, icon, classicIcon, on, dot }` — cùng danh sách và điều kiện `on` như `Home.svelte` của 011 (home, tools,
runs, transfer, approve, drives, rename) + `account`. Rail (glass/flat) và menu chính / thanh tác vụ (classic) đọc chung.

## Bảng màu Cổ điển (token CSS)

Xem [contracts/classic-ui.md](contracts/classic-ui.md). Hai bộ: sáng, tối; High Contrast dùng màu hệ thống.
