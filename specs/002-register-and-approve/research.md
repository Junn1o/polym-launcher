# Research: Đăng ký bằng lời mời và tự duyệt tài khoản

Nguồn: `docs/spikes.md` (S1, S2, S3), `/netbird-docs` (`docs/netbird-docs/src/pages/ipa/resources/users.mdx`
mục "Get invite information" và "Accept an invite"; `get-started/cli.mdx` mục `up`, `status`),
`docs/design.md` (3.1, 3.2, 3.4, 3.5, 5.1, 5.2, 6.3), `specs/001-polym-gateway-server/contracts/onboard-api.md`,
constitution v1.0.0.

## R1. Frontend

- **Decision**: Svelte 5 + Vite + TypeScript. Icon dùng `@lucide/svelte`, import từng icon để bundle chỉ
  chứa icon đã dùng.
- **Rationale**: Svelte biên dịch ra JS thuần, không mang runtime lớn. Bundle nhỏ giúp giữ bộ cài ≤ 15 MB
  (nguyên tắc I). Cú pháp gần HTML, dễ đọc cho các màn nhiều chữ tiếng Việt. Template Tauri 2 có sẵn.
- **Alternatives considered**: SolidJS (cũng nhẹ, nhưng JSX và reactivity tinh vi hơn cho phần form
  nhiều trạng thái); React (runtime nặng hơn, không cần).

## R2. Bố cục mã và ranh giới nền tảng

- **Decision**:
  - `crates/polym-core`: toàn bộ logic không phụ thuộc Tauri. Gồm state machine, parser `netbird status
    --json`, bộ phân loại lỗi `netbird up`, tách mã mời, client invite NetBird, client onboard, dịch lỗi,
    gói chẩn đoán, nguồn cờ tính năng. Code phụ thuộc OS nằm sau trait `NetbirdCli` (constitution IX).
  - `crates/polym-pwpolicy`: policy mật khẩu, không dependency. Launcher và gateway dùng chung.
  - `launcher/`: app Tauri 2. `launcher/src-tauri` (crate `polym-launcher`) chỉ là lớp mỏng: lệnh Tauri,
    phát sự kiện, cài đặt `NetbirdCli` cho Windows và Linux, ghi log ra file. `launcher/src` là Svelte.
- **Rationale**: Logic rủi ro (parser, phân loại, state machine) test được bằng `cargo test` trên mọi máy,
  kể cả CI Linux, không cần WebView. Gateway không phải kéo theo `reqwest`/Tauri khi dùng policy.
- **Alternatives considered**: để hết trong `src-tauri` (khó test, CI phải cài WebKitGTK cho cả test
  logic); gộp policy vào `polym-core` (gateway phải phụ thuộc crate nặng).

## R3. Policy mật khẩu

- **Decision**: `polym_pwpolicy::evaluate(password, confirm) -> Report` trả kết quả từng điều kiện:
  - `min_len`: ≥ 8 ký tự (đếm theo `char`).
  - `upper`: có ít nhất một `char::is_uppercase` (chữ hoa có dấu như `Ă`, `Đ` được tính).
  - `digit`: có ít nhất một chữ số `0`–`9`.
  - `special`: có ít nhất một ký tự không phải `char::is_alphanumeric` (khoảng trắng được tính).
  - `matches`: hai ô giống hệt nhau.
  - Hai điều kiện ẩn, chỉ hiện khi vi phạm: tối đa 128 ký tự; không có ký tự điều khiển hoặc xuống dòng.
  - `Report::ok()` khi tất cả đạt. Không cắt khoảng trắng.
  - Gateway chuyển `password::check_policy` sang gọi crate này. Thông báo `WEAK_PASSWORD` và test hiện có
    giữ nguyên.
- **Rationale**: Docs NetBird (`users.mdx`, Accept an invite) định nghĩa đúng 4 điều kiện, trong đó ký tự
  đặc biệt là "any character that is not a letter or digit, including spaces". Hai điều kiện ẩn khớp
  quyết định đã chốt của gateway (handoff §4), cần cho feature 003. Launcher chặt hơn NetBird ở hai điểm
  này nên không bao giờ gửi mật khẩu mà server sẽ từ chối vì chúng.
