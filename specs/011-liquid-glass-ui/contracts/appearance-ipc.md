# Contract: lệnh Tauri cho giao diện

Thêm vào `launcher/src-tauri/src/commands.rs`, đăng ký trong `main.rs`, bọc trong `launcher/src/lib/ipc.ts`.

## `appearance_get() -> Appearance`

Trả lựa chọn đã lưu (đã làm sạch). Không lỗi.

```json
{ "mode": "glass", "blur": 12, "wallpaper": "nui" }
```

## `appearance_set(appearance: Appearance) -> ()`

Lưu vào `settings.json` và áp hiệu ứng cửa sổ: `wallpaper == "transparent"` và máy hỗ trợ → `set_effects(Mica)`,
ngược lại → `set_effects(None)`. Lỗi ghi file chỉ ghi log `warn` (như `background_set`), lựa chọn vẫn có hiệu lực tới
lúc thoát. Phía web áp thay đổi lên giao diện ngay, không chờ lệnh này.

## `appearance_caps() -> Caps`

```json
{ "transparent_backdrop": true, "transparency_effects": true }
```

## Áp hiệu ứng khi dựng lại cửa sổ

`show_main` (cửa sổ dựng lại sau khi chạy nền) và lúc khởi động gọi cùng hàm áp hiệu ứng theo lựa chọn đã lưu.

## Ánh xạ trong `ipc.ts`

```ts
appearanceGet: () => invoke<Appearance>("appearance_get"),
appearanceSet: (appearance: Appearance) => invoke<void>("appearance_set", { appearance }),
appearanceCaps: () => invoke<Caps>("appearance_caps"),
```
