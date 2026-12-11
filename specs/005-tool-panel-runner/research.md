# Research: Bảng công cụ và chạy tool từ ổ mạng

Nguồn: `docs/design.md` 3.8, 5.2, 5.3; spec 005 (đã clarify 2026-12-09); code hiện có của 001–004.

## R1. Parser `launcher.toml`: dùng lại `polym-toolcfg`, sửa thứ tự

- **Decision**: Launcher dùng `polym_toolcfg::parse` (crate đã có, `polym-admin validate-tools` cũng dùng), nên
  FR-006 đúng sẵn: cùng một hàm cho admin và launcher. Sửa một chỗ: `Category.order` và `Tool.order` đổi từ
  `i64` (mặc định 0) sang `Option<i64>`, vì FR-012 yêu cầu mục không khai báo thứ tự đứng sau cùng, theo tên.
  Viết test fail trước (hiến chương X). Không thêm trường mới. `entry_linux`, `runtime_linux` và trường lạ đã
  bị serde bỏ qua (FR-005, FR-050).
- **Rationale**: một nguồn quy tắc kiểm tra. Đổi kiểu `order` là thay đổi nhỏ, chỉ `validate-tools` (chỉ dùng
  `summary`) và `features.rs` gọi crate này.
- **Alternatives**: sắp xếp bằng `order = 0` như hiện tại thì mục không khai báo đứng đầu, sai FR-012.

## R2. Đọc file trên ổ tool không làm treo launcher

- **Decision**: Chỉ đọc khi ổ tool (`DriveKind::Tool`) ở `DriveState::Connected` trong `DrivesSnapshot`. Đọc
  bằng `spawn_blocking` bọc `tokio::time::timeout(10 s)`. Mỗi lúc chỉ một lần đọc; lần đọc trước chưa xong thì
  bỏ qua lần mới. Hết thời gian thì coi như ổ chưa sẵn sàng (không phải file lỗi). Đường dẫn:
  `<ký tự ổ tool>:\launcher.toml`. Biến `POLYM_LAUNCHER_TOML` (đã có ở `features.rs`) vẫn ghi đè đường dẫn,
  dùng khi dev và test không có ổ.
- **Rationale**: bẫy đã gặp ở 004: thao tác file trên ổ chết treo tới timeout SMB (~45 s). Luồng blocking có thể
  treo, nhưng UI và supervisor không bị ảnh hưởng.
- **Alternatives**: theo dõi thay đổi file (`ReadDirectoryChangesW`) trên SMB không tin cậy khi mạng chập chờn,
  và spec chỉ cần đọc lại mỗi 5 phút.

## R3. Bộ cấu hình hợp lệ gần nhất

- **Decision**: Lưu **nguyên văn** file hợp lệ gần nhất vào `%LOCALAPPDATA%\Polym\tools\launcher.toml`, ghi file
  tạm rồi đổi tên. Khi mở launcher, parse lại file này để có giao diện ngay, trước khi ổ sẵn sàng. Nội dung đọc
  được giống hệt lần trước thì không parse lại, không phát sự kiện.
- **Rationale**: không cần định dạng cache riêng; parser là nguồn sự thật duy nhất. Bản cache luôn qua cùng bộ
  kiểm tra với bản trên ổ.
- **Alternatives**: lưu JSON của `ToolConfig` thì phải có thêm serde cho mọi kiểu và lo đổi phiên bản.

## R4. Cờ tính năng đổi lúc đang chạy

- **Decision**: Thay `FileFeatureSource` (chỉ đọc một lần lúc mở) bằng `SharedFeatures`: giữ cờ trong
  `RwLock`, task công cụ cập nhật mỗi khi có cấu hình hợp lệ mới (từ cache hoặc từ ổ), rồi gửi
  `Command::FeaturesChanged` để supervisor phát lại `Snapshot` với `approve_menu` mới. Không có cấu hình nào
  thì mọi cờ bật (giữ hành vi cũ). `send_file` và `rename_desktop` được lưu và gửi cho UI, nhưng các mục này
  chưa có (006, 007).
- **Rationale**: supervisor đã đọc `approve_pending()` mỗi lần dựng `Snapshot`. Chỉ cần nguồn cờ đổi được và một
  lệnh để phát lại.

## R5. Dựng lệnh chạy (hàm thuần, test không cần Windows)

