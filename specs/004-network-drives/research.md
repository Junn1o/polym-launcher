# Research: Ổ mạng tự động

Feature: `specs/004-network-drives/spec.md`. Ngày: 2026-12-09.

## R1. Gắn ổ bằng API Win32, không gọi `net use` / `cmdkey`

- **Decision**: Dùng `windows-sys` (WNet, Credentials, Registry) ở `src-tauri`, chạy trong tiến trình launcher
  (user context):
  - kiểm ổ: `WNetGetConnectionW(letter)` trả đường UNC đang gắn, hoặc `ERROR_CONNECTION_UNAVAIL` (1201) khi ổ
    được nhớ nhưng đang ngắt, `ERROR_NOT_CONNECTED` (2250) khi ký tự không phải ổ mạng;
  - gắn: `WNetAddConnection2W` với `CONNECT_UPDATE_PROFILE` (bền vững, ghi `HKCU\Network\<ký tự>`), user
    `polym` và mật khẩu khi vừa lấy từ gateway, `NULL` khi dùng thông tin đã lưu;
  - gỡ: `WNetCancelConnection2W(letter, CONNECT_UPDATE_PROFILE, fForce = FALSE)`; có file mở thì nhận
    `ERROR_OPEN_FILES` (2401) hoặc `ERROR_DEVICE_IN_USE` (2404), không ép (FR-023).
- **Rationale**: Mã lỗi nhận thẳng dạng số (output `net use` dịch theo ngôn ngữ Windows, khó parse). Mật khẩu
  không đi qua argv (hiến chương: mật khẩu qua stdin, không qua argv; `cmdkey /pass:` lộ trong danh sách tiến
  trình). `windows-sys` đã nằm trong cây dependency của Tauri, không tăng đáng kể bộ cài (hiến chương I).
- **Alternatives**: `net use` + `cmdkey` như `docs/design.md` 3.7 (lộ mật khẩu ở argv, lỗi bị dịch); PowerShell
  `New-SmbMapping` (khởi động chậm ~1 s, thêm tiến trình); crate `windows` (API an toàn hơn nhưng nặng hơn).
- Hiến chương II nhắc `net use`, `cmdkey` làm ví dụ; ý của điều khoản là chạy ở user context, API Win32 trong
  tiến trình launcher thoả điều đó.

## R2. Lưu thông tin đăng nhập: credential kiểu domain, target là IP

- **Decision**: `CredWriteW` với `CRED_TYPE_DOMAIN_PASSWORD`, `TargetName = <ip>`, `UserName = polym`,
  `Persist = CRED_PERSIST_LOCAL_MACHINE` (giống `cmdkey /add:<ip>`). Xoá bằng `CredDeleteW`. Không đọc lại mật
  khẩu: khi cần gắn mà chưa lấy được mật khẩu mới thì gọi `WNetAddConnection2W` với mật khẩu `NULL`, Windows tự
  dùng credential đã lưu.
- **Rationale**: Windows chỉ tự dùng credential kiểu domain cho SMB, kể cả lúc khôi phục ổ khi đăng nhập
  Windows. Crate `keyring` (003) chỉ tạo credential `GENERIC`, SMB không dùng.
- **Alternatives**: chỉ truyền mật khẩu vào `WNetAddConnection2W` mà không lưu (ổ không tự khôi phục sau khởi
  động lại, FR-012 hỏng); lưu bằng `keyring` (sai kiểu).

## R3. Lấy credential: mỗi lần vào Connected

- **Decision**: Mỗi lần supervisor chuyển sang `Connected` (gồm cả lúc mở launcher), task ổ mạng gọi
  `GET /smb-credential` một lần, ghi lại credential (ghi đè, rẻ) và nhớ `ip` vào `settings.json`. Lấy thất bại
  thì vẫn gắn bằng credential đã lưu (Edge Case). Gắn bị từ chối vì sai mật khẩu (`1326`, `86`) thì lấy lại và
  thử đúng một lần nữa (FR-003).
- **Rationale**: Gateway đọc mật khẩu từ file mỗi request (001 R8), nên sau `smb-rotate` lần kết nối kế tiếp
  có mật khẩu mới mà không cần đợi lỗi. Đồng thời phát hiện IP máy chủ đổi.
- **Alternatives**: chỉ lấy khi chưa có hoặc khi lỗi đăng nhập (ít request hơn, nhưng sau `smb-rotate` lần gắn
  đầu luôn lỗi một lần và không biết IP đổi).

## R4. Vùng Intranet theo IP: `ZoneMap\Ranges`