- **Chưa xác minh**: NetBird coi chữ số Unicode ngoài `0`–`9` là "digit" hay không. Launcher chỉ nhận
  `0`–`9`, nên trường hợp lệch chỉ làm launcher chặt hơn.
- Kiểm tra khi gõ: frontend gọi lệnh `password_check` qua IPC mỗi lần nội dung đổi. IPC nội bộ tiến trình,
  dưới 1 ms. Một nguồn quy tắc duy nhất, không viết lại bằng TypeScript.
- **Alternatives considered**: viết policy song song bằng TS (hai nguồn sự thật, dễ lệch); chỉ để server
  kiểm (không có phản hồi khi gõ, trái FR-005).

## R4. Tách mã mời

- **Decision**: hàm thuần `parse_invite_input(raw, domain) -> Result<InviteToken, InputError>`:
  1. Xoá ký tự ẩn: `U+200B`–`U+200D`, `U+2060`, `U+FEFF`, `U+00AD`. Xoá mọi khoảng trắng và xuống dòng ở
     bất kỳ vị trí nào (mã và link không chứa khoảng trắng hợp lệ).
  2. Nếu bắt đầu bằng `http://` hoặc `https://`: parse URL, yêu cầu host == `domain` (không phân biệt hoa
     thường) và đường dẫn `/invite`, lấy tham số `token`. Sai host hoặc thiếu `token` → `NotInvite`.
  3. Kiểm hình dạng: tiền tố `nbi_` + đúng 36 ký tự `[A-Za-z0-9]`. Sai → `NotInvite` (không gửi request).
  - Log chỉ ghi dạng rút gọn `nbi_ab…` (6 ký tự đầu, kiểu `TokenRef`).
- **Rationale**: S1 cho thấy mã có dạng `nbi_` + 36 ký tự, có checksum, link có dạng
  `https://vpn.junnio.online/invite?token=<mã>`. Kiểm host chặn việc dán link lạ.
- **Chưa xác minh**: bộ ký tự của 36 ký tự (S1 chỉ thử mã toàn số và mã sai độ dài). Test E2E với một mã
  thật MUST xác nhận; nếu có ký tự khác (ví dụ `-`, `_`) thì nới regex. Checksum để server kiểm.
- **Alternatives considered**: tự kiểm checksum (thuật toán chưa rõ, server đã kiểm); nhận link mọi host
  (dán nhầm link của server khác sẽ gửi request vô ích).

## R5. Client lời mời NetBird

- **Decision**:
  - `GET https://{domain}/api/users/invites/{token}` và `POST …/{token}/accept` body `{"password": "…"}`.
    Không gửi header `Authorization` (S1, constitution III).
  - `reqwest` + rustls, timeout 15 s, không retry tự động (accept không idempotent).
  - Dịch kết quả (match chuỗi con không phân biệt hoa thường trên `message`):

    | Kết quả | Lỗi launcher |
    |---|---|
    | GET 200, `valid == false`, hoặc `expires_at` < bây giờ | `InviteExpired` |
    | 422 `invalid invite token`, 404 | `InviteInvalid` |
    | `message` chứa `expired` | `InviteExpired` |
    | `message` chứa `already exists` hoặc `already registered` | `EmailTaken` |
    | 400/422 `message` chứa `password` | `WeakPassword` |
    | lỗi kết nối, DNS, TLS, timeout | `NoNetwork` |
    | 5xx, hoặc mã/thông báo không khớp dòng nào | `ServerError` (kèm HTTP status trong gói chẩn đoán) |

  - Accept trả 200 `{"success": true}` → thành công.
- **Rationale**: Docs ghi cả hai endpoint "unauthenticated and protected by the token itself". S1 xác nhận
  `422 {"message":"invalid invite token: …"}` với mã sai.
- **Chưa xác minh** (S1 còn mở, gắn với feature này): response 200 thật, mã lỗi khi mã hết hạn, đã dùng,
  email đã có tài khoản. Test E2E MUST tạo lời mời thật, lưu response đã ẩn email làm fixture
  `crates/polym-core/tests/fixtures/invite-*.json`, rồi chỉnh bảng trên. Dòng `ServerError` là fallback
  bắt buộc (constitution VII).
