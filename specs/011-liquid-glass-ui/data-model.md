# Data model: 011-liquid-glass-ui

## Appearance (lưu theo máy)

Trường mới `appearance` trong `Stored` (`launcher/src-tauri/src/settings.rs`), ghi vào `settings.json` cạnh thư mục log.

| Trường | Kiểu | Mặc định | Ràng buộc |
|---|---|---|---|
| `mode` | `"glass"` \| `"flat"` | `"glass"` | Giá trị lạ → mặc định |
| `blur` | số nguyên 0–40 (px) | `PRESETS.chuan.blur` | Ngoài khoảng → kẹp vào khoảng |
| `wallpaper` | `Wallpaper` | cảnh có sẵn đầu tiên (`nui` hoặc cảnh mockup A1 dùng) | Tên lạ → mặc định; `"transparent"` trên máy không hỗ trợ → mặc định khi áp dụng (giá trị lưu giữ nguyên) |

`Wallpaper` = tên một cảnh trong `canh-nen.js` (`SCENE_LABELS`), hoặc `"none"` (Không ảnh, dải chuyển màu `--lg-sky-*`),
hoặc `"transparent"` (Mica). Rust lưu dạng chuỗi; kiểm tên cảnh ở phía web vì danh sách cảnh nằm trong `canh-nen.js`.

"Về mặc định" = ghi lại `Appearance::default()`.

File `settings.json` cũ không có `appearance` → `#[serde(default)]` cho ra mặc định; không cần migration.

## Caps (không lưu, tính mỗi lần khởi động)

| Trường | Nguồn | Ý nghĩa |
|---|---|---|
| `transparent_backdrop` | Windows build ≥ 22000 | Cho chọn nền "Trong suốt" |
| `transparency_effects` | registry `EnableTransparency` (Windows), `true` nơi khác | `false` → tự về phẳng |

## Env (phía web, tính lúc khởi động và khi media query đổi)

`webgl` (WebGL2 có tăng tốc), `forcedColors`, `reducedTransparency`, `reducedMotion`, `dark`.

## Chế độ hiệu lực

```
effective = flat  nếu  mode = flat
                   hoặc !webgl hoặc forcedColors hoặc reducedTransparency hoặc !caps.transparency_effects
                   hoặc bộ vẽ đã lỗi trong phiên
          = glass ngược lại
```

Trạng thái phiên: `glass` → `flat` khi mất ngữ cảnh WebGL; không tự quay lại kính trong phiên; lựa chọn đã lưu không đổi.
`forcedColors` còn bỏ cả hình nền (dùng màu hệ thống). `reducedMotion` chỉ bỏ chuyển động, không đổi chất liệu.
