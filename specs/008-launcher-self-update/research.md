# Research: Launcher tự cập nhật

Nguồn: `tauri-plugin-updater` 2.14 (docs.rs), https://v2.tauri.app/plugin/updater/, template NSIS của Tauri
(`installer.nsi`, nhánh `dev`), code gateway `gateway/src/private/release.rs`, `docs/design.md` 3.11. Ngày 2026-12-13.

## R1. Dùng `tauri-plugin-updater` chỉ cho bước cài

- Decision: thêm `tauri-plugin-updater` 2 (`default-features = false`, `features = ["rustls-tls"]`). Kiểm tra, quyết
  định bắt buộc/tuỳ chọn, tải và kiểm chữ ký nằm trong `polym-core::update`. Plugin chỉ dùng ở bước cuối:
  `updater_builder().endpoints([<private_base>/release]).timeout(30 s).build()?.check()` rồi `Update::install(bytes)`
  với bytes của gói đã tải sẵn.
- Rationale:
  - Hiến chương VI yêu cầu chữ ký Tauri updater. `install(bytes)` tự `verify` lại trước khi chạy bộ cài, nên gói sai
    chữ ký không bao giờ được cài, kể cả khi code của mình sai.
  - Plugin không tải tiếp được (`download` trả `Vec<u8>`, không có Range), không biết `min_supported`, không tải nền.
    FR-030 và Clarifications Q2 cần cả ba.
  - Logic trong `polym-core` test được trên mọi nền tảng, không cần Tauri.
- Plugin từ chối endpoint `http` ngay lúc khởi động (launcher panic, gặp ở E2E 2026-12-14) trừ khi
  `plugins.updater.dangerousInsecureTransportProtocol = true`. Bật cờ này: gateway chỉ nghe trong đường hầm
  WireGuard (hiến chương V) và mọi gói đều được kiểm chữ ký hai lần. Test `update_verify.rs` giữ cờ đi cùng endpoint
  `http`.
- Alternatives:
  - Dùng trọn `download_and_install`: không tải tiếp, không tải nền, không test được. Loại.
  - Tự chạy bộ cài NSIS (`/P /UPDATE /R`): tự lo cờ NSIS, thoát app, và lệch hiến chương VI nếu quên verify. Loại.

## R2. Định dạng manifest

- Decision: `manifest.json` là JSON tĩnh của Tauri cộng hai trường riêng:
  `{ "version", "notes", "pub_date", "min_supported", "platforms": { "windows-x86_64": { "url", "signature" } },
  "fedora": { "url" } }`. Chi tiết ở [contracts/update-manifest.md](./contracts/update-manifest.md).
- Rationale:
  - Tauri kiểm mọi mục trong `platforms` phải đủ `url` và `signature`. Đặt RPM vào `platforms` thì phải ký RPM theo
    kiểu Tauri, trong khi Fedora chỉ thông báo (Clarifications Q3). Nên RPM nằm ở trường riêng `fedora`.
  - Trường lạ ở mức trên cùng: đã xác minh trong mã nguồn `tauri-plugin-updater` 2.14.1 (2026-12-14):
    `RemoteRelease` deserialize qua struct không có `deny_unknown_fields`, nên `min_supported` và `fedora` bị bỏ qua.
    `pub_date` phải là RFC 3339 nếu có.
  - `url` là URL tuyệt đối tới gateway private (`http://100.89.253.110:7000/release/<file>`), vì plugin tải từ đó khi
    cần (không dùng ở luồng bình thường, nhưng phải hợp lệ).
- Alternatives: manifest riêng của Polym + endpoint động 204/200 cho Tauri: cần sửa gateway. Loại.

## R3. Quyết định cập nhật (hàm thuần, test-first)