- **Alternatives considered**: proxy qua gateway (không cần PAT nên không cần proxy; S1 đã bỏ
  `/polym/onboard/invite/*`).

## R6. Gọi NetBird CLI

- **Decision**: trait `NetbirdCli` trong `polym-core`:
  - `locate()`: Windows `%ProgramFiles%\NetBird\netbird.exe`, rồi `PATH`. Linux `/usr/bin/netbird`, rồi
    `PATH`. Không thấy → `NotInstalled`.
  - `status()`: chạy `netbird status --json`, timeout 5 s, parse các field ở S3.
  - `up(management_url)`: chạy `netbird up --management-url https://{domain}:443` ở user context, không
    `--no-browser` (để client tự mở trình duyệt). Đọc stdout/stderr theo dòng. Dòng đầu tiên có URL
    `https://{domain}/…` được giữ lại làm `login_url` cho nút "Mở lại trình duyệt". Tiến trình kết thúc
    khi kết nối xong hoặc lỗi.
  - `down()`: `netbird down`, dùng khi `management.url` sai (design 3.2 bảng S3).
  - Windows: mọi tiến trình con chạy với `CREATE_NO_WINDOW`, không hiện cửa sổ console.
  - Timeout 5 phút cho cả luồng đăng nhập: hết giờ thì kill tiến trình `up`, báo `LoginTimeout`.
- **Rationale**: Daemon NetBird chạy dạng service; CLI ở user context chỉ gửi yêu cầu tới daemon
  (`cli.mdx`), nên không cần quyền admin (constitution II). Bắt URL cho phép mở lại trình duyệt mà không
  chạy lại `up`.
- **Chưa xác minh**:
  - Chuỗi stdout chứa URL đăng nhập. Fallback: không bắt được URL thì nút "Mở lại trình duyệt" kill và
    chạy lại `up`.
  - Trên Fedora, user thường có quyền ghi socket daemon hay không. Nếu không, launcher báo lỗi cụ thể và
    tính năng coi như chưa hỗ trợ trên Fedora (constitution IX cho phép, MUST ẩn có chủ đích).
- **Alternatives considered**: JSON socket của daemon (`client/json-socket`, phải bật bằng cấu hình
  service, cần admin); `--foreground-mode` (chạy client trong tiến trình launcher, cần quyền tạo
  interface).

## R7. Nhận diện chờ duyệt và bị khoá

- **Decision**: hàm thuần `classify(up: Option<&UpOutcome>, status: &Status) -> Signal`, test viết trước
  (constitution X), fixture lấy từ S3 (client 0.84.1, ghi version trong tên file):
  1. `daemonStatus == Connected` → `Connected`.
  2. stderr/stdout của `up` hoặc `management.error` chứa `pending approval` → `Pending`.
  3. Chứa `user is blocked` → `Blocked`.
  4. `LoginFailed` → `LoginFailed`. `SessionExpired` → `SessionExpired`.
  5. `up` đã kết thúc lỗi, `daemonStatus` là `NeedsLogin` hoặc `Idle`, không có chuỗi nào ở trên →
     `Ambiguous`.
  - Thứ tự 2 trước 3: user pending có cả `pending_approval` và `blocked` = true (S2), nhưng management trả
    thông báo pending.
  - `Ambiguous` → gọi `GET /polym/onboard/pending`: không rỗng → `S_PENDING`, rỗng → `S_WELCOME` kèm
    "Đăng nhập chưa xong. Hãy thử lại" (Clarify Q2). Lỗi gọi `/pending` → `S_ERROR` với nút "Thử lại".
- **Chưa xác minh** (S3 còn mở, gắn với feature này): chuỗi lỗi thật mà `netbird up` in ra và
  `management.error` khi pending. Test E2E MUST chạy với một tài khoản Google pending thật và thêm output
  thật vào fixture.

## R8. State machine và luồng sự kiện

- **Decision**:
  - `polym-core::flow::Supervisor` là một task tokio duy nhất giữ `AppState`. Mọi thay đổi trạng thái đi qua
    nó. UI nhận `Snapshot` qua sự kiện Tauri `state-changed` và gửi hành động qua lệnh Tauri.
  - Khởi động: `locate` → `status` → map theo bảng R7/design 3.1. `management.url` sai → `down` rồi `up`.
  - Poll `status` mỗi 1,5 s trong lúc `up` đang chạy hoặc đang ở `Connecting`; dừng poll khi đã
    `Connected` ổn định (feature sau sẽ theo dõi mất kết nối).
  - Supervisor dùng `Clock` và `NetbirdCli` dạng trait để test bằng đồng hồ giả và CLI giả.
