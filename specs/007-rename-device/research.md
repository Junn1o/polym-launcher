# Research: Đổi tên máy

**Feature**: `007-rename-device` | **Date**: 2026-12-14

Nguồn: `spec.md`, `docs/design.md` 3.10 và 4.2, hiến chương II/VII/IX/X, `/netbird-docs` (`manage/dns/index.mdx`,
`ipa/resources/accounts.mdx`), mã nguồn hiện có (`gateway/src/private/peer_name.rs`, `polym-pwpolicy`,
`crates/polym-core/src/flow/supervisor.rs`).

## R1. Đổi tên trong mạng: dùng route gateway có sẵn

- **Decision**: Gọi `PUT /peer-name {name}` của gateway private (đã có từ 001, `peer_name.rs`). Không sửa gateway.
  Gateway chuẩn hoá chữ thường, kiểm `^[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?$`, từ chối tên trùng (không phân biệt hoa
  thường) bằng 409 `NAME_TAKEN`, đọc cờ hiện tại của peer rồi ghi lại cùng tên mới, ghi audit `PeerRename`. Contract
  test `peer_name_keeps_flags_and_rejects_duplicates` và `peer_name_upstream_failure_is_503` đã có.
- **Rationale**: Assumption của spec ("kiểm tên trùng phải bổ sung khi plan") đã được 001 làm. Launcher chỉ cần client.
- **Alternatives considered**: launcher gọi thẳng management `PUT /api/peers/{id}`: cần PAT, vi phạm hiến chương III.

## R2. Tên hiện tại và thanh trạng thái sau khi đổi

- **Decision**:
  - Thẻ "Tên trong mạng" lấy tên từ `GET /me` (`peer_name`, gateway đã trả, launcher hiện bỏ qua). Thêm `peer_name`
    vào `WireMe` và `AccountInfo` (`#[serde(default)]` để đọc được `settings.json` cũ).
  - Thanh trạng thái giữ nguồn hiện tại: `Snapshot.connected.name` = phần đầu `fqdn` của `netbird status`. Theo
    `/netbird-docs` (`manage/dns/index.mdx`), DNS name dựng từ tên peer và đổi khi đổi tên peer; management đẩy network
    map mới cho client.
  - Sau khi đổi thành công, launcher cập nhật `AccountInfo.peer_name` bằng tên gateway trả về (gửi lại
    `Command::AccountLoaded`), không chờ `/me`.
- **Chưa xác minh** (hiến chương VII): client nhận `fqdn` mới sau bao lâu. Kiểm ở E2E (quickstart kịch bản 2).
  Fallback nếu chậm hơn 10 s: supervisor giữ tên ghi đè (`Command::PeerRenamed(name)`) cho `ConnectedInfo.name` tới
  khi `short_name()` khớp hoặc 2 phút. Chỉ làm fallback nếu E2E cho thấy cần.
- **Lưu ý**: tên trùng DNS label với peer khác nhận hậu tố IP (`may-an-12-7`) nếu account không bật
  `peer_hostname_collision_rejected`. Gateway đã chặn tên trùng nên chỉ xảy ra với peer ngoài danh sách gateway thấy.
  Launcher luôn hiện tên thực tế.

## R3. Quy tắc tên: một crate thuần dùng chung

- **Decision**: Crate mới `crates/polym-names` (không dependency), theo mẫu `polym-pwpolicy`:
  - `network(name) -> Report`: 1–63 ký tự, `a-z 0-9 -`, không bắt đầu/kết thúc bằng `-`, khác tên hiện tại (so không
    phân biệt hoa thường). Khớp `normalize_name` của gateway.
  - `windows(name) -> Report`: 1–15 ký tự, `A-Z a-z 0-9 -`, không toàn số, không bắt đầu/kết thúc bằng `-`.
  - `linux(name) -> Report`: như `network` nhưng giữ chữ hoa/thường người dùng gõ; hostnamectl tự chuyển.
  - `suggest(raw) -> String`: bỏ dấu tiếng Việt (bảng tĩnh, gồm `đ` → `d`), chữ thường, khoảng trắng và `_` → `-`, bỏ
    ký tự khác, gộp `--`, cắt `-` ở hai đầu, cắt theo giới hạn của loại tên.
  - `sync_name(host) -> String`: chữ thường của tên máy, dùng cho FR-015.