- **Decision**: Tạo khoá `HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings\ZoneMap\Ranges\Polym`
  với `:Range` (REG_SZ) = `<ip>` và `file` (REG_DWORD) = 1 (Local intranet). Tên khoá `Polym` đánh dấu mục do
  launcher thêm: chỉ ghi, sửa, xoá đúng khoá này (FR-013, FR-018). IP đổi thì ghi lại `:Range`.
- **Rationale**: Windows coi đường UNC có dấu chấm (IP) là vùng Internet, nên mở `.bat`/`.exe` hiện
  "Open File – Security Warning". `ZoneMap\Domains` chỉ khớp tên, không khớp IP. `Ranges` khớp IP và nằm ở
  HKCU, không cần admin.
- **Chưa xác minh**: (1) Windows 10/11 hiện tại còn đọc `Ranges` cho đường `file://` không có hộp cảnh báo;
  (2) máy có chính sách `Security_HKLM_only` hoặc GPO ZoneMap thì HKCU bị bỏ qua. Kiểm ở quickstart mục 3
  (SC-005). **Fallback**: nếu cảnh báo vẫn hiện, launcher ghi log `ZONE_NOT_APPLIED` và chạy tool qua
  launcher (005) với `Unblock`/thư mục làm việc trên ổ chữ cái; ghi lại kết quả vào `docs/spikes.md`.
- **Alternatives**: `ZoneMap\Domains\<host>` (không áp cho IP); `UNCAsIntranet` = 1 (áp cho mọi UNC, hạ tin
  cậy vùng khác, trái FR-013).

## R5. Nhãn ổ "Polym Share/Release/Tool"

- **Decision**: Ghi `_LabelFromReg` (REG_SZ) vào
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\MountPoints2\##<ip>#<share>` sau khi gắn.
  Gỡ khi gỡ cài đặt hoặc khi IP đổi.