- Decision: `decide(current, manifest, target) -> Decision`:
  - Không có gói cho `target` (Windows: `platforms["windows-x86_64"]`; Fedora: `fedora`) → `NoPackage` (log, không hiện).
  - `version <= current` → `UpToDate` (không bao giờ hạ, FR-003), kể cả khi `current < min_supported` (log cảnh báo).
  - `current < min_supported` → `Required`. Trường hợp `min_supported > version` (admin đặt sai): vẫn `Required` lên
    `version`, log cảnh báo.
  - Còn lại → `Optional`.
- So sánh bằng crate `semver` (đã có trong `Cargo.lock`). Phiên bản có tiền tố `v` được chấp nhận như Tauri. Bản
  pre-release (`1.3.0-rc.1`) so theo semver; không có quy tắc riêng.
- Manifest hỏng, thiếu trường, phiên bản không hợp lệ → `ManifestError`, bỏ qua lần kiểm này (FR-002).

## R4. Lịch kiểm tra

- Decision: task `update` trong `polym-core` theo dõi `watch::Receiver<Snapshot>`:
  - Lần đầu `Connected` trong phiên: kiểm ngay.
  - Sau đó mỗi 6 giờ khi đang `Connected` (tính từ lần kiểm thành công gần nhất; mất kết nối thì đợi tới lần
    `Connected` kế tiếp nếu đã quá hạn).
  - Lệnh "Kiểm tra cập nhật": kiểm ngay, trả kết quả cho UI.
  - Lỗi mạng: không hiện gì ở lần tự động; thử lại sau 15 phút, tối đa tới hạn 6 giờ kế tiếp.
- Rationale: Clarifications Q2. Gateway chỉ trả một file JSON nhỏ, 50 máy × 4 lần/ngày không đáng kể.

## R5. Tải nền tải tiếp được

- Decision: thấy bản mới (tuỳ chọn hoặc bắt buộc, chỉ Windows) thì tải ngay vào
  `%LOCALAPPDATA%\Polym\updates\<version>\<tên file>.part` bằng `reqwest` + `Range: bytes=<đã có>-`.
  - 206 → ghi tiếp; 200 → ghi lại từ đầu; 416 → coi là đủ và kiểm chữ ký.
  - Tải xong: `rename` bỏ `.part`, kiểm chữ ký (R6). Sai chữ ký → xoá thư mục, lỗi `UPDATE_SIGNATURE`, không thử lại tự
    động với cùng phiên bản trong phiên này.
  - Trước khi tải: dung lượng trống phải ≥ kích thước gói + 50 MiB (lấy từ `Content-Length` của `HEAD`), không thì
    `UPDATE_DISK_FULL` kèm dung lượng cần.
  - Chỉ giữ thư mục của phiên bản mới nhất; thư mục khác bị xoá lúc khởi động và khi bắt đầu tải bản mới.
  - Tải nền giới hạn tốc độ? Không: gói ~5 MiB trong mạng công ty.
- Gateway: `ServeFile` của `tower-http` đã hỗ trợ `Range` (test `contract_release.rs` của 001). Không sửa gateway.
- Ngắt giữa chừng (mất mạng, thoát launcher): lần kiểm kế tiếp thấy `.part` và tải tiếp.

## R6. Kiểm chữ ký trong `polym-core`

- Decision: crate `minisign-verify` (đã là dependency của plugin, không thêm gì vào bộ cài). Chữ ký Tauri là base64 của
  file chữ ký minisign; khoá công khai là base64 của file khoá công khai minisign. `verify(pubkey_b64, sig_b64, bytes)`.
- Khoá công khai: hằng `UPDATE_PUBKEY` trong `polym-core::update`. Test so sánh hằng này với
  `plugins.updater.pubkey` trong `launcher/src-tauri/tauri.conf.json` để hai chỗ không lệch.
- Fixture test-first: một cặp khoá **chỉ dùng cho test** sinh bằng `tauri signer generate`, commit khoá công khai, một
  file mẫu và chữ ký của nó; không commit khoá riêng của cặp test. Thêm các ca: sửa 1 byte, chữ ký của khoá khác, chữ ký
  rỗng, base64 hỏng.

