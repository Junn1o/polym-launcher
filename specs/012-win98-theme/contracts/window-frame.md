# Contract: khung cửa sổ tự vẽ

## Cấu hình

- `tauri.conf.json`, `tauri.windows.conf.json`: cửa sổ `main` có `"decorations": false`. Giữ `transparent: true` trên
  Windows (nền Trong suốt của 011), `shadow` mặc định.
- `capabilities/main.json` và `main.json.in` thêm: `core:window:allow-start-dragging`, `core:window:allow-minimize`,
  `core:window:allow-toggle-maximize`, `core:window:allow-close`, `core:window:allow-is-maximized`,
  `core:window:allow-start-resize-dragging`. Phương án B về sau thêm `core:window:allow-set-decorations`.

## Bảng FRAME (`lib/appearance.ts`)

```ts
export const FRAME: Record<Mode, "custom" | "native"> = { glass: "custom", flat: "custom", classic: "custom" };
```

- `apply()` đọc `FRAME[decision.mode]`. Khác giá trị đang dùng thì gọi `getCurrentWindow().setDecorations(frame ===
  "native")` (chỉ cần khi có ít nhất một `"native"`; hôm nay không gọi).
- `StatusBar` nhận `frame` và chỉ vẽ vùng kéo + `WindowButtons` khi `"custom"`.

## Thanh tiêu đề (`StatusBar` khi `custom`)

| Hành vi | Cách |
|---|---|
| Kéo cửa sổ | phần tử nền của thanh có `data-tauri-drag-region`; nút, link, chữ chọn được không có |
| Nhấp đúp | Tauri tự phóng to / thu về trên vùng kéo |
| Thu nhỏ | `minimize()` |
| Phóng to / thu về | `toggleMaximize()`; icon theo `isMaximized()` cập nhật ở sự kiện `onResized` |
| Đóng | `close()` → `CloseRequested` sẵn có (ẩn xuống khay), không đổi hành vi |
| Bàn phím | 3 nút là `<button>` có `aria-label` "Thu nhỏ", "Phóng to"/"Thu về", "Đóng"; Alt+F4, Win+mũi tên do hệ điều hành |
| Đổi cỡ | Windows: mép của hệ điều hành; Fedora: `ResizeEdges` (8 dải 6 px gọi `startResizeDragging`) nếu spike T002 cho thấy cần, bật khi `appearance_caps().native_resize === false`; ẩn khi phóng to |

Ở kiểu phẳng/kính, nút cửa sổ theo phong cách 011 (icon lucide, hover nền nhạt, nút Đóng hover đỏ). Ở Cổ điển: nút nổi
khối 16×14 px trên thanh tiêu đề xanh.