- **Rationale**: Một chủ sở hữu trạng thái tránh hai luồng `up` chạy song song (ví dụ bấm "Đăng nhập lại"
  khi đang chờ). Frontend chỉ vẽ theo snapshot, nên khởi động lại launcher luôn về đúng màn (edge case
  "đóng launcher giữa chừng").
- **Alternatives considered**: state machine trong frontend (khó test, mất trạng thái khi reload WebView).

## R9. Sau khi duyệt

- **Decision**:
  - Từ luồng tự động (`S_PENDING`): duyệt thành công → chạy lại `up`. Nếu kết quả vẫn `Pending` thì chờ
    5 s rồi chạy lại, tổng tối đa 30 s kể từ lúc duyệt (FR-024). Hết 30 s → `S_ERROR`
    "Đã duyệt nhưng chưa vào được mạng" kèm "Thử lại".
  - `409 NOT_PENDING` → "Tài khoản này đã được duyệt", làm mới danh sách, rồi chạy luồng như duyệt thành
    công (edge case).
  - `404 NOT_FOUND` → "Không tìm thấy tài khoản này. Có thể tài khoản đã bị xoá", làm mới danh sách.
  - Từ mục menu "Duyệt TK" khi đã `Connected`: chỉ báo "Đã duyệt", không gọi `up`/`down` (FR-029).
- **Rationale**: S3: client gặp `PermissionDenied` thì dừng retry, nên phải gọi `up` lại. Approve trên
  management có hiệu lực ngay nhưng có thể trễ vài giây ở lần đăng nhập tiếp.

## R10. Client onboard (gateway)

- **Decision**:
  - Gốc `https://{domain}/polym/onboard`. `GET /pending` và `POST /approve {user_id}` theo
    `specs/001-polym-gateway-server/contracts/onboard-api.md`. Timeout 10 s.
  - Dịch `error.code`: `NOT_PENDING`, `NOT_FOUND`, `UPSTREAM_UNAVAILABLE` → thông báo riêng; mã khác và
    lỗi mạng → `ServerError`/`NoNetwork`.
  - `idp`: `google` → biểu tượng và nhãn "Google"; `local` → biểu tượng thư và nhãn "Email"; `other` →
    biểu tượng người và nhãn "Khác".
  - Tự làm mới 15 s chạy ở frontend khi màn duyệt đang mở (timer huỷ khi rời màn). Thời gian tương đối dùng
    `Intl.RelativeTimeFormat("vi")` trên `registered_at_estimate`, tính lại mỗi lần render và mỗi 30 s.