- **Decision**: `tools::launch::plan(tool, runtimes, letters, email) -> Result<LaunchSpec, LauncherError>` trong
  `polym-core`. Mọi đường dẫn ghép từ ký tự ổ tool hiện tại (`T:\…`), không dùng UNC.
  - python: program `<T>:\<runtimes[rt]>`, args `-B <T>:\<entry> <args…>`.
  - exe: program `<T>:\<entry>`, args `<args…>`.
  - bat: program `<T>:\<entry>`. Rust std tự chạy `.bat` qua `cmd.exe /d /c` và escape tham số (từ Rust 1.77,
    sửa CVE-2024-24576; tham số không escape an toàn được thì `spawn` trả lỗi). Không tự ghép `cmd.exe /c`.
  - cwd: thư mục cha của entry, trên ổ chữ cái.
  - env thêm: `POLYM_SHARE=<P>:\`, `POLYM_USER=<email>`; python thêm `PYTHONDONTWRITEBYTECODE=1`,
    `PYTHONNOUSERSITE=1`, `PYTHONIOENCODING=utf-8`; `console = true` thêm `PYTHONUNBUFFERED=1` để log hiện ngay.
  - Trước khi chạy, kiểm tồn tại (qua trait `ToolFs`, có timeout): runtime không có thì `TOOL_RUNTIME_MISSING`,
    entry không có thì `TOOL_ENTRY_MISSING`.
- **Rationale**: phần dễ sai (đường dẫn, cwd, env, tham số) nằm trong hàm thuần, test được trên Linux CI.
- **Alternatives**: `cmd.exe /c "<entry>"` như design 3.8 thì phải tự escape tham số và dính lại lỗi CVE trên.

## R6. Tiến trình trên Windows: job object, không giết khi launcher thoát

- **Decision**: `WinProcessOs` ở `src-tauri/src/tools_win.rs`:
  - `CreateProcess` với `CREATE_SUSPENDED`, gán vào một job object mới, rồi resume luồng chính (tìm qua
    Toolhelp32). Như vậy mọi tiến trình con đều nằm trong job ngay từ đầu.
  - Job **không** đặt `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`: launcher thoát thì công cụ vẫn chạy (FR-036).
  - "Dừng" gọi `TerminateJobObject` nên dừng cả cây tiến trình gần như ngay (FR-041, SC-006 ≤ 5 s).
  - Mọi lần chạy dùng `CREATE_NO_WINDOW` (python, bat không hiện cửa sổ đen; đầu ra có log đi qua pipe; GUI của
    công cụ vẫn hiện).
  - Không bao giờ nâng quyền (FR-034). Launcher elevated thì 004 không gắn ổ, nên không có công cụ để chạy.
  - windows-sys thêm features `Win32_System_JobObjects`, `Win32_System_Diagnostics_ToolHelp`.
- **Rationale**: chỉ job object mới dừng được cả cháu chắt (cmd → python → …). Tạo suspended để không lọt tiến
  trình con sinh ra trước khi gán job.
- **Alternatives**: `taskkill /T` là thêm tiến trình con, dò cây theo PID có thể nhầm khi PID bị dùng lại.
  Gán job sau khi spawn để lọt tiến trình con sinh ra trong vài ms đầu.

## R7. Đầu ra công cụ

- **Decision**:
  - `console = true`: stdout và stderr qua pipe. Hai luồng đọc theo dòng, gom lô mỗi 100 ms rồi phát sự kiện
    `tool-run`. Rust giữ tối đa 10.000 dòng gần nhất cho mỗi lần chạy (ring buffer).
  - `console = false`: stdout vào `NUL`, stderr vào file `%LOCALAPPDATA%\Polym\runs\<run_id>.err`. Kết thúc với
    mã khác 0 thì đọc 20 dòng cuối cho "Xem chi tiết". Giữ 20 file gần nhất.
  - Giải mã: thử UTF-8, không hợp lệ thì giải bằng code page OEM của máy (`MultiByteToWideChar(CP_OEMCP)`, vì
    output của `cmd` theo OEM). Thêm feature `Win32_Globalization`.
- **Rationale**: công cụ ẩn thường là GUI và ít in ra. Ghi stderr vào file thì launcher thoát không làm công cụ
  hỏng vì pipe gãy. Công cụ có log cần pipe để phân biệt màu stdout/stderr và giữ đúng thứ tự.
- **Giới hạn đã biết**: launcher thoát hẳn ("Thoát" ở khay, hoặc cập nhật ở 008) khi công cụ `console = true`
  đang chạy thì pipe gãy; công cụ in tiếp có thể lỗi. Chạy nền mặc định bật, đóng cửa sổ không thoát, nên
  trường hợp này hiếm. Ghi vào code bằng `shortcut:`.
- **Alternatives**: ghi cả hai luồng vào file rồi đọc theo kiểu tail thì mất thứ tự giữa stdout và stderr.

## R8. Lần chạy nằm ở Rust, UI chỉ hiển thị

- **Decision**: `RunRegistry` trong `polym-core` giữ mọi lần chạy: id, công cụ, trạng thái, mã thoát, ai dừng,
  buffer dòng. Giữ hết lần đang chạy và 10 lần đã xong gần nhất có log (tối đa ~10 MB RAM khi đầy). Đóng cửa sổ
  ở chế độ chạy nền huỷ WebView, nhưng tab log vẫn còn khi mở lại: UI gọi `tool_runs` rồi `run_log`.
- **Rationale**: WebView bị huỷ khi chạy nền (002), nên trạng thái để ở UI sẽ mất. RAM launcher hiện ~8,6 MB,
  cổng 80 MB.
- Lần chạy của phiên launcher trước không được nhớ: mở lại launcher thì thẻ không còn biểu tượng xoay cho công
  cụ đã chạy từ trước.

## R9. Thông báo hệ thống khi công cụ ẩn lỗi

- **Decision**: thêm `tauri-plugin-notification` (Rust và `@tauri-apps/plugin-notification` không cần, vì gửi
  từ Rust). Cửa sổ không tồn tại (đã huỷ khi chạy nền), đang ẩn hoặc thu nhỏ: gửi toast
  "<tên công cụ> gặp lỗi". Lỗi luôn được đặt vào hàng chờ trong `RunRegistry`; khi cửa sổ hiện lại, UI mở
  thông báo lỗi đó (FR-042).
- **Chưa xác minh**: plugin v2 trên Windows có bắt được cú bấm vào toast để mở launcher không. **Fallback**:
  toast chỉ báo; người dùng mở launcher từ khay và thấy lỗi đang chờ. Spec FR-042 để phần bấm toast ở mức SHOULD.
  Kiểm trong E2E (quickstart §3).
- **Rationale**: design 6.3 đã liệt kê plugin notification. Kích thước nhỏ; đo bộ cài như 004.

## R10. Icon

- **Decision**:
  - `lucide:<tên>`: `import.meta.glob` lười trên `@lucide/svelte/icons/*.svelte`. Mỗi icon là một chunk riêng,
    chỉ tải khi cần. Tên không có thì dùng icon mặc định theo kiểu (python `file-code`, exe `app-window`, bat
    `terminal`).
  - Ảnh trên ổ: lệnh `tool_icon(id)` đọc file (đường dẫn đã qua kiểm tra của parser), chỉ nhận `.png`, `.svg`,
    `.ico`, tối đa 512 KB, đọc có timeout như R2; trả byte thô (`tauri::ipc::Response`). UI tạo blob URL cho
    `<img>`; SVG trong `<img>` không chạy script. Lỗi thì dùng icon mặc định. UI nhớ theo đường dẫn.
- **Rationale**: không mở asset protocol cho cả ổ T:, không thêm dependency.
- **Rủi ro**: bundle có thêm ~1.900 chunk icon. Đo bộ cài ở E2E; vượt 15 MB thì đổi sang danh sách icon chọn
  sẵn.

## R11. Tiêu đề, màu nhấn, tìm kiếm

- Tiêu đề: Rust gọi `WebviewWindow::set_title` khi cấu hình đổi (không cần capability). Thanh trên của UI cũng
  dùng tiêu đề này.
- Màu nhấn: UI đặt biến CSS `--accent` từ `ToolsView.ui.accent` (parser đã thay màu sai bằng mặc định).
- Tìm kiếm: chỉ ở UI. Chuẩn hoá `NFD`, bỏ dấu (`\p{Diacritic}`), `đ`→`d`, chữ thường; so khớp chuỗi con với
  tên, mô tả, tên nhóm. 200 công cụ lọc dưới 1 ms. Hàm thuần nên test bằng vitest.

## R12. Fedora và S5

- Fedora (Clarify Q1): không spawn task công cụ, `ToolsView.supported = false`. UI ẩn mục "Công cụ", thẻ ghim,
  thông báo; ghi chú chưa hỗ trợ. Cờ tính năng giữ mặc định (bật hết).
- S5 (Clarify Q2): đo trong E2E (quickstart §7) bằng công cụ Python mẫu import `requests` và `PIL`, cả kết nối
  P2P lẫn relay. Hiến chương yêu cầu S5 xong trước khi 005 được coi là hoàn thành: số đo ghi vào
  `docs/spikes.md`. Không đạt SC-005 thì mở feature sau (chép về máy hoặc cache), không chặn merge.
