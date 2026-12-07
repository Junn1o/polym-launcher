<!--
Sync Impact Report (2026-12-07)
- Version change: 1.0.0 → 1.0.1 (PATCH: làm rõ câu chữ)
- Modified principles: I. Nhẹ. Ngưỡng 80 MB chỉ tính tiến trình launcher; RAM của WebView2 đo và ghi
  riêng, không chặn. Chủ dự án duyệt ngày 2026-12-07 sau số đo T062 của feature 002 (launcher 9,9 MB,
  tổng kể cả WebView2 231,7 MB).
- Kế hoạch chuyển đổi: feature 002 thêm chế độ chạy nền (đóng cửa sổ thì huỷ WebView, còn icon khay),
  để lúc idle thật sự chỉ còn tiến trình launcher.
- Templates: không sửa.

Sync Impact Report (2026-12-06)
- Version change: (template, chưa phê chuẩn) → 1.0.0
- Modified principles: không có (lần phê chuẩn đầu tiên). Nguồn: docs/design.md mục 6.1.
  Template có 5 principle, hiến chương này dùng 10 principle theo mục 6.1.
- Added sections:
  - Core Principles I–X
  - Ràng buộc kỹ thuật và bảo mật (lấy từ quyết định D1–D14 và docs/spikes.md)
  - Quy trình phát triển và cổng chất lượng
  - Governance
- Removed sections: không có
- Templates: không sửa (theo scope của /speckit-constitution). plan/spec/tasks template đọc
  file này lúc chạy. Constitution Check trong plan-template phải map tới các principle I–X.
- Deferred TODOs:
  - TODO(STAGING_SERVER): Principle X yêu cầu server NetBird staging, nhưng hiện chỉ có một
    server thật (junnio-homelab). Cần chỉ định staging, hoặc chốt quy tắc test trên server thật.
-->

# Polym Launcher Constitution

## Core Principles

### I. Nhẹ

- Bộ cài Windows MUST ≤ 15 MB. RAM (private working set) của tiến trình launcher khi idle MUST ≤ 80 MB.
  Các tiến trình WebView của hệ thống (`msedgewebview2.exe`, WebKitGTK) không tính vào ngưỡng này, nhưng
  MUST được đo và ghi lại ở mỗi PR đổi giao diện.
- Mỗi dependency mới MUST được đánh giá ảnh hưởng tới hai ngưỡng trên trước khi thêm.
- CI MUST đo kích thước bộ cài cho mỗi bản build. Vượt ngưỡng thì build fail.

Lý do: người dùng cài trên máy văn phòng phổ thông. Launcher chạy nền suốt ngày.

### II. Đặc quyền tối thiểu

- Thao tác thường ngày MUST chạy không cần quyền admin. Launcher cài per-user vào
  `%LOCALAPPDATA%`.
- Chỉ `polym-helper.exe` được phép bật UAC, và chỉ cho đúng 3 lệnh: `install-netbird`,
  `firewall-p2p`, `rename-computer`. Thêm lệnh thứ tư MUST sửa hiến chương này.
- Map ổ mạng (`net use`, `cmdkey`) MUST chạy ở user context, không bao giờ elevated.
- Trên server, gateway MUST chỉ gọi được `polym-nb-passwd` qua sudoers. Không cấp sudo rộng hơn.

Lý do: elevated sai chỗ làm ổ mạng biến mất khỏi phiên user, và mở rộng bề mặt tấn công.

### III. PAT chỉ nằm trên server

- PAT admin NetBird MUST chỉ nằm ở `/etc/polym/pat` (0600) trên server, do `polym-gateway`
  đọc.
- PAT MUST NOT xuất hiện trong binary, repo, log, CI secret của client, hay trong chat.
- Mọi thao tác cần PAT MUST đi qua gateway. Thao tác management không cần PAT (ví dụ invite
  get/accept, theo spike S1) thì launcher gọi thẳng management.

Lý do: binary coi là tin cậy nhưng có thể bị sao chép. PAT là khoá admin toàn mạng.

### IV. Danh tính = NetBird

