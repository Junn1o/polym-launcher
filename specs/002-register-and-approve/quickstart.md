# Quickstart: kiểm chứng feature 002

Chưa có server staging (constitution TODO(STAGING_SERVER)). Mục 3 chạy trên server thật với tài khoản
test; mọi thao tác ghi trên server (tạo lời mời, xoá user test) do admin làm qua dashboard hoặc
`polym-admin`.

## 1. Chuẩn bị máy dev

- Rust stable (workspace edition 2024), Node 22+, npm.
- Windows: WebView2 (có sẵn trên Win11), NetBird client 0.84.x đã cài.
- Fedora: `webkit2gtk4.1-devel`, `libsoup3-devel`, `openssl-devel`, NetBird client từ repo chính thức.
- `npm ci --prefix launcher` (cài cả `@tauri-apps/cli`; không cần `cargo install tauri-cli`).

## 2. Kiểm tra tự động

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test -p polym-pwpolicy -p polym-core
cargo test -p polym-gateway          # gateway dùng polym-pwpolicy, test cũ phải còn xanh
npm --prefix launcher run check      # svelte-check + tsc
npm --prefix launcher test           # vitest
```

Kỳ vọng: tất cả xanh. Các test bắt buộc (xem research R16):

| Nhóm | Chứng minh |
|---|---|
| `pwpolicy` | FR-005, edge case khoảng trắng/chữ có dấu |
| `invite_input` | US1 kịch bản 1, 2, 7; edge case ký tự ẩn |
| `invite_client` (wiremock) | US1 kịch bản 4, 5, 6; FR-008; SC-004 |
| `classify` (fixture 0.84.1) | FR-020, FR-027, FR-034 |
| `supervisor` (CLI giả, đồng hồ giả) | FR-024 (retry 30 s), FR-029, Clarify Q2, edge case đóng launcher giữa chừng |
| `onboard_client` (wiremock) | FR-021, FR-023, 409/404 |
| `redaction` | SC-006: quét log và gói chẩn đoán sau các luồng trên |
| `features` | FR-028: không file → bật; file `approve_pending = false` → tắt |

## 3. Chạy thử trên Windows với server thật

```powershell
$env:POLYM_DOMAIN = "vpn.junnio.online"
npm --prefix launcher run tauri dev
```

1. **Màn khởi động**: NetBird đã đăng xuất (`netbird down` rồi `netbird logout` nếu cần). Mở launcher →
   màn chào, thanh trạng thái xám. Đóng và mở lại launcher → vẫn đúng màn chào.
2. **US1, link mời** (S1 còn mở):
   - Admin tạo lời mời cho một email test. Dán cả link → hiện email, tên, người mời, hạn.
   - Lưu response GET thật (đã ẩn email) vào `crates/polym-core/tests/fixtures/invite-0.84.0-ok.json`.
   - Gõ mật khẩu, quan sát từng điều kiện đổi trạng thái. Bấm "Tạo tài khoản" hai lần nhanh → chỉ một
     request (xem log).
   - Launcher chuyển sang "Hãy đăng nhập… bằng email <email>…", trình duyệt mở. Đăng nhập → "Đã kết nối".
   - Dán lại cùng link → "Link mời không hợp lệ hoặc đã được dùng…". Lưu response thật làm fixture.
   - Admin tạo lời mời cho email đã có tài khoản (nếu dashboard cho phép) hoặc lời mời rồi để hết hạn →
     ghi mã lỗi thật vào fixture, chỉnh bảng dịch lỗi trong `contracts/netbird-upstream.md` nếu khác.
3. **US2, Google pending** (S3 còn mở):
   - `netbird down`, `netbird logout`. Bấm "Đăng nhập", dùng một tài khoản Google chưa từng vào.
   - Kỳ vọng: launcher tự sang màn "Duyệt tài khoản", thanh vàng "Chờ duyệt", thẻ mới ở đầu.
   - Ghi output thật của `netbird up` và `management.error` vào
     `crates/polym-core/tests/fixtures/up-0.84.1-pending.txt` và `status-0.84.1-pending.json`. Chạy lại
     test `classify`.
   - Bấm "Đây là tôi – Duyệt" → hộp xác nhận đúng câu → "Duyệt" → "Đã duyệt" → "Đã kết nối" trong ≤ 30 s.
   - Đo SC-002 (< 2 phút từ lúc đăng nhập Google) và SC-005 (danh sách hiện < 3 s).
4. **Danh sách trống**: khi không có pending, mở "Duyệt TK" → câu trống + "Đăng nhập lại", "Làm mới".
5. **US3, cờ menu**:
   - Không đặt biến → mục "Duyệt TK" hiện.
   - Tạo file chỉ có `schema = 1` và `[features]` `approve_pending = false`, đặt
     `$env:POLYM_LAUNCHER_TOML` trỏ tới file, mở lại launcher → mục ẩn.
   - Duyệt từ menu khi đã kết nối → `netbird status` không đổi trạng thái, không mất kết nối.
6. **Bị khoá**: admin block user test → bấm "Đăng nhập" → màn "Tài khoản của bạn đã bị khoá…". Ghi output
   thật vào fixture `up-0.84.1-blocked.txt`.
7. **Không có mạng**: tắt mạng, dán link mời → câu `NO_NETWORK`, nút "Thử lại", mật khẩu đã gõ còn nguyên.
8. **Gói chẩn đoán**: bấm "Copy thông tin gửi admin" ở một màn lỗi, dán ra Notepad: có mã lỗi, version,
   50 dòng log; không có mật khẩu, mã mời chỉ dạng `nbi_ab…`.
9. Ghi kết quả bước 2, 3, 6 vào `docs/spikes.md` (đóng việc còn mở S1, S3).

## 4. Đóng gói và ngưỡng nhẹ

```powershell
npm --prefix launcher run tauri build -- --bundles nsis
Get-Item target/release/bundle/nsis/*.exe | Select-Object Name, Length
```

- Bộ cài ≤ 15 MB (CI cũng kiểm). Cài không bật UAC, vào `%LOCALAPPDATA%`.
- Mở launcher, để ở màn đã kết nối 2 phút không thao tác. Đo private working set của `polym-launcher.exe`
  (cổng chặn) và tổng kể cả các `msedgewebview2.exe` con của nó (chỉ ghi lại):
  ```powershell
  $root = Get-Process polym-launcher
  $kids = Get-CimInstance Win32_Process | Where-Object { $_.Name -eq 'msedgewebview2.exe' }
  $ids = @($root.Id); do { $n = $ids.Count; $ids += $kids | Where-Object { $ids -contains $_.ParentProcessId -and $ids -notcontains $_.ProcessId } | ForEach-Object ProcessId } while ($ids.Count -ne $n)
  $root.PrivateMemorySize64 / 1MB
  (Get-Process -Id $ids | Measure-Object PrivateMemorySize64 -Sum).Sum / 1MB
  ```
  Kỳ vọng số đầu ≤ 80 MB (cổng chặn, constitution I 1.0.1). Ghi cả hai số vào PR.
- Chạy nền: đóng cửa sổ khi "Chạy nền khi đóng cửa sổ" đang bật. Launcher còn icon khay, không còn
  `msedgewebview2.exe` con, `polym-launcher.exe` ≤ 80 MB. Bấm icon khay mở lại đúng màn hiện tại. Tắt công
  tắc rồi đóng cửa sổ: launcher thoát hẳn. Mục "Thoát" trên khay luôn thoát hẳn.
- Fedora: `npm --prefix launcher run tauri build -- --bundles rpm` trong container Fedora (CI). Chạy thử bước 3.1–3.3 nếu có máy
  Fedora; nếu user thường không gọi được daemon NetBird thì ghi lại và ẩn chức năng theo constitution IX.