- Dùng ở: `polym-core` (orchestration), `polym-helper` (kiểm lại, FR-013), lệnh IPC `rename_check` (UI gọi khi gõ,
  như `PolicyList` gọi `polym_pwpolicy::evaluate`). Không viết lại quy tắc bằng TypeScript.
- **Rationale**: một nguồn quy tắc cho UI, core và helper; helper không kéo `polym-core` (tokio, reqwest).
  SC-002 kiểm bằng bảng test của crate này.
- **Alternatives considered**: quy tắc trong `polym-core`: helper phải phụ thuộc `polym-core`, binary to ra nhiều.
  Viết lại ở TS: hai nguồn dễ lệch.

## R4. `polym-helper.exe`: binary nâng quyền riêng (Windows)

- **Decision** (người dùng chọn 2026-12-14): crate mới `helper/`, package `polym-helper`, chỉ Windows.
  - Một lệnh: `polym-helper.exe rename-computer <name>`. Lệnh khác hoặc thiếu tham số: thoát 2.
  - Manifest `requireAdministrator` nhúng làm resource bằng `embed-resource` (đã có trong cây dependency của
    `tauri-build`) với `helper/polym-helper.rc` + `helper/polym-helper.manifest`. Cách dùng cờ linker MSVC
    (`/MANIFESTUAC`) đã thử và bỏ: máy dev và script phát hành dùng toolchain `x86_64-pc-windows-gnu`, nơi cờ này
    không có tác dụng (exe ra `asInvoker`). Đã kiểm exe build bằng GNU chứa đúng một `requestedExecutionLevel
    level="requireAdministrator"`.
  - Dependency: `windows-sys` (đã có trong workspace) và `polym-names`; build-dependency `embed-resource`.
  - Trình tự: kiểm tên bằng `polym_names::windows` (không tin launcher) → `NetGetJoinInformation`, nếu
    `NetSetupDomainName` thì thoát 4 → `SetComputerNameExW(ComputerNamePhysicalDnsHostname, name)` (đổi cả DNS hostname
    và NetBIOS, có hiệu lực sau khởi động lại) → thoát 0.
  - Mã thoát: xem [contracts/helper-cli.md](./contracts/helper-cli.md). Lỗi Win32 trả `1000 + mã Win32` để launcher
    đưa mã vào gói "Copy thông tin gửi admin".
  - Không ghi log riêng (tiến trình elevated có thể chạy dưới tài khoản admin khác); launcher ghi log theo mã thoát.
- **Rationale**: đúng hiến chương II (chỉ `polym-helper.exe` bật UAC). `SetComputerNameExW` là API mà
  `Rename-Computer` dùng bên dưới; gọi thẳng tránh chạy PowerShell elevated và bỏ được việc phân tích output.
- **Alternatives considered**:
  - Launcher tự chạy lại với `runas` và `--rename-computer`: không thêm binary nhưng phải sửa hiến chương; người dùng
    không chọn.
  - `Rename-Computer` qua PowerShell elevated: chậm, hộp UAC hiện "Windows PowerShell", lỗi là chuỗi theo ngôn ngữ máy.
  - Cờ linker MSVC `/MANIFESTUAC`: không chạy với toolchain GNU của máy phát hành.

## R5. Launcher gọi helper và đọc kết quả