- Trong mạng, danh tính MUST suy ra theo chuỗi IP nguồn → peer (`GET /api/peers`) → user.
- MUST NOT xây hệ đăng nhập, session hay mật khẩu riêng cho Polym.
- Đăng nhập, đăng ký, duyệt user và đổi mật khẩu MUST dùng cơ chế của NetBird: embedded IdP,
  invite, approve, admin CLI.

Lý do: một nguồn danh tính duy nhất. Thu hồi user trong NetBird là thu hồi luôn quyền Polym.

### V. Chỉ qua VPN

- Mọi dịch vụ Polym (gateway private, Samba, P2P) MUST chỉ nghe trên IP NetBird (`wt0`) và
  chỉ nhận kết nối từ dải NetBird.
- Ngoại lệ duy nhất: `/polym/onboard/*` trên domain NetBird, qua Traefik có sẵn. Không thêm
  domain, không mở cổng public mới.
- Cổng nội bộ phía sau Traefik MUST bị firewall giới hạn chỉ nhận từ subnet Docker của Traefik.

Lý do: không lộ dịch vụ ra Internet. Máy chưa vào VPN chỉ cần đúng các thao tác onboard.

### VI. Nguồn cài và cập nhật đáng tin

- NetBird client MUST tải từ GitHub release chính thức của `netbirdio/netbird`, đúng OS/arch,
  và MUST kiểm checksum trước khi cài.
- Bản cập nhật launcher MUST có chữ ký Tauri updater hợp lệ. Sai chữ ký thì từ chối cài.
- Máy user MUST NOT dùng setup key. Peer luôn gắn với user.

Lý do: launcher cài phần mềm mạng với quyền admin. Chuỗi cung ứng là điểm yếu lớn nhất.

### VII. Tra `/netbird-docs` trước khi gọi NetBird

- Trước khi viết code gọi API, CLI hay cấu hình NetBird, MUST tra skill `/netbird-docs`
  (`docs/netbird-docs/`).
- Thứ tự ưu tiên khi các nguồn mâu thuẫn: hành vi đã kiểm chứng trên server thật
  (`docs/spikes.md`) > `/netbird-docs` > `docs/design.md`.
- Hành vi chưa kiểm chứng MUST ghi rõ "chưa xác minh" và MUST có đường fallback.

Lý do: API NetBird thay đổi nhanh. Docs sinh tự động đôi khi sai, ví dụ header auth của invite.

### VIII. Dành cho người không rành máy

- Toàn bộ UI MUST bằng tiếng Việt, dùng từ đời thường. Không hiện tên lệnh kỹ thuật.
- Mỗi màn hình có một hành động chính.
- Mọi lỗi MUST có: một câu giải thích, nút "Thử lại", và "Copy thông tin gửi admin" (mã lỗi,
  version, 50 dòng log cuối).
- Lỗi từ NetBird, SMB và Windows MUST được dịch sang thông báo tiếng Việt cụ thể. Không hiện
  lỗi thô.

Lý do: người dùng không tự xử lý được lỗi. Thông tin gửi admin phải đủ để admin xử lý từ xa.

### IX. Windows trước, Fedora tương đương khi có thể

- Windows 10/11 là nền tảng ưu tiên. Mọi tính năng MUST chạy trên Windows trước khi coi là xong.
- Fedora SHOULD đạt tính năng tương đương. Tính năng không có trên Fedora MUST bị ẩn có chủ đích
  (ví dụ tool `bat`), không được lỗi.
- Code phụ thuộc nền tảng MUST tách sau một interface chung trong core Rust.

Lý do: phần lớn user dùng Windows. Chủ server dùng Fedora và cần dùng được launcher.

### X. Test-first cho phần rủi ro (NON-NEGOTIABLE)

- Test MUST viết và fail trước khi viết code cho: parser `netbird status --json` và lỗi
  `netbird up`, parser `launcher.toml`, giao thức P2P, logic reset mật khẩu của gateway
  (kiểm role, idp, recovery key, policy mật khẩu).
