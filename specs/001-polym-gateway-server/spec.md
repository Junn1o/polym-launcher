# Feature Specification: Polym Gateway và cài đặt server

**Feature Branch**: `001-polym-gateway-server`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Xây polym-gateway: service Rust (axum, SQLite) chạy systemd trên host Debian cạnh NetBird self-hosted (Docker, Traefik có sẵn). Giữ PAT của service user NetBird. Có hai listener. Onboard (public qua route Traefik /polym/onboard/*): health, liệt kê user pending_approval, approve user pending, reset mật khẩu bằng recovery key gắn máy. Private (chỉ trên IP NetBird của server): /me, recovery/enroll, password/reset (xác định user qua IP peer), smb-credential (một account Samba chung), peers + presence cho P2P, peer-name, release. Reset mật khẩu chạy admin CLI của netbird-server qua wrapper sudo giới hạn, từ chối role owner/admin và user không phải local. Kèm CLI polym-admin (invite, list-pending, revoke-recovery, smb-rotate, validate-tools). Kèm script cài đặt server: Samba (3 share, bind wt0, SMB3 signing bắt buộc, share rw, release/tool ro), route Traefik, firewall, cron dọn share. Hợp đồng API theo mục 4 của tài liệu thiết kế."

Tài liệu tham chiếu: `docs/design.md` (mục 2.1, 3.5–3.11, 4), `docs/spikes.md` (S1–S6), `.specify/memory/constitution.md`.

## Clarifications

### Session 2026-12-06

- Q: Cron dọn `share` có xoá file trong `_inbox/<user>/` cũ hơn N ngày không? → A: Có, nhưng `_inbox` dùng ngưỡng riêng dài hơn: mặc định 30 ngày (phần còn lại của `share` mặc định 7 ngày); thư mục `_inbox/<user>/` luôn được giữ.
- Q: Danh sách chờ duyệt hiện mốc thời gian nào khi NetBird không trả thời điểm tạo? → A: Lần đăng nhập gần nhất; nếu không có thì thời điểm gateway thấy pending lần đầu; hiển thị là "thời điểm đăng ký (ước tính)".
- Q: Gateway lấy IP VPN của server từ đâu? → A: Script cài đặt đọc `wt0` một lần, ghi vào cấu hình; gateway lúc khởi động so với `wt0`, khác thì log cảnh báo và health báo lỗi; chạy lại script để cập nhật.
- Q: Audit của onboard ghi IP nguồn nào? → A: IP client từ `X-Forwarded-For`, chỉ tin khi kết nối đến từ đúng IP reverse proxy; ngược lại ghi IP kết nối.
- Q: Nhiều yêu cầu reset bằng khoá tới onboard cùng lúc thì xử lý thế nào? → A: Tối đa 4 lần kiểm tra khoá đồng thời; chờ quá 10 giây trả `UPSTREAM_UNAVAILABLE`; không giới hạn theo IP.

## User Scenarios & Testing *(mandatory)*

Có ba nhóm người dùng của tính năng này:
- **Người dùng launcher**: nhân viên không rành máy tính. Họ không bao giờ gọi gateway trực tiếp; launcher gọi thay họ.
- **Admin server**: chủ server. Cài đặt, vận hành và xử lý sự cố bằng SSH.
- **Launcher**: client gọi gateway thay người dùng. Các feature launcher sau phụ thuộc vào hợp đồng ở đây.

### User Story 1 - Tự duyệt tài khoản đang chờ (Priority: P1)

Một người dùng vừa đăng nhập Google lần đầu và bị NetBird giữ ở trạng thái chờ duyệt. Máy họ chưa vào được VPN. Launcher hỏi gateway qua địa chỉ công khai: "có những tài khoản nào đang chờ duyệt?". Người dùng thấy tài khoản của mình trong danh sách, bấm "Đây là tôi – Duyệt", và tài khoản được duyệt ngay mà không cần chờ admin.

**Why this priority**: Đây là việc duy nhất máy chưa vào VPN cần làm được. Nếu không có, mọi user Google mới đều phải chờ admin, và toàn bộ luồng onboarding bị chặn.

**Independent Test**: Tạo một user Google pending. Gọi danh sách chờ duyệt qua địa chỉ công khai, thấy user đó. Gọi duyệt, rồi kiểm tra user không còn pending và đăng nhập NetBird thành công.

**Acceptance Scenarios**:

1. **Given** có 2 user đang chờ duyệt, **When** launcher gọi danh sách chờ duyệt từ Internet, **Then** nhận về đúng 2 user với id, tên, email, nguồn đăng nhập (google/local), thời điểm đăng ký ước tính (FR-011), user mới nhất đứng đầu.
2. **Given** user A đang chờ duyệt, **When** launcher gửi yêu cầu duyệt user A, **Then** user A được duyệt và trả kết quả thành công.
3. **Given** user B đã được duyệt hoặc không tồn tại, **When** launcher gửi yêu cầu duyệt user B, **Then** gateway từ chối với mã lỗi rõ ràng và không thay đổi gì.
4. **Given** không có ai chờ duyệt, **When** launcher gọi danh sách, **Then** nhận về danh sách rỗng (không phải lỗi).
5. **Given** gateway đang chạy, **When** gọi kiểm tra sức khoẻ qua địa chỉ công khai, **Then** nhận kết quả thành công kèm version gateway.

---

### User Story 2 - Admin dựng server bằng một script (Priority: P1)

Admin chạy script cài đặt trên host Debian. Script cài gateway thành dịch vụ tự khởi động, tạo 3 thư mục chia sẻ và cấu hình Samba chỉ phục vụ trong VPN, thêm route công khai cho onboard vào reverse proxy có sẵn, bật firewall, và đặt lịch dọn thư mục share. Script backup mọi file cấu hình trước khi sửa và in ra lệnh rollback.

**Why this priority**: Không có bước này thì không story nào khác chạy được trên server thật. Server đang chạy NetBird phục vụ người dùng, nên cài sai có thể làm mất VPN của mọi người.

**Independent Test**: Chạy script trên server. Kiểm tra: gateway tự chạy lại sau reboot; health công khai trả thành công; dashboard và API NetBird vẫn hoạt động; Samba chỉ nghe trên IP VPN; 3 share có đúng quyền; firewall chặn cổng nội bộ từ LAN; chạy lại script lần 2 không gây thay đổi hay lỗi.

**Acceptance Scenarios**:

1. **Given** server chưa có Polym, **When** admin chạy script, **Then** gateway chạy như dịch vụ hệ thống, tự khởi động lại khi lỗi hoặc reboot, và chỉ khởi động sau khi mạng Docker và VPN đã sẵn sàng.
2. **Given** script đã chạy, **When** một máy trong VPN kết nối Samba bằng account chung, **Then** đọc được cả 3 share, ghi được vào `share`, không ghi được vào `release` và `tool`.
3. **Given** script đã chạy, **When** một máy ngoài VPN (LAN hoặc Internet) thử kết nối Samba, gateway private, hoặc cổng onboard nội bộ, **Then** kết nối bị từ chối.
4. **Given** script đã chạy, **When** gọi `https://<domain>/polym/onboard/health`, **Then** trả thành công, và các route NetBird có sẵn (dashboard, API, signal, relay) vẫn hoạt động như trước.
5. **Given** một file trong `share` cũ hơn số ngày cấu hình (mặc định 7), **When** lịch dọn chạy, **Then** file bị xoá; file mới hơn vẫn giữ nguyên. File trong `_inbox/<user>/` chỉ bị xoá khi cũ hơn ngưỡng riêng của inbox (mặc định 30 ngày); bản thân thư mục `_inbox/<user>/` không bao giờ bị xoá.
6. **Given** script đã chạy một lần, **When** chạy lại, **Then** không tạo trùng cấu hình, không ghi đè credential đã có, và kết thúc thành công.
7. **Given** một bước của script thất bại, **When** script dừng, **Then** in rõ bước lỗi, vị trí các bản backup, và lệnh rollback.

---

### User Story 3 - Đặt lại mật khẩu không cần admin (Priority: P2)

Người dùng local quên mật khẩu. Nếu máy còn kết nối VPN, launcher gửi mật khẩu mới qua kênh riêng và gateway nhận ra người dùng từ máy đang kết nối. Nếu máy đã mất kết nối, launcher gửi email, mã máy, khoá khôi phục đã lưu trên máy từ lần kết nối đầu, và mật khẩu mới qua địa chỉ công khai. Tài khoản admin/owner và tài khoản Google không được đặt lại theo cách này.

**Why this priority**: Giảm yêu cầu hỗ trợ cho admin. Không chặn onboarding nên đứng sau P1.

**Independent Test**: Đăng ký khoá khôi phục cho một máy. Đặt lại mật khẩu khi online, rồi khi offline bằng khoá. Đăng nhập NetBird bằng mật khẩu mới. Thử với admin, owner, user Google, khoá sai: đều bị từ chối với mã lỗi đúng.

**Acceptance Scenarios**:

1. **Given** máy của user local đang kết nối VPN, **When** launcher yêu cầu đăng ký khoá khôi phục cho mã máy X, **Then** gateway trả khoá đúng một lần và chỉ lưu dạng không đảo ngược được; đăng ký lại cho máy X thì khoá cũ của máy X mất hiệu lực, khoá của máy khác vẫn còn.
2. **Given** máy của user local đang kết nối, **When** launcher gửi mật khẩu mới đúng policy, **Then** mật khẩu được đổi, phiên đăng nhập cũ bị huỷ, kết quả thành công.
3. **Given** máy offline có khoá đúng của user local, **When** launcher gửi email, mã máy, khoá và mật khẩu mới qua địa chỉ công khai, **Then** mật khẩu được đổi.
4. **Given** khoá sai, mã máy sai, hoặc email không khớp, **When** gửi yêu cầu đặt lại, **Then** từ chối với `INVALID_KEY`, không tiết lộ phần nào sai.
5. **Given** user có role owner hoặc admin, **When** yêu cầu đặt lại theo bất kỳ cách nào, **Then** từ chối với `ADMIN_RESET_FORBIDDEN`.
6. **Given** user đăng nhập bằng Google, **When** yêu cầu đặt lại, **Then** từ chối với `NOT_LOCAL_USER`.
7. **Given** mật khẩu mới không đủ policy (≥ 8 ký tự, có chữ hoa, số, ký tự đặc biệt), **When** gửi yêu cầu, **Then** từ chối với `WEAK_PASSWORD` trước khi chạm tới NetBird.

---

### User Story 4 - Launcher biết "tôi là ai" và lấy được ổ mạng (Priority: P2)

Khi đã kết nối VPN, launcher hỏi gateway thông tin của người dùng hiện tại (tên, email, role, nguồn đăng nhập, tên máy trong mạng, IP) và lấy credential Samba chung để map ổ mạng. Người dùng không phải nhập gì.

**Why this priority**: Là nền cho mọi tính năng trong VPN (ổ mạng, tool, gửi file). Không chặn onboarding.

**Independent Test**: Từ một máy trong VPN, gọi thông tin cá nhân và nhận đúng user của máy đó. Lấy credential Samba và map được 3 ổ. Gọi từ IP không thuộc peer nào thì bị từ chối.

**Acceptance Scenarios**:

1. **Given** máy của user A đang kết nối VPN, **When** launcher gọi thông tin cá nhân, **Then** nhận user_id, email, tên, role, nguồn đăng nhập, peer_id, tên peer, IP của đúng user A.
2. **Given** yêu cầu đến từ IP không ứng với peer nào có user (ví dụ peer setup key, hoặc ngoài VPN), **When** gọi bất kỳ chức năng private nào, **Then** từ chối và không lộ thông tin.
3. **Given** máy trong VPN, **When** launcher lấy credential Samba, **Then** nhận tên host DNS NetBird của server, tên account chung và mật khẩu hiện hành.
4. **Given** user vừa đổi tên peer hoặc vừa bị xoá trong NetBird, **When** gọi lại sau tối đa 60 giây, **Then** gateway phản ánh thay đổi.

---

### User Story 5 - Admin vận hành bằng CLI (Priority: P2)

Admin dùng CLI trên server để: tạo link mời cho người mới, xem danh sách chờ duyệt, thu hồi khoá khôi phục của một user (khi mất máy), đổi mật khẩu account Samba chung, và kiểm tra file khai báo tool trước khi lưu.

**Why this priority**: Công cụ vận hành hằng ngày và xử lý sự cố. Có thể thay tạm bằng dashboard NetBird, nên đứng sau P1.

**Independent Test**: Chạy từng lệnh trên server và kiểm tra kết quả: link mời mở được; danh sách khớp dashboard; khoá đã thu hồi không dùng được nữa; mật khẩu Samba mới hoạt động và mật khẩu cũ bị từ chối; file tool lỗi được báo đúng dòng.

**Acceptance Scenarios**:

1. **Given** email và tên người mới, **When** admin chạy lệnh mời, **Then** in ra link mời đầy đủ dạng `https://<domain>/invite?token=…` và hạn dùng.
2. **Given** có user chờ duyệt, **When** admin chạy lệnh liệt kê, **Then** thấy cùng danh sách mà onboard trả về.
3. **Given** user có khoá trên 2 máy, **When** admin thu hồi khoá theo email, **Then** cả 2 khoá mất hiệu lực và lệnh báo số khoá đã thu hồi.
4. **Given** mật khẩu Samba hiện hành, **When** admin chạy lệnh đổi, **Then** Samba và gateway dùng mật khẩu mới ngay; launcher lấy credential lần sau nhận mật khẩu mới.
5. **Given** file khai báo tool có lỗi cú pháp hoặc thiếu trường bắt buộc, **When** admin chạy lệnh kiểm tra, **Then** báo lỗi kèm số dòng và thoát với mã khác 0; file hợp lệ thì báo hợp lệ và thoát 0.

---

### User Story 6 - Danh bạ gửi file và trạng thái online (Priority: P3)

Launcher đang bật "Nhận file" báo cho gateway mỗi 30 giây rằng nó đang online và có nhận file không. Launcher của người gửi lấy danh bạ các máy online để chọn người nhận.

**Why this priority**: Chỉ phục vụ tính năng gửi file P2P, là tính năng phụ.

**Independent Test**: Hai máy cùng báo presence. Máy thứ ba lấy danh bạ và thấy cả hai với trạng thái nhận file đúng. Một máy ngừng báo, sau thời hạn thì biến mất khỏi danh sách "đang nhận".

**Acceptance Scenarios**:

1. **Given** máy A báo presence với "đang nhận", **When** máy B lấy danh bạ, **Then** thấy máy A với tên hiển thị, user, IP VPN, và cờ đang nhận file.
2. **Given** máy A ngừng báo presence quá 90 giây, **When** lấy danh bạ, **Then** máy A không còn được đánh dấu đang nhận.
3. **Given** máy A báo presence, **When** máy A lấy danh bạ, **Then** danh bạ không chứa chính máy A.

---

### User Story 7 - Đổi tên máy trong mạng (Priority: P3)

Người dùng đổi tên máy của mình trong mạng VPN từ launcher. Tên mới có hiệu lực ngay.

**Why this priority**: Tiện ích, không ảnh hưởng luồng chính.

**Independent Test**: Gọi đổi tên từ một máy, kiểm tra tên peer trong NetBird đổi theo. Thử tên không hợp lệ thì bị từ chối.

**Acceptance Scenarios**:

1. **Given** máy của user A trong VPN, **When** gửi tên mới hợp lệ, **Then** chỉ peer của chính máy đó được đổi tên, có hiệu lực ngay.
2. **Given** tên rỗng, quá dài, hoặc chứa ký tự không hợp lệ, **When** gửi yêu cầu, **Then** từ chối và giữ nguyên tên cũ.

---

### User Story 8 - Phân phối bản cập nhật launcher (Priority: P3)

Launcher hỏi gateway thông tin phiên bản mới nhất và tải gói cập nhật qua VPN. Admin chỉ cần chép file vào thư mục release trên server.

**Why this priority**: Cần trước khi phát hành bản thứ hai, không cần cho bản đầu.

**Independent Test**: Đặt manifest và gói vào thư mục release. Gọi manifest qua VPN và nhận đúng nội dung; tải gói và checksum khớp. Yêu cầu file ngoài thư mục release bị từ chối.

**Acceptance Scenarios**:

1. **Given** thư mục release có manifest hợp lệ, **When** launcher gọi manifest, **Then** nhận đúng nội dung manifest.
2. **Given** manifest trỏ tới một gói trong thư mục release, **When** launcher tải gói, **Then** nhận đúng file, hỗ trợ tải tiếp khi bị ngắt.
3. **Given** tên file chứa `..` hoặc đường dẫn tuyệt đối, **When** yêu cầu tải, **Then** từ chối.
4. **Given** chưa có manifest, **When** gọi manifest, **Then** trả "không tìm thấy" rõ ràng, không phải lỗi máy chủ.

---

### Edge Cases

- NetBird management không phản hồi hoặc trả lỗi: mọi chức năng phụ thuộc trả lỗi tạm thời có mã rõ ràng; gateway không crash và tự phục hồi khi NetBird trở lại.
- PAT hết hạn, bị thu hồi, hoặc file PAT thiếu/sai quyền: gateway vẫn khởi động được, health báo trạng thái lỗi phụ thuộc, log ghi rõ nguyên nhân (không ghi nội dung PAT).
- Hai yêu cầu duyệt cùng một user đến gần như đồng thời: một thành công, một nhận "không còn pending", không lỗi máy chủ.
- Một user có nhiều peer (nhiều máy): danh tính theo peer của IP nguồn; khoá khôi phục tách theo từng máy.
- IP nguồn là IP của chính server hoặc peer không gắn user: từ chối các chức năng theo user.
- Reset mật khẩu khi container NetBird đang khởi động lại: trả lỗi tạm thời, không để lại trạng thái nửa vời (không xoá khoá, không ghi nhận thành công).
- VPN interface chưa có IP khi server khởi động: gateway private và Samba chờ hoặc tự thử lại cho tới khi nghe được trên IP VPN, không nghe nhầm trên mọi interface.
- Cấu hình reverse proxy bị sửa thủ công giữa hai lần chạy script: script phát hiện khác biệt, không ghi đè mù, báo cho admin.
- Thư mục share đầy đĩa: lịch dọn vẫn chạy; gateway không bị ảnh hưởng.
- Yêu cầu lớn bất thường (body quá lớn) tới onboard: bị từ chối trước khi xử lý.
- Nhiều yêu cầu đặt lại mật khẩu bằng khoá tới onboard cùng lúc: gateway kiểm tra tối đa 4 khoá đồng thời; yêu cầu dư chờ, quá 10 giây thì trả lỗi tạm thời `UPSTREAM_UNAVAILABLE`; các chức năng khác không bị ảnh hưởng. Không giới hạn theo IP (giữ D14).

## Requirements *(mandatory)*

### Functional Requirements

**Chung**

- **FR-001**: Gateway MUST có hai điểm phục vụ tách biệt: onboard (chỉ đi qua route công khai `/polym/onboard/*` của reverse proxy có sẵn) và private (chỉ nghe trên IP VPN của server).
- **FR-002**: Gateway MUST giữ khoá truy cập admin NetBird (PAT của service user `polym-gateway`) chỉ trên server, đọc từ file có quyền giới hạn; khoá MUST NOT xuất hiện trong response, log, hay thông báo lỗi.
- **FR-003**: Mọi response lỗi MUST có mã lỗi máy đọc được (ví dụ `INVALID_KEY`, `ADMIN_RESET_FORBIDDEN`, `NOT_LOCAL_USER`, `WEAK_PASSWORD`, `NOT_PENDING`, `UNKNOWN_PEER`, `UPSTREAM_UNAVAILABLE`) và thông điệp ngắn.
- **FR-004**: Gateway MUST ghi log có cấu trúc cho mọi thao tác thay đổi trạng thái (duyệt, đặt lại mật khẩu, đăng ký/thu hồi khoá, đổi tên, đổi mật khẩu Samba), gồm thời điểm, user bị tác động, IP nguồn, kết quả. Với onboard, IP nguồn là IP client lấy từ header chuyển tiếp (`X-Forwarded-For`) chỉ khi kết nối đến từ đúng IP của reverse proxy; ngược lại là IP của kết nối; MUST NOT ghi mật khẩu, khoá khôi phục, credential Samba.

**Onboard (công khai)**

- **FR-010**: Onboard MUST cung cấp kiểm tra sức khoẻ trả trạng thái và version gateway; health MUST báo lỗi (và log cảnh báo) khi IP hiện tại của `wt0` khác IP VPN trong cấu hình.
- **FR-011**: Onboard MUST trả danh sách user đang chờ duyệt (id, tên, email, nguồn đăng nhập google/local, thời điểm đăng ký ước tính), sắp mới nhất trước. Thời điểm đăng ký ước tính = lần đăng nhập gần nhất của user; nếu không có thì là thời điểm gateway thấy user đó pending lần đầu (lưu bền, không đổi qua khởi động lại).
- **FR-012**: Onboard MUST duyệt một user theo id, chỉ khi user đó đang chờ duyệt; ngược lại trả `NOT_PENDING`.
- **FR-013**: Onboard MUST đặt lại mật khẩu khi nhận email, mã máy, khoá khôi phục và mật khẩu mới, với điều kiện khoá khớp bản lưu của đúng user và máy đó.
- **FR-014**: Onboard MUST NOT cung cấp chức năng mời (invite); launcher gọi thẳng NetBird cho phần này (spike S1).

**Private (trong VPN)**

- **FR-020**: Gateway MUST xác định người gọi từ IP nguồn → peer NetBird → user; kết quả được nhớ tối đa 60 giây. Yêu cầu từ IP không ứng với peer có user MUST bị từ chối với `UNKNOWN_PEER`.
- **FR-021**: Private MUST trả thông tin người gọi: user_id, email, tên, role, nguồn đăng nhập, peer_id, tên peer, IP.
- **FR-022**: Private MUST đăng ký khoá khôi phục cho cặp (user, mã máy): sinh khoá ngẫu nhiên đủ mạnh (≥ 256 bit), chỉ lưu dạng băm một chiều có salt, trả khoá đúng một lần; đăng ký lại cho cùng máy thay khoá cũ.
- **FR-023**: Private MUST đặt lại mật khẩu cho chính người gọi, không cần mật khẩu cũ.
- **FR-024**: Private MUST trả credential Samba chung: host DNS VPN của server, tên account, mật khẩu hiện hành.
- **FR-025**: Private MUST nhận báo presence (có đang nhận file không) và trả danh bạ các máy online gồm tên hiển thị, user, IP VPN, cờ đang nhận; máy không báo quá 90 giây coi là không nhận; danh bạ không chứa chính người gọi.
- **FR-026**: Private MUST đổi tên peer NetBird của chính máy người gọi; tên được chuyển sang chữ thường trước khi kiểm tra và lưu; tên hợp lệ là 1–63 ký tự chữ, số, gạch ngang, không bắt đầu/kết thúc bằng gạch ngang; tên trùng peer khác (không phân biệt hoa thường) MUST bị từ chối (yêu cầu từ `specs/007-rename-device` FR-005); các thiết lập khác của peer MUST giữ nguyên.
- **FR-027**: Private MUST phục vụ manifest cập nhật và các file gói từ thư mục release; MUST từ chối mọi đường dẫn thoát khỏi thư mục release; MUST hỗ trợ tải theo khoảng byte.

**Đặt lại mật khẩu (cả hai đường)**

- **FR-030**: Gateway MUST từ chối user có role owner hoặc admin với `ADMIN_RESET_FORBIDDEN`.
- **FR-031**: Gateway MUST từ chối user không phải local (ví dụ Google) với `NOT_LOCAL_USER`.
- **FR-032**: Gateway MUST kiểm tra policy mật khẩu (≥ 8 ký tự, ≥ 1 chữ hoa, ≥ 1 số, ≥ 1 ký tự đặc biệt) và từ chối với `WEAK_PASSWORD` trước khi gọi NetBird.
- **FR-033**: Việc đổi mật khẩu MUST thực hiện qua một công cụ trung gian duy nhất được cấp quyền nâng cao tối thiểu, chỉ nhận email (được kiểm tra định dạng) làm tham số và mật khẩu qua kênh nhập chuẩn; mật khẩu MUST NOT xuất hiện trong danh sách tiến trình.
- **FR-034**: Sau khi đổi thành công, phiên đăng nhập cũ của user bị huỷ (hành vi có sẵn của NetBird) và gateway trả thành công.

**CLI quản trị**

- **FR-040**: CLI MUST tạo link mời cho email + tên, in link đầy đủ và hạn dùng.
- **FR-041**: CLI MUST liệt kê user chờ duyệt, cùng dữ liệu với FR-011.
- **FR-042**: CLI MUST thu hồi toàn bộ khoá khôi phục của một user theo email và báo số khoá đã thu hồi.
- **FR-043**: CLI MUST đổi mật khẩu account Samba chung, đồng bộ Samba và gateway trong cùng một thao tác; thất bại giữa chừng MUST giữ mật khẩu cũ hoạt động.
- **FR-044**: CLI MUST kiểm tra file khai báo tool (`tool/launcher.toml`, schema 1 theo design 5.3), báo lỗi kèm số dòng, thoát mã khác 0 khi lỗi.

**Cài đặt server**

- **FR-050**: Script MUST cài gateway thành dịch vụ hệ thống, chạy bằng user riêng không đặc quyền, tự khởi động lại khi lỗi, khởi động sau mạng Docker và VPN.
- **FR-051**: Script MUST tạo 3 share theo thiết kế (`polym-share` rw, `polym-release` ro, `polym-tool` ro) dưới `/disk/polym`, một account Samba chung; Samba MUST chỉ nghe trên IP VPN, bắt buộc SMB3 và ký gói, không cho khách vô danh, không theo symlink ra ngoài share.
- **FR-052**: Script MUST NOT thay đổi share Samba có sẵn không thuộc Polym.
- **FR-053**: Script MUST thêm route công khai `/polym/onboard/*` vào reverse proxy có sẵn mà không làm thay đổi các route NetBird hiện có, và kiểm tra cả route mới lẫn route cũ sau khi áp dụng.
- **FR-054**: Script MUST cấu hình firewall: cổng onboard nội bộ chỉ nhận từ mạng của reverse proxy; Samba và gateway private chỉ nhận trên interface VPN; không chặn các cổng NetBird và dịch vụ khác đang chạy trên host.
- **FR-055**: Script MUST đặt lịch dọn hằng ngày: xoá file trong `share` cũ hơn N ngày (mặc định 7, cấu hình được), riêng file trong `_inbox/<user>/` dùng ngưỡng M ngày (mặc định 30, cấu hình được); thư mục `_inbox/<user>/` MUST được giữ dù rỗng.
- **FR-056**: Script MUST backup mọi file cấu hình trước khi sửa, in lệnh rollback, và chạy lại được nhiều lần cho cùng kết quả.
- **FR-057**: Script MUST kiểm tra điều kiện tiên quyết (service user + PAT đã có, NetBird client trên host đã kết nối, version NetBird đã kiểm chứng trong `docs/spikes.md`) và dừng với hướng dẫn nếu thiếu.

### Key Entities

- **Khoá khôi phục**: gắn với một user và một mã máy; lưu dạng băm, thời điểm tạo. Một máy có tối đa một khoá hiệu lực cho mỗi user.
- **Presence**: gắn với một peer; cờ đang nhận file, thời điểm báo gần nhất.
- **Danh tính người gọi** (suy ra, không lưu lâu dài): IP → peer (id, tên, IP) → user (id, email, tên, role, nguồn đăng nhập); nhớ tạm 60 giây.
- **Credential Samba chung**: tên account cố định, mật khẩu hiện hành, chỉ nằm trên server.
- **Manifest cập nhật**: version, version tối thiểu hỗ trợ, ghi chú, danh sách gói theo nền tảng kèm chữ ký.
- **Nhật ký thao tác**: thời điểm, loại thao tác, user bị tác động, IP nguồn, kết quả.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng Google mới tự duyệt được tài khoản và vào VPN trong dưới 2 phút kể từ khi đăng nhập, không cần admin.
- **SC-002**: Người dùng local đặt lại được mật khẩu (online hoặc offline có khoá) trong dưới 1 phút, không cần admin.
- **SC-003**: 100% yêu cầu đặt lại mật khẩu cho owner/admin hoặc user Google bị từ chối (kiểm bằng bộ test tự động).
- **SC-004**: Admin dựng xong server từ đầu bằng một lần chạy script trong dưới 15 phút; chạy lại lần 2 không tạo thay đổi.
- **SC-005**: Trong suốt quá trình cài, VPN của người dùng đang kết nối không bị gián đoạn quá 30 giây.
- **SC-006**: Từ ngoài VPN, 0 cổng Polym nội bộ (Samba, private, onboard nội bộ) truy cập được; chỉ đường `/polym/onboard/*` trả lời.
- **SC-007**: Thông tin người gọi và danh bạ phản hồi dưới 1 giây với vài chục người dùng đồng thời.
- **SC-008**: Gateway tự phục hồi trong vòng 1 phút sau khi server hoặc NetBird khởi động lại, không cần thao tác tay.
- **SC-009**: 0 lần mật khẩu, khoá khôi phục, PAT hay credential Samba xuất hiện trong log (kiểm bằng quét log trong test).

## Assumptions

- Mô hình bảo mật theo D14: bản build launcher được coi là tin cậy; onboard không có allowlist, rate limit hay xác minh bổ sung. Việc ai cũng duyệt được user pending qua onboard là chấp nhận có chủ đích (D8).
- Server mục tiêu và giá trị cụ thể theo `docs/spikes.md`: NetBird combined container 0.84.0, dashboard v2.100.0, Traefik 3.6.25, domain `vpn.junnio.online`, onboard nghe `172.30.0.1:8091`, private nghe `<IP wt0>:7000`, user approval đã bật.
- Service user `polym-gateway` (role admin) và PAT do admin tạo thủ công và đặt vào `/etc/polym/pat` trước khi chạy script; script không tạo PAT.
- Share Samba cũ `[polym]` trên server được giữ nguyên, không dùng cho launcher.
- Quy mô vài chục user, một server, không cần HA; một tiến trình gateway là đủ.
- Gửi file P2P đi thẳng giữa các máy; gateway chỉ giữ danh bạ và presence, không chuyển dữ liệu file.
- Khoá khôi phục không hết hạn; chỉ mất hiệu lực khi đăng ký lại trên cùng máy hoặc admin thu hồi.
- Presence lưu trong bộ nhớ là đủ; mất khi gateway khởi động lại và tự đầy lại sau một chu kỳ báo (30 giây).
- Test tích hợp chạy trên server thật cho tới khi có staging (TODO(STAGING_SERVER) trong constitution); các test thay đổi trạng thái dùng user test riêng.
- Dải VPN mặc định `100.64.0.0/10`; IP VPN của server do script cài đặt đọc từ `wt0` một lần và ghi vào cấu hình gateway; chạy lại script để cập nhật khi IP đổi.