- **Rationale**: Cách Explorer tự dùng khi người dùng đổi tên ổ mạng; theo đường UNC nên giữ khi đổi ký tự.
- **Chưa xác minh**: Explorer đang mở có thể cần F5. Fallback: nhãn mặc định của Windows ("polym-share
  (\\\\100.89.253.110)"), không ảnh hưởng chức năng.

## R6. Kiểm ổ và quyết định sửa (reconcile) nằm trong `polym-core`

- **Decision**: Trait `DriveOs` trong `polym-core` (đọc ổ, gắn, gỡ, ký tự trống, credential, zone, nhãn). Hàm
  reconcile thuần (đầu vào: cấu hình ký tự, IP, trạng thái từng ký tự; đầu ra: danh sách việc) và task
  `drives::Worker` viết trong core, test bằng `FakeDriveOs`. `WinDriveOs` ở `src-tauri/src/drives_win.rs`.
- Quy tắc reconcile cho mỗi loại ổ với ký tự đã cấu hình `L` và đích `\\<ip>\<share>`:
  - `L` gắn đúng đích và truy cập được → không làm gì (US2.5);
  - `L` là ổ mạng trỏ tới `\\<ip cũ hoặc ip>\polym-*` (do launcher gắn trước đó) nhưng sai đích hoặc đang ngắt
    → gỡ (không ép) rồi gắn lại;
  - `L` trống → gắn;
  - `L` là ổ cục bộ, USB, hoặc ổ mạng tới đích khác → lỗi `DRIVE_LETTER_TAKEN`, không đụng (FR-016);
  - ổ Polym gắn tay ở ký tự khác → bỏ qua.
- "Truy cập được": gọi `GetFileAttributesW("L:\\")` trong `spawn_blocking` với timeout 5 s; quá hạn hoặc lỗi
  thì coi như ngắt.
- **Rationale**: Logic là phần rủi ro (gỡ nhầm ổ người dùng), cần test-first không chạm Windows (hiến chương
  IX, X).

## R7. Kích hoạt kiểm ổ

- **Decision**: `drives::Worker` theo dõi `watch::Receiver<Snapshot>` của supervisor; chạy reconcile khi
  chuyển từ trạng thái khác sang `Connected` (gồm lần đầu sau khi mở launcher), và khi người dùng bấm "Kết nối
  lại"/"Kết nối lại tất cả"/"Đổi ký tự ổ"/"Gỡ kết nối cũ và thử lại". Không chạy theo poll 10 s.
  Khi không `Connected`: mọi ổ hiện `waiting` ("Chờ kết nối mạng"), không gọi Windows (FR-015).
- Thử lại khi không tới được máy chủ (FR-017): 2, 4, 8, 16 s (tổng ≤ 30 s), chỉ cho nhóm lỗi
  `SMB_UNREACHABLE`.
- **Rationale**: Supervisor không phải sửa ngoài việc chia sẻ snapshot; một task riêng tránh chặn vòng lặp
  NetBird. Ngủ máy mà NetBird vẫn `Connected` không tạo chuyển trạng thái; SMB của Windows tự nối lại phiên,
  còn lại người dùng bấm "Kết nối lại" (ghi rõ ở quickstart).
- **Alternatives**: chạy trong supervisor như `load_account` (trộn hai việc, khó test riêng); poll định kỳ
  (thêm tải, truy cập ổ đang treo có thể chặn vài giây).

## R8. Bảng dịch lỗi Win32 → mã lỗi launcher

| Mã Win32 | Ý nghĩa | Mã launcher |
|---|---|---|
| 53, 67, 64, 1231, 1232, 121 | không tới được, mất kết nối, hết thời gian | `SMB_UNREACHABLE` |
| 1326, 86, 1907, 1909 | sai tên/mật khẩu, mật khẩu hết hạn, tài khoản bị khoá | `SMB_AUTH` (sau khi đã lấy lại một lần) |
| 85, 1202 (`ERROR_DEVICE_ALREADY_REMEMBERED`) | ký tự đã bị dùng | `DRIVE_LETTER_TAKEN` |
| 1219 | đã có kết nối khác tới máy chủ bằng tài khoản khác | `SMB_CONFLICT` |
| 2401, 2404 | có file đang mở | `DRIVE_IN_USE` |
| 5 | không có quyền | `SMB_DENIED` |
| 1240, 1272, 2148073478 (`SEC_E_ALGORITHM_MISMATCH`), 50 | không đáp ứng yêu cầu bảo mật / giao thức | `SMB_SECURITY` |
| khác | — | `SMB_OTHER` |

- Mã gốc đi kèm vào log và "Copy thông tin gửi admin" (FR-031, FR-032).
- **Chưa xác minh**: mã cho nhóm `SMB_SECURITY` (cần máy tắt SMB3 để thử). Fallback: rơi vào `SMB_OTHER` với
  mã gốc, vẫn có câu tiếng Việt và nút gửi admin.
- "Gỡ kết nối cũ và thử lại" (`SMB_CONFLICT`): liệt kê kết nối bằng `WNetOpenEnumW(RESOURCE_CONNECTED)`, gỡ
  (không ép) mọi kết nối tới `\\<ip>\…`, rồi gắn lại. Người dùng bấm nút này chủ động, nên được gỡ cả kết nối
  gắn tay tới máy chủ (khác FR-016 vốn nói về việc tự động).

## R9. Launcher chạy với quyền admin

- **Decision**: Nếu token đang elevated (`GetTokenInformation(TokenElevation)`), không gắn ổ; mọi ổ hiện lỗi
  `DRIVE_ELEVATED` với câu "Launcher đang chạy bằng quyền quản trị nên ổ sẽ không hiện trong Explorer. Hãy đóng
  và mở lại launcher bình thường".
- **Rationale**: Ổ gắn trong phiên elevated không hiện ở Explorer của phiên thường (trừ khi bật
  `EnableLinkedConnections` ở HKLM, cần admin, trái hiến chương II). Không có cách gắn hộ phiên thường mà không
  cần admin.
- **Lệch spec**: Edge Case "vẫn gắn ổ cho phiên người dùng thường" không làm được. Cần sửa spec thành "báo
  người dùng mở lại launcher bình thường" (đề xuất kèm plan, chờ người dùng đồng ý).

## R10. Dọn khi gỡ cài đặt

- **Decision**: Hook NSIS của Tauri (`bundle.windows.nsis.installerHooks`, macro `NSIS_HOOK_PREUNINSTALL`) chạy
  `ExecWait '"$INSTDIR\polym-launcher.exe" --cleanup-drives'`. Cờ này được xử lý đầu `main()`, trước plugin
  single-instance (nếu không sẽ chỉ đánh thức bản đang chạy), không mở cửa sổ. Việc làm: gỡ (không ép) các ký tự
  trong `settings.json` nếu đang trỏ tới `\\<ip đã lưu>\polym-*`, xoá credential `<ip>`, xoá khoá
  `ZoneMap\Ranges\Polym`, xoá ba khoá `MountPoints2`. Lỗi chỉ ghi log, exit code 0 (FR-018: không chặn gỡ).
- **Rationale**: Dùng lại đúng `WinDriveOs`, test logic dọn trong core bằng fake.
- **Alternatives**: viết lại bằng lệnh NSIS (`nsExec` + `net use /delete`, registry) — trùng logic, không test
  được.

## R11. Fedora

- **Decision**: `DriveOs` chỉ có bản Windows; trên Fedora không tạo `drives::Worker`, snapshot ổ là `null`,
  UI ẩn mục "Ổ mạng", thẻ ở Trang chủ và phần ổ trên thanh trạng thái (FR-040, Clarify Q1).
