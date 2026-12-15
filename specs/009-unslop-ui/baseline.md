# Mốc trước khi sửa (009)

Ngày 2026-12-15, nhánh `009-unslop-ui` ở `0bb8724`.

- `npm --prefix launcher test`: 10 file, 34/34 test đạt.
- `npm --prefix launcher run check`: 203 file, 0 lỗi, 0 cảnh báo.
- Bộ cài NSIS (bản 007): 5,42 MiB. RAM `polym-launcher.exe` (E2E 007): 9,2 MB private working set.
- Detector `unslop-anything`: exit 2, 4 phát hiện, khớp research R8:
  - `status-dot` `components/PeerList.svelte:135`, `components/StatusBar.svelte:56`, `screens/Home.svelte:325`
  - `tracked-caps-label` `components/StatusBar.svelte:50`