## R7. Cài và khởi động lại trên Windows

- Decision: `tauri.conf.json` đặt `plugins.updater.windows.installMode = "passive"`. Bấm "Cập nhật":
  1. Nếu có việc sẽ bị gián đoạn (R9) → hỏi xác nhận.
  2. Gói chưa sẵn → hiện tiến trình tải (R5).
  3. Ghi `settings.json` khoá `updated_from = <bản hiện tại>`, đóng gọn task gửi file (lưu trạng thái như khi thoát).
  4. `check()` qua plugin, đối chiếu `update.version` với bản đã tải, `update.install(bytes)`.
- Plugin tự thoát app trước khi bộ cài chạy. Đã xác minh trong mã nguồn plugin 2.14.1: bộ cài NSIS nhận
  `/P /UPDATE` và cờ khởi động lại của chế độ passive khi `restart_after_install = true` (mặc định). E2E vẫn kiểm
  launcher có tự mở lại không.
- Không UAC: `installMode: currentUser` → `RequestExecutionLevel user` (template NSIS). Đúng D1 và hiến chương II.
- Cài bị ngắt (FR-035): NSIS chép đè file trong `%LOCALAPPDATA%\Polym`; tắt máy giữa chừng có thể để lại exe hỏng.
  Không có cách gọn để cài nguyên tử với NSIS per-user; chấp nhận rủi ro, bộ cài đầy đủ trên `R:\launcher\` là đường
  khôi phục (ghi trong quickstart). SC-006 kiểm bằng E2E: huỷ bộ cài ở bước đầu (trước khi chép) thì bản cũ vẫn mở.
- "Đã cập nhật lên X" (FR-034): lúc khởi động, `updated_from` có giá trị và khác bản đang chạy → hiện một lần rồi xoá
  khoá. Cùng giá trị (cài thất bại) → xoá khoá, log.
- Dữ liệu người dùng (FR-036): mọi thứ ở `%LOCALAPPDATA%\Polym\` ngoài thư mục cài (`settings.json`, `transfers\`,
  `tools\`, `logs\`) và Credential Manager không bị bộ cài chạm tới.
- Hook gỡ cài đặt của 004 (`windows/hooks.nsh`, `NSIS_HOOK_PREUNINSTALL` chạy `--cleanup-drives`) MUST NOT chạy khi
  cập nhật: template NSIS có thể gọi uninstaller cũ với `/UPDATE` khi cài đè, và hook đó gỡ ổ, credential Samba, mục
  Intranet. Đã xác minh trong template NSIS của `@tauri-apps/cli` đang cài (2026-12-14): khi cài đè, bộ cài chạy
  uninstaller cũ kèm `/UPDATE`, và `un.onInit` đặt `$UpdateMode = 1`. Hook bỏ qua khi `$UpdateMode = 1`. Hook nằm
  trong uninstaller của bản **cũ**, nên chỉ có tác dụng từ lần cập nhật đi từ bản đã có hook mới; lần cài đè lên
  0.1.0 vẫn gỡ ổ (launcher gắn lại khi kết nối). E2E kiểm ổ và credential còn nguyên.

## R8. Khoá màn hình khi bắt buộc

- Decision: `UpdateView.required = true` thì `App.svelte` chỉ vẽ màn "Cần cập nhật" (mọi trạng thái kết nối), StatusBar
  vàng "Cần cập nhật". Backend chặn cùng lúc (SC-002 test được):
  - `tool_run`, `transfer_send`, `transfer_send_inbox`, `transfer_resume`, `inbox_save` trả `UPDATE_REQUIRED`.
  - "Nhận file" coi như tắt (listener dừng) qua `ReceiveSettings`, không đổi `settings.json`.
  - Ổ mạng giữ nguyên (không gỡ): công cụ đang chạy có thể đang dùng `T:`.
- Khoá giữ tới khi cài xong. Khởi động lại khi chưa kết nối: chưa biết manifest, không khoá (FR-004); khoá lại ngay khi
  lần kiểm đầu trả `Required`.

## R9. Việc bị gián đoạn khi cài (FR-033)

- Decision: lệnh `update_blockers` trả danh sách: lần gửi/nhận đang chạy (`TransfersView`), công cụ console có cửa sổ
  log đang chạy (`RunRegistry`). Rỗng thì cài ngay; có thì hiện `ConfirmDialog` liệt kê, nút "Vẫn cập nhật".
- Công cụ đang chạy không bị dừng: job object của 005 không có `KILL_ON_JOB_CLOSE` (E2E 005: thoát launcher, `app.exe`
  vẫn chạy). Tool console mất log (pipe gãy) — đó là lý do liệt kê.
- Lần gửi dở: trạng thái đã lưu ở `transfers\` (006), "Gửi tiếp" sau khi mở lại.

## R10. Fedora

- Decision: cùng task kiểm tra với `target = Fedora`. `Decision` dùng `fedora.url`. Không tải, không cài. Nút
  "Tải bản mới" mở URL bằng `tauri-plugin-opener` (trình duyệt tải qua VPN; gateway cho mọi IP trong mạng).
- Màn khoá bắt buộc vẫn có trên Fedora; nút "Tải bản mới" thay "Cập nhật"; thêm câu "Cài xong hãy mở lại Polym".

## R11. Phát hành: ký trên máy dev

- Decision (Clarifications Q4):
  - Sinh khoá một lần: `npm --prefix launcher run tauri signer generate -- -w %USERPROFILE%\.polym\updater.key` (có mật
    khẩu). Khoá công khai đưa vào `tauri.conf.json` và `UPDATE_PUBKEY`. Khoá riêng không vào repo, CI hay server.
  - `bundle.createUpdaterArtifacts` để `false` trong `tauri.conf.json` (bật thì build CI không có khoá sẽ fail). Script
    phát hành bật bằng `tauri build --config` (JSON ghi đè).
  - Script `scripts/release.ps1` (PowerShell 5.1, chạy trên máy dev): xem [contracts/release-script.md](./contracts/release-script.md).
  - Manifest sinh và kiểm bằng chính code của launcher: ví dụ `cargo run -p polym-core --example release_manifest`
    dùng `update::manifest::build` và `update::verify`, nên manifest phát hành luôn parse được bởi launcher.
  - Chép lên `/disk/polym/release/launcher/` qua `scp` (ACL cho `junnio` ghi được, đã kiểm 2026-12-13); manifest chép
    dưới tên tạm rồi `mv` để launcher không đọc manifest dở.
- Mất khoá riêng: không phát hành được bản mới cho máy đã cài; phải cài tay bản có khoá mới trên từng máy. Script nhắc
  sao lưu khoá lần đầu. Sao lưu và thay khoá ngoài phạm vi (spec).
- Bản đầu tiên có 008 phải cài tay (bản 0.1.0 không có updater).

## R12. Phiên bản

- Nguồn duy nhất: `version` của workspace (`Cargo.toml`); `tauri.conf.json` không đặt `version` để Tauri lấy từ
  `Cargo.toml` của `src-tauri` (`version.workspace = true`). Launcher đọc bằng `app.package_info().version`.
- Script phát hành không tự tăng phiên bản: kiểm `-Version` trùng với workspace và cây git sạch.

## R13. Ảnh hưởng tới ngưỡng nhẹ

- `tauri-plugin-updater` không feature `zip`: kéo `minisign-verify`, `semver`, `tempfile`, `http` (đã có), `reqwest`
  (đã có, cùng `rustls-tls`). Ước tính +0,2–0,4 MiB bộ cài (hiện 5,23 MiB; ngưỡng 15 MB). Đo ở E2E.
- Task kiểm tra ngủ 6 giờ; tải nền chỉ khi có bản mới. RAM idle không đổi đáng kể.