- **Rationale**: Gateway đã triển khai và đã chạy trên server thật (001, PR #1). Danh sách vài chục dòng,
  một request; SC-005 (< 3 s) nằm trong timeout.

## R11. Log, bí mật, và "Copy thông tin gửi admin"

- **Decision**:
  - `tracing` + `tracing-appender`, file `%LOCALAPPDATA%\Polym\logs\launcher.log` hoặc
    `~/.local/share/polym/logs/launcher.log`, xoay theo ngày, giữ 7 file.
  - Mật khẩu: kiểu `Secret` (bọc `zeroize::Zeroizing<String>`, `Debug`/`Display` in `***`). Chỉ sống trong
    lệnh `invite_accept`, bị xoá sau khi gửi. Frontend xoá giá trị ô mật khẩu khi rời màn (không xoá khi
    "Thử lại", theo edge case).
  - Mã mời: kiểu `InviteToken` có `Debug`/`Display` rút gọn; chỉ `expose()` khi dựng URL.
  - Gói chẩn đoán: mã lỗi, version launcher, OS, version NetBird client (nếu có), 50 dòng log cuối. Trước
    khi copy, quét và che mọi chuỗi khớp `nbi_[A-Za-z0-9]{8,}` (phòng thủ thêm).
  - Test SC-006: chạy luồng tạo tài khoản và duyệt với mock, rồi quét file log và gói chẩn đoán, không được
    chứa mật khẩu mẫu hay mã mời đầy đủ.
- **Rationale**: Constitution "Log" và VIII; FR-007, FR-040, FR-042.

## R12. Cờ `approve_pending`

- **Decision**: trait `FeatureSource { fn approve_pending(&self) -> bool }`.
  - 002 dùng `FileFeatureSource`: đọc file theo định dạng `launcher.toml` bằng `polym_toolcfg::parse`, lấy
    `features.approve_pending`. Đường dẫn: biến môi trường `POLYM_LAUNCHER_TOML` nếu có, ngược lại chưa có
    nguồn nào (feature 005 sẽ trỏ tới ổ tool).
  - Không có file, file lỗi, hoặc thiếu khoá → `true` (Clarify Q3).
- **Rationale**: Dùng đúng parser và định dạng mà 005 dùng, nên 005 chỉ đổi đường dẫn. Biến môi trường cho
  phép test thủ công bật/tắt mà không cần ổ mạng.

## R13. Đóng gói, kích thước, một phiên bản

- **Decision**:
  - Tauri 2 bundler NSIS `installMode: "currentUser"` (cài `%LOCALAPPDATA%`, không UAC). WebView2 dùng
    `embedBootstrapper` (Win10 cũ chưa có WebView2 vẫn cài được, thêm ~1,8 MB).
  - Fedora: bundle RPM, phụ thuộc `webkit2gtk4.1`.
  - Plugin: `single-instance` (tránh hai supervisor chạy hai `up`), `opener` (mở URL đăng nhập),
    `clipboard-manager` (copy gói chẩn đoán). Chưa dùng `updater`, `notification`, `dialog` (feature sau).
  - Profile release: `opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"` cho crate
    launcher.
  - CI MUST đo kích thước file `.exe` NSIS, fail nếu > 15 MB (constitution I). RAM idle đo thủ công
    (quickstart).
- **Rationale**: Tauri 2 với WebView hệ thống thường cho bộ cài 3–8 MB.
- **Alternatives considered**: MSI (WiX) per-machine (cần admin); `downloadBootstrapper` (lỗi khi máy
  không có Internet tốt lúc cài).

## R14. Bảo mật frontend

- **Decision**: CSP `default-src 'self'; connect-src ipc: http://ipc.localhost; img-src 'self' data:`.
  Frontend không tự gọi mạng. Capabilities Tauri chỉ mở các lệnh của app, `opener` chỉ cho URL `https://`
  có host == `domain`, clipboard chỉ ghi.
- **Rationale**: Mật khẩu và mã mời chỉ đi qua core Rust. Giảm bề mặt nếu WebView bị chèn nội dung.

## R15. Domain và cấu hình build

- **Decision**: `domain` cố định lúc build qua biến môi trường `POLYM_DOMAIN` (mặc định
  `vpn.junnio.online`), đọc bằng `option_env!` trong `polym-core`. Management URL là
  `https://{domain}:443`, onboard là `https://{domain}/polym/onboard`.
- **Rationale**: D14 coi bản build là tin cậy; một server duy nhất. Đổi server chỉ cần build lại.

## R16. Kiểm thử

- **Decision**:
  - `cargo test -p polym-core`: test viết trước cho parser status, `classify`, `parse_invite_input`, bảng
    dịch lỗi; test tích hợp client invite/onboard bằng wiremock; test `Supervisor` với `NetbirdCli` giả và
    đồng hồ giả (luồng đăng ký, chờ duyệt, retry 30 s, blocked, ambiguous rỗng/không rỗng).
  - `cargo test -p polym-pwpolicy`: bảng ca (có dấu, khoảng trắng, emoji, xuống dòng, 7/8/128/129 ký tự).
  - Frontend: `vitest` cho hàm thuần (thời gian tương đối, map `idp`, chọn màn theo snapshot). Không test
    DOM tự động ở feature này.
  - E2E thủ công trên server thật theo `quickstart.md` (chưa có staging, constitution TODO(STAGING_SERVER)),
    gồm hai việc còn mở S1 và S3.
- **Rationale**: Mọi logic rủi ro nằm trong core và test được không cần WebView.
