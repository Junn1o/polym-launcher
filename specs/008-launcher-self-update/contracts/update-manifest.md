# Contract: manifest cập nhật

Phục vụ bởi gateway private `GET /release` (file `manifest.json`), gói ở `GET /release/{file}` (có `Range`). Không
đổi gateway. Cùng file nằm ở `R:\launcher\manifest.json`.

```json
{
  "version": "0.3.0",
  "min_supported": "0.2.0",
  "notes": "Sửa lỗi gửi file.\nThêm nút Kiểm tra cập nhật.",
  "pub_date": "2026-12-20T09:00:00Z",
  "platforms": {
    "windows-x86_64": {
      "url": "http://100.89.253.110:7000/release/Polym_0.3.0_x64-setup.exe",
      "signature": "<nội dung file Polym_0.3.0_x64-setup.exe.sig>"
    }
  },
  "fedora": { "url": "http://100.89.253.110:7000/release/Polym-0.3.0-1.x86_64.rpm" }
}
```

- `version`, `min_supported`, `platforms` bắt buộc; `platforms` có thể rỗng `{}`.
- `platforms` theo định dạng JSON tĩnh của Tauri, chỉ có khoá `windows-x86_64`. Không đặt khoá `linux-*`.
- `fedora` là trường riêng của Polym, Tauri bỏ qua (R2, chưa xác minh; fallback `manifest-tauri.json`).
- Ghi file: script phát hành chép manifest sau cùng, qua tên tạm + `mv`.

Test (test-first, `crates/polym-core/tests/update_manifest.rs`):
- Manifest ví dụ ở trên parse đúng; thiếu `version`/`min_supported`/`platforms` → lỗi; semver sai → lỗi; `v0.3.0`
  hợp lệ; `signature` rỗng → lỗi; `url` không tuyệt đối → lỗi; tên file chứa `..` → lỗi; trường lạ được bỏ qua.
- `decide`: bảng ca ở [update-core.md](./update-core.md).
- `build(...)` rồi `parse` cho lại cùng giá trị.
