# Contract: `scripts/release.ps1`

Chạy trên máy dev Windows (PowerShell 5.1:
`powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 …`).

```text
release.ps1 -Version 0.3.0 -MinSupported 0.2.0 -NotesFile notes.txt
            [-Rpm <đường dẫn .rpm>] [-Key $HOME\.polym\updater.key] [-DryRun]
```

Các bước, dừng ở lỗi đầu tiên:

1. Kiểm: `-Version` trùng `version` của workspace; `git status --porcelain` rỗng; file khoá và file ghi chú tồn tại.
2. Hỏi mật khẩu khoá (`Read-Host -AsSecureString`). Đặt `TAURI_SIGNING_PRIVATE_KEY` (đường dẫn khoá) và
   `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` chỉ trong tiến trình; xoá sau khi build (kể cả khi lỗi, `finally`).
3. Build: `npm --prefix launcher run tauri build -- --bundles nsis --config '{"bundle":{"createUpdaterArtifacts":true}}'
   -- --profile release-launcher`. Lấy `Polym_<v>_x64-setup.exe` và `.sig` trong `<target>\release-launcher\bundle\nsis\`.
4. Sinh và kiểm: `cargo run -q -p polym-core --example release_manifest -- --version … --min … --notes … --exe <exe>
   --sig <sig> [--rpm-name <tên>]` → in `manifest.json`; example gọi `verify` với `UPDATE_PUBKEY` và `parse` lại.
   Chữ ký sai → dừng.
5. `-DryRun`: in manifest và danh sách file, dừng.
6. Chép: `scp` exe (và rpm) vào `local:/disk/polym/release/launcher/`, rồi manifest thành `.manifest.json.tmp`, rồi
   `ssh local mv .manifest.json.tmp manifest.json`. Kiểm lại bằng `ssh local sha256sum` so với file cục bộ.
7. In: phiên bản, kích thước bộ cài, lệnh rollback (chép lại manifest trước đó, được script giữ ở
   `/disk/polym/release/launcher/manifest.<thời điểm>.json`).

Không bao giờ in, log hay ghi khoá riêng/mật khẩu. Không ghi file nào trong repo.

Rollback (admin): `ssh local 'cd /disk/polym/release/launcher && cp manifest.<thời điểm>.json manifest.json'`. Máy đã
lên bản mới không bị hạ (FR-003); rollback chỉ ngăn máy khác lên.
