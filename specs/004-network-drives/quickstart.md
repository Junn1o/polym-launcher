# Quickstart: kiểm chứng 004

## 1. Kiểm tra tự động (mọi máy dev)

```powershell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix launcher run check
npm --prefix launcher test
```

Kỳ vọng: test mới `private_client` (smb_credential), `drives_reconcile`, `drive_errors`, `drives_worker`,
`drives_cleanup` và `redaction` mở rộng (mật khẩu Samba mẫu) đều xanh. Trên Windows chạy thêm test chạm hệ
điều hành thật: `cargo test -p polym-launcher -- --ignored drives` (gắn/gỡ một ký tự trống tới share thật khi
đang kết nối).

## 2. Gắn lần đầu và tự sửa (Windows 11, tài khoản thường, không chạy "Run as administrator")

Chuẩn bị: P:, R:, T: trống; không có credential `100.89.253.110` (`cmdkey /list`).

1. Mở launcher, kết nối. Trong ≤ 30 s, "This PC" có "Polym Share (P:)", "Polym Release (R:)", "Polym Tool (T:)";
   thanh trạng thái "Ổ P: R: T: ✓"; không hiện UAC (US1, SC-001).
2. `cmdkey /list` có mục `Domain:target=100.89.253.110`, user `polym`. `Get-SmbConnection` → `Dialect 3.1.1`.
3. Chép một file vào `P:\` được; vào `R:\`, `T:\` bị từ chối (US1.2).
4. `net use R: /delete`, đóng hẳn launcher (khay → Thoát), mở lại → chỉ R: được gắn lại, log không có dòng gỡ/gắn
   P: và T: (US2.1, US2.5).
5. `netbird down` → ba ổ "Chờ kết nối mạng"; `netbird up` → ổ đúng lại trong ≤ 30 s (US2.2, US2.4).
6. Khởi động lại Windows, mở launcher → ba ổ dùng được (US1.4).
7. Log và `settings.json` không chứa mật khẩu Samba (SC-006):
   `Select-String -Path "$env:LOCALAPPDATA\Polym\logs\*.log","$env:LOCALAPPDATA\Polym\settings.json" -Pattern '<mật khẩu>'`
   không ra gì.

## 3. Vùng Intranet (SC-005, research R4 — chưa xác minh)

1. Admin đặt sẵn `T:\_check\hello.bat` (`@echo ok & pause`) trên server (qua SSH, không phải việc của launcher).
2. Mở `T:\_check\hello.bat` bằng double-click trong Explorer → chạy ngay, không có "Open File – Security Warning".
3. `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap\Ranges\Polym"` có
   `:Range = 100.89.253.110`, `file = 1`; các khoá Ranges khác không đổi.
4. Ghi kết quả (Win11 26H2; Win10 khi có máy) vào `docs/spikes.md`. Cảnh báo vẫn hiện → áp fallback R4 và báo lại.

## 4. Đổi mật khẩu Samba (US2.3, SC-003)

Nhờ admin chạy `sudo polym-admin smb-rotate` trên server. Gỡ một ổ, mở lại launcher → ổ gắn lại, không hỏi gì;
log có một lần lấy lại credential. Không thấy thông báo lỗi.

## 5. Lỗi (US4)

| Cách gây | Kỳ vọng |
|---|---|
| Cắm USB rồi đặt ký tự P: cho USB trong Disk Management | P: báo "Ký tự P: đang được ổ khác dùng", USB không bị gỡ; "Đổi ký tự ổ" → chọn Q: → Q: hoạt động, nhớ sau khi mở lại |
| Mở một file trên T: rồi "Đổi ký tự ổ" T: | "Có file đang mở trên ổ T:…", T: vẫn còn |
| `net use \\100.89.253.110\polym-share /user:khac x` (tài khoản khác, nếu Windows giữ phiên) | "Máy đang có kết nối khác…" + nút gỡ; bấm → ba ổ đúng |
| Chạy launcher bằng "Run as administrator" | `DRIVE_ELEVATED`, không gắn ổ |
| "Copy thông tin gửi admin" ở mọi lỗi trên | có mã Windows, ổ, IP máy chủ, version, 50 dòng log; không có mật khẩu |

## 6. Gỡ cài đặt (FR-018)

Gỡ launcher từ "Apps & features" → P:, R:, T: biến mất; `cmdkey /list` không còn `100.89.253.110`; khoá
`ZoneMap\Ranges\Polym` và `MountPoints2\##100.89.253.110#polym-*` không còn; USB/ổ khác còn nguyên. Mở file
trên T: trong lúc gỡ → gỡ cài đặt vẫn xong, ổ T: có thể còn (ghi log).

## 7. Fedora

Mở launcher trên Fedora → không có mục "Ổ mạng", thẻ ổ, hay phần ổ trên thanh trạng thái; log không có lời gọi
`smb-credential`.

## 8. Đo (hiến chương I)

Kích thước bộ cài NSIS và RAM idle ở màn Ổ mạng theo `specs/002-register-and-approve/quickstart.md` mục 4.