- **Decision**:
  - Đường dẫn: `current_exe().parent()/polym-helper.exe`. Không có file: `RENAME_HELPER_MISSING`.
  - `ShellExecuteExW` với `lpVerb = "runas"`, `SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI`,
    `nShow = SW_HIDE`; chờ `WaitForSingleObject` trong `spawn_blocking`; `GetExitCodeProcess`. `CreateProcess` không
    dùng được (trả 740 với manifest `requireAdministrator`).
  - `ShellExecuteExW` thất bại với `ERROR_CANCELLED` (1223): người dùng huỷ hoặc không nhập được mật khẩu admin →
    `RENAME_CANCELLED`. Mã khác (chính sách chặn nâng quyền, ...) → `RENAME_ELEVATION_BLOCKED`.
  - Đúng một hộp UAC mỗi lần bấm (SC-003): launcher chạy helper đúng một lần; đổi tên trong mạng sau đó không cần
    quyền.
- **Rationale**: API chuẩn để chạy tiến trình elevated từ tiến trình thường; giữ launcher không elevated.

## R6. Tên Windows hiện tại, tên chờ hiệu lực, máy domain

- **Decision** (đọc được không cần quyền admin):
  - Tên hiện tại: `GetComputerNameExW(ComputerNamePhysicalDnsHostname)`.
  - Tên chờ: registry `HKLM\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters`, giá trị `NV Hostname`. Khác
    `Hostname` (so chính xác) thì đang chờ khởi động lại với tên `NV Hostname`.
  - Domain: `NetGetJoinInformation` → `NetSetupDomainName` thì thẻ Windows bị khoá (FR-018). Máy chỉ Entra ID (Azure
    AD) không bị khoá: ngoài phạm vi spec.
- **Rationale**: trạng thái "Đang chờ khởi động lại" (FR-016) suy ra từ chính Windows, nên đúng sau khi launcher thoát
  hay máy khởi động lại; không cần file trạng thái riêng. Đổi lần hai khi đang chờ: `NV Hostname` là tên mới nhất.

## R7. Khởi động lại

- **Decision**: sau xác nhận lần hai, chạy `shutdown.exe /r /t 0 /d p:2:4` (`CREATE_NO_WINDOW`). Người dùng thường có
  quyền khởi động lại; không cần UAC. Lỗi chạy lệnh → `RENAME_FAILED` với câu "Chưa khởi động lại được. Hãy khởi
  động lại máy bằng tay".
- **Alternatives considered**: `ExitWindowsEx` cần bật `SeShutdownPrivilege` bằng `AdjustTokenPrivileges` (thêm
  khoảng 20 dòng unsafe) mà không lợi gì cho người dùng.

## R8. Đồng bộ tên trong mạng sau khi đổi tên máy (FR-015)

- **Decision**: trong `polym-core`, hàm `rename_host` gọi `HostOs::rename`; chỉ khi thành công và `Snapshot` đang
  `Connected` mới gọi `Private::rename_peer(sync_name(name))`. Kết quả gồm hai phần: tên máy (ok) và tên trong mạng (ok /
  lỗi / bỏ qua vì chưa kết nối). Huỷ UAC hay lỗi tên máy thì không gọi gateway (FR-017).
- **Chưa xác minh**: sau khi khởi động lại, NetBird client có tự đổi tên peer theo hostname mới không. `/netbird-docs`
  chỉ nói tên peer "starts as the machine's hostname". Launcher đã đồng bộ ngay nên kết quả đúng ý trong cả hai trường
  hợp; E2E kịch bản 7 ghi lại hành vi thật vào `docs/spikes.md`.

## R9. Fedora

- **Decision**: `pkexec hostnamectl set-hostname <name>` (design 3.10). Tên đã kiểm bằng `polym_names::linux` trước
  khi gọi; truyền như một argv riêng, không qua shell.
  - Tên hiện tại: `/proc/sys/kernel/hostname`. Không có trạng thái chờ.
  - Mã thoát `pkexec`: 126 (người dùng đóng hộp / không được phép) → `RENAME_CANCELLED`; 127 (xác thực sai, không
    có polkit agent) hoặc không tìm thấy `pkexec` → `RENAME_ELEVATION_BLOCKED`; khác 0 còn lại → `RENAME_FAILED`.
  - Sau đó đồng bộ tên trong mạng như R8.