- Fixture của parser MUST lấy từ output thật (`docs/spikes.md`) và ghi rõ version NetBird.
- Luồng chạm tới NetBird MUST có test tích hợp với server NetBird staging
  (TODO(STAGING_SERVER)).

Lý do: đây là các điểm hỏng âm thầm. Hỏng thì user bị kẹt hoặc mất quyền truy cập.

## Ràng buộc kỹ thuật và bảo mật

- **Stack**:
  - Launcher: Tauri 2 + Rust, frontend SolidJS hoặc Svelte.
  - `polym-helper`: binary Rust riêng, manifest `requireAdministrator`.
  - `polym-gateway` và `polym-admin`: Rust axum + sqlx (SQLite) + argon2, chạy systemd trên
    host Debian.
  - Server: Samba 4, Traefik dynamic route.
- **Server hiện hành** (theo `docs/spikes.md`):
  - NetBird combined container `netbird-server` 0.84.0, dashboard v2.100.0, Traefik 3.6.25.
  - Domain `vpn.junnio.online`.
  - Onboard listen `172.30.0.1:8091`. Private listen `<IP wt0>:7000`.
  - Đổi version NetBird MUST chạy lại các spike liên quan.
- **Mô hình bảo mật (D14)**: coi bản build là tin cậy. Không làm allowlist, rate limit hay
  xác minh bổ sung cho endpoint onboard. Ngoại lệ là các nguyên tắc III và V.
- **Reset mật khẩu**:
  - MUST từ chối role `owner`/`admin` (`ADMIN_RESET_FORBIDDEN`) và user không phải local.
  - Mật khẩu MUST truyền qua stdin, không qua argv.
  - Recovery key chỉ lưu dạng hash argon2.
- **Thay đổi trên server thật** MUST backup trước, có lệnh rollback ghi sẵn, và ghi lại trong
  docs. Cấu hình bind-mount một file (`traefik-dynamic.yaml`) MUST ghi đè tại chỗ.
- **Log**:
  - Ghi tại `%LOCALAPPDATA%\Polym\logs\` hoặc `~/.local/share/polym/logs/`.
  - MUST NOT ghi mật khẩu, PAT, recovery key, hay credential Samba.

## Quy trình phát triển và cổng chất lượng

- Quy trình: `/speckit-specify` → `/speckit-plan` → `/speckit-tasks` → `/speckit-implement`,
  mỗi feature trong `docs/design.md` mục 6.2 chạy một lần.
- Bước plan MUST có Constitution Check đối chiếu với các nguyên tắc I–X. Vi phạm MUST được
  ghi lý do trong Complexity Tracking, hoặc phải sửa thiết kế.
- Việc còn mở trong `docs/spikes.md` gắn với feature nào MUST xong trước khi feature đó được
  coi là hoàn thành. Ví dụ: S5 chặn `004` và `005`.
- Mỗi PR MUST qua CI xanh: build Windows (`windows-latest`) và Fedora container, test,
  ngưỡng kích thước bộ cài.
- Commit và PR không chứa secret và không gắn attribution AI.

## Governance

- Hiến chương này đứng trên mọi tài liệu khác của dự án. Khi mâu thuẫn, hiến chương thắng, và
  tài liệu kia MUST được sửa.
- **Sửa đổi**: đề xuất bằng `/speckit-constitution`. MUST có Sync Impact Report và được chủ dự
  án duyệt. Đổi principle mà ảnh hưởng tới code đã có MUST kèm kế hoạch chuyển đổi.
- **Version** theo semver:
  - MAJOR: bỏ hoặc định nghĩa lại một principle.
  - MINOR: thêm principle hoặc section, hoặc mở rộng đáng kể.
  - PATCH: làm rõ câu chữ.
- **Kiểm tra tuân thủ**: mỗi plan (Constitution Check) và mỗi review PR MUST đối chiếu với
  hiến chương. `docs/design.md` là hướng dẫn chi tiết lúc phát triển. `docs/spikes.md` là
  nguồn bằng chứng về hành vi NetBird.

**Version**: 1.0.1 | **Ratified**: 2026-12-06 | **Last Amended**: 2026-12-07