- **Hiến chương II**: điều khoản `polym-helper` nói về UAC trên Windows; Fedora dùng polkit của hệ thống, đúng
  `docs/design.md` 3.10. Không cần helper trên Fedora.

## R10. Đóng gói helper

- **Decision**:
  - `launcher/src-tauri/tauri.windows.conf.json` (file cấu hình theo nền tảng, Tauri tự gộp): `bundle.externalBin:
    ["binaries/polym-helper"]`. NSIS chép thành `polym-helper.exe` cạnh `polym-launcher.exe`. RPM không đổi.
  - Script npm `helper` (Windows): `cargo build -p polym-helper --profile release-launcher` rồi chép sang
    `launcher/src-tauri/binaries/polym-helper-x86_64-pc-windows-msvc.exe` (thư mục `binaries/` vào `.gitignore`).
    `beforeBuildCommand` và `beforeDevCommand` của `tauri.windows.conf.json` chạy nó trước.
  - `tauri-build` kiểm `externalBin` lúc build crate launcher: CI Windows chạy `npm --prefix launcher run helper`
    trước `cargo clippy`/`cargo test` có `polym-launcher`. Máy dev cũng vậy (ghi vào handoff).
  - Gỡ cài đặt: NSIS gỡ mọi file nó đã chép, gồm helper.
- **Đã kiểm (2026-12-14)**: `cargo check -p polym-launcher` trên Windows báo `resource path `binaries\polym-helper-<triple>.exe` doesn't exist` khi thiếu file, nên mọi lần build launcher trên Windows (kể cả `cargo test`/`clippy`) cần chạy `npm --prefix launcher run helper` trước. Script lấy triple từ `rustc -vV` (máy dev: `x86_64-pc-windows-gnu`, CI: `-msvc`). Helper bản `release-launcher`: 237 KB. Bộ cài NSIS (build 2026-12-14): `installer.nsi` chép `File /oname=polym-helper.exe` vào `$INSTDIR` (cạnh `polym-launcher.exe`) và `Delete $INSTDIR\polym-helper.exe` khi gỡ; bộ cài 5,42 MiB (trước 5,23 MiB).
- **Kích thước**: helper chỉ có `windows-sys` + `polym-names`, profile `release-launcher` (LTO, `panic = abort`): ước
  tính 150–300 KB. Bộ cài hiện 5,23 MiB, ngưỡng 15 MB.

## R11. Lỗi, log, cờ tính năng

- **Decision**:
  - Mã lỗi mới (6): `NAME_TAKEN` (khớp mã gateway), `RENAME_CANCELLED`, `RENAME_ELEVATION_BLOCKED`,
    `RENAME_DOMAIN_JOINED`, `RENAME_FAILED`, `RENAME_HELPER_MISSING`. Lỗi mạng dùng mã sẵn có (`NO_NETWORK`,
    `SERVER_ERROR`, `UPSTREAM_UNAVAILABLE`, `UNKNOWN_PEER`). Câu tiếng Việt ở `messages.ts`.
  - Log (FR-032): một dòng `info` mỗi lần đổi: `rename kind=network|host old=<tên> new=<tên> result=ok|<mã>
    win32=<n>`. Tên máy không phải bí mật.
  - `diag`: thêm `rename_line` vào gói admin (loại, tên mới, mã lỗi, mã Win32 nếu có).
  - Cờ `[features] rename_desktop` (đã parse ở `tools/mod.rs`, mặc định bật): tắt thì ẩn mục "Đổi tên" (FR-030).
- **Rationale**: giữ mẫu lỗi của 004–008 (`ErrorPanel`, "Thử lại", "Copy thông tin gửi admin").
