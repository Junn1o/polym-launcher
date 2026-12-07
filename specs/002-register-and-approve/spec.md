# Feature Specification: Đăng ký bằng lời mời và tự duyệt tài khoản

**Feature Branch**: `002-register-and-approve`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Người dùng dán link hoặc token mời, xem email/tên/hạn, đặt mật khẩu đúng policy (kiểm tra trực tiếp) và chấp nhận lời mời, sau đó launcher tự kết nối. Người dùng đăng nhập Google mà đang chờ duyệt thì thấy danh sách tài khoản pending (tên, email, nguồn, thời gian tạo, mới nhất trước), bấm "Đây là tôi – Duyệt", xác nhận, và launcher tự kết nối lại. Có làm mới và thông báo khi danh sách trống."

Tài liệu tham chiếu: `docs/design.md` (mục 3.1, 3.2, 3.4, 3.5, 5.1, 5.2), `docs/spikes.md` (S1, S2, S3), `specs/001-polym-gateway-server/spec.md` (User Story 1), `.specify/memory/constitution.md`.

## Clarifications

### Session 2026-12-06

- Q: Feature này có bao gồm khung launcher và luồng kết nối NetBird không, hay tách feature riêng? → A: Gộp vào 002 phần tối thiểu: khung launcher, state machine khởi động, chạy `netbird up` + theo dõi trạng thái + nhận diện chờ duyệt/bị khoá. Cài NetBird (cần quyền admin) để feature riêng.
- Q: Khi tín hiệu chờ duyệt không rõ, dựa vào đâu để chuyển sang màn duyệt? → A: Danh sách chờ duyệt không rỗng thì vào màn duyệt; rỗng thì về màn chào kèm thông báo đăng nhập chưa xong. Không lọc theo thời điểm đăng ký.
- Q: Cờ `approve_pending` đọc từ đâu khi ổ tool chưa có trong 002? → A: Nguồn cuối cùng là `launcher.toml` trên ổ tool (feature 005). Trong 002 dùng mặc định bật, đọc qua một nguồn cấu hình thay được để 005 nối nguồn thật.

## User Scenarios & Testing *(mandatory)*

Người dùng là nhân viên không rành máy tính. Máy của họ **chưa** vào được mạng công ty (VPN) khi dùng tính năng này. Toàn bộ chữ trên màn hình là tiếng Việt đời thường.

### User Story 1 - Đăng ký bằng link mời (Priority: P1)

Admin gửi cho người mới một link mời qua chat hoặc email. Người mới mở launcher, chọn "Đăng ký bằng link mời" và dán link (hoặc chỉ phần mã). Launcher hiện email, tên, người mời và hạn dùng của lời mời. Người dùng nhập mật khẩu hai lần; mỗi khi gõ, launcher hiện ngay điều kiện nào đã đạt, điều kiện nào chưa. Khi đủ điều kiện, người dùng bấm "Tạo tài khoản". Thành công thì launcher tự chuyển sang bước kết nối mạng và nhắc người dùng đăng nhập trong trình duyệt bằng email và mật khẩu vừa đặt.

**Why this priority**: Đây là cách duy nhất để người dùng có tài khoản local (không dùng Google). Không có thì người mới phải nhờ admin thao tác trên dashboard.

**Independent Test**: Admin tạo một lời mời. Trên máy chưa có tài khoản, dán link vào launcher, kiểm tra thông tin hiện đúng, đặt mật khẩu hợp lệ, bấm tạo. Tài khoản xuất hiện trong NetBird, launcher chuyển sang bước kết nối, và đăng nhập bằng mật khẩu mới thành công.

**Acceptance Scenarios**:

1. **Given** một link mời hợp lệ dạng `https://<domain>/invite?token=<mã>`, **When** người dùng dán cả link, **Then** launcher tự tách mã và hiện email, tên, người mời, hạn dùng của lời mời.
2. **Given** người dùng chỉ dán mã mời (có hoặc không có khoảng trắng thừa ở đầu/cuối), **When** dán vào ô, **Then** launcher nhận đúng mã và hiện thông tin như trên.
3. **Given** người dùng đang gõ mật khẩu, **When** nội dung thay đổi, **Then** danh sách điều kiện (ít nhất 8 ký tự; có chữ hoa; có chữ số; có ký tự đặc biệt; hai ô khớp nhau) cập nhật ngay, đánh dấu đạt/chưa đạt từng điều kiện, và nút "Tạo tài khoản" chỉ bấm được khi tất cả đạt.
4. **Given** mật khẩu đạt mọi điều kiện, **When** người dùng bấm "Tạo tài khoản", **Then** tài khoản được tạo, launcher hiện "Đã tạo tài khoản", rồi tự bắt đầu kết nối mạng và hiện hướng dẫn "Hãy đăng nhập trong cửa sổ trình duyệt bằng email <email> và mật khẩu bạn vừa đặt".
5. **Given** lời mời đã hết hạn, **When** người dùng dán link, **Then** launcher hiện "Link mời đã hết hạn. Hãy xin admin gửi link mới", không hiện ô mật khẩu.
6. **Given** mã sai, bị cắt thiếu, đã dùng, hoặc đã bị admin xoá, **When** người dùng dán, **Then** launcher hiện "Link mời không hợp lệ hoặc đã được dùng. Hãy kiểm tra lại hoặc xin admin link mới".
7. **Given** chuỗi dán vào không phải link mời cũng không giống mã mời, **When** người dùng dán, **Then** launcher báo ngay "Đây không phải link mời" mà không gửi yêu cầu nào.

---

### User Story 2 - Tự duyệt tài khoản Google đang chờ (Priority: P1)

Người dùng đăng nhập bằng Google lần đầu. Mạng công ty giữ tài khoản ở trạng thái chờ duyệt nên không kết nối được. Launcher nhận ra trạng thái này và mở màn "Duyệt tài khoản": một danh sách thẻ, mỗi thẻ có tên, email, biểu tượng nguồn (Google hoặc Email), và "tạo X phút trước", tài khoản mới nhất ở trên cùng. Người dùng tìm thẻ của mình, bấm "Đây là tôi – Duyệt", xác nhận trong hộp thoại, và launcher tự kết nối lại.

**Why this priority**: Mọi người dùng Google mới đều đi qua bước này (user approval đang bật trên server). Nếu không có, họ bị kẹt cho tới khi admin duyệt tay.

**Independent Test**: Đăng nhập Google bằng một tài khoản mới để tạo user pending. Launcher tự vào màn duyệt, thẻ của tài khoản đó ở đầu danh sách. Bấm duyệt, xác nhận; launcher kết nối thành công và tài khoản không còn pending trên dashboard.

**Acceptance Scenarios**:

1. **Given** người dùng vừa đăng nhập Google và tài khoản đang chờ duyệt, **When** launcher phát hiện trạng thái chờ duyệt, **Then** launcher tự chuyển sang màn "Duyệt tài khoản" và thanh trạng thái hiện màu vàng "Chờ duyệt".
2. **Given** có 3 tài khoản đang chờ, **When** màn duyệt mở, **Then** hiện 3 thẻ, mỗi thẻ có tên, email, biểu tượng Google hoặc Email, và thời gian tạo dạng tương đối ("tạo 3 phút trước"), sắp xếp mới nhất trước.
3. **Given** người dùng bấm "Đây là tôi – Duyệt" trên thẻ của a@gmail.com, **When** hộp thoại hiện, **Then** nội dung là "Duyệt tài khoản a@gmail.com? Chỉ bấm nếu đây đúng là bạn." với hai nút "Duyệt" và "Huỷ".
4. **Given** người dùng bấm "Duyệt" trong hộp thoại, **When** việc duyệt thành công, **Then** launcher hiện "Đã duyệt", tự kết nối lại mạng, và chuyển sang panel chính khi kết nối xong.
5. **Given** người dùng bấm "Huỷ", **When** hộp thoại đóng, **Then** không có gì thay đổi.
6. **Given** đang ở màn duyệt, **When** người dùng bấm "Làm mới", **Then** danh sách được tải lại và thời gian tương đối được cập nhật.
7. **Given** không có tài khoản nào đang chờ, **When** màn duyệt mở hoặc làm mới, **Then** hiện "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước", kèm nút "Đăng nhập lại" và "Làm mới".
8. **Given** người dùng bấm "Đăng nhập lại" ở trạng thái danh sách trống, **When** bấm, **Then** launcher chạy lại bước kết nối mạng (mở trình duyệt đăng nhập).

---

### User Story 3 - Mở màn duyệt từ menu (Priority: P2)

Người dùng đã kết nối (hoặc chưa) có thể mở mục "Duyệt TK" trong panel chính để xem và duyệt tài khoản đang chờ, ví dụ khi giúp một đồng nghiệp ngồi cạnh. Mục này chỉ hiện khi admin bật tính năng duyệt trong file cấu hình launcher.

**Why this priority**: Tiện cho trường hợp đặc biệt; luồng chính đã được User Story 2 tự dẫn vào.

**Independent Test**: Bật tính năng trong cấu hình, mở mục "Duyệt TK" từ panel, duyệt một tài khoản pending. Tắt tính năng: mục biến mất khỏi menu. Không có file cấu hình: mục hiện (mặc định bật).

**Acceptance Scenarios**:

1. **Given** cấu hình bật tính năng duyệt, **When** người dùng mở mục "Duyệt TK", **Then** thấy cùng màn danh sách như User Story 2, với cùng hộp xác nhận.
2. **Given** duyệt từ menu khi máy đang kết nối, **When** duyệt thành công, **Then** launcher **không** ngắt và kết nối lại máy hiện tại; chỉ báo "Đã duyệt".
3. **Given** cấu hình tắt tính năng duyệt, **When** panel hiện, **Then** mục "Duyệt TK" bị ẩn; màn duyệt tự động trong User Story 2 vẫn hoạt động.

---

### Edge Cases

- Không có mạng Internet hoặc máy chủ không phản hồi khi tra lời mời, tạo tài khoản, tải danh sách, hay duyệt: hiện câu giải thích tiếng Việt cụ thể, nút "Thử lại" và "Copy thông tin gửi admin"; dữ liệu đã nhập (mật khẩu) không bị xoá khi thử lại.
- Lời mời hết hạn trong lúc người dùng đang gõ mật khẩu: khi bấm tạo, hiện thông báo hết hạn như kịch bản 1.5.
- Email trong lời mời đã có tài khoản: hiện "Email này đã có tài khoản. Hãy dùng Đăng nhập", kèm nút chuyển sang đăng nhập.
- Người dùng bấm "Tạo tài khoản" hai lần liên tiếp: chỉ gửi một yêu cầu; nút bị khoá trong lúc chờ.
- Mật khẩu chứa khoảng trắng hoặc ký tự có dấu tiếng Việt: được chấp nhận (khoảng trắng tính là ký tự đặc biệt); không tự cắt khoảng trắng của mật khẩu.
- Tài khoản bị người khác duyệt trước (danh sách cũ): khi bấm duyệt, hiện "Tài khoản này đã được duyệt", làm mới danh sách và tự kết nối lại.
- Đã duyệt nhưng lần kết nối lại vẫn báo chờ duyệt (do trễ phía máy chủ): tự thử lại vài lần trong 30 giây trước khi báo lỗi.
- Kết nối lại báo tài khoản bị khoá (không phải chờ duyệt): hiện "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin", không hiện màn duyệt.
- Danh sách có hai thẻ cùng tên: email luôn hiện đầy đủ để phân biệt.
- Danh sách dài (hàng chục thẻ): cuộn được; thẻ mới nhất vẫn ở đầu.
- Người dùng đóng launcher giữa chừng: lần mở sau, state machine đưa về đúng màn theo trạng thái thật (chưa đăng nhập, chờ duyệt, bị khoá, hoặc đã kết nối). Khi NetBird chỉ báo "chưa đăng nhập" mà không còn giữ thông báo chờ duyệt/bị khoá, launcher về màn chào; bấm "Đăng nhập" sẽ dẫn tới màn duyệt nếu tài khoản vẫn đang chờ. Lúc khởi động launcher không hỏi danh sách chờ duyệt, để máy chưa đăng nhập không bị đưa nhầm vào màn duyệt.
- Link mời bị dán vào ô từ các ứng dụng chat có thêm ký tự ẩn hoặc dấu xuống dòng: được làm sạch trước khi tách mã.

## Requirements *(mandatory)*

### Functional Requirements

**Đăng ký bằng lời mời**

- **FR-001**: Launcher MUST có lối vào "Đăng ký bằng link mời" ở màn chào (chưa đăng nhập).
- **FR-002**: Launcher MUST nhận cả link mời đầy đủ lẫn mã mời trần, làm sạch khoảng trắng và ký tự ẩn, và tách được mã từ tham số `token` của link.
- **FR-003**: Launcher MUST kiểm tra sơ bộ hình dạng mã (tiền tố và độ dài theo `docs/spikes.md` S1) và báo lỗi ngay mà không gửi yêu cầu khi sai hình dạng.
- **FR-004**: Launcher MUST tra thông tin lời mời trực tiếp từ máy chủ NetBird (không cần đăng nhập, không qua gateway) và hiện email, tên, người mời, hạn dùng theo giờ địa phương.
- **FR-005**: Launcher MUST kiểm tra mật khẩu trực tiếp khi gõ với đúng policy của máy chủ: ít nhất 8 ký tự, ít nhất một chữ hoa, một chữ số, một ký tự đặc biệt (mọi ký tự không phải chữ hoặc số, kể cả khoảng trắng); và hai ô phải khớp.
- **FR-006**: Launcher MUST chỉ cho bấm "Tạo tài khoản" khi mọi điều kiện đạt, và khoá nút trong lúc chờ kết quả.
- **FR-007**: Launcher MUST gửi chấp nhận lời mời kèm mật khẩu trực tiếp tới máy chủ NetBird; mật khẩu MUST NOT được lưu xuống đĩa, ghi vào log, hay đưa vào "Copy thông tin gửi admin".
- **FR-008**: Launcher MUST dịch mọi lỗi tra/chấp nhận lời mời thành thông báo tiếng Việt cụ thể: hết hạn, không hợp lệ/đã dùng, email đã có tài khoản, mật khẩu không đạt, không có mạng, máy chủ lỗi.
- **FR-009**: Sau khi tạo tài khoản thành công, launcher MUST tự bắt đầu luồng kết nối mạng (FR-032–FR-034) và hiện email cần dùng để đăng nhập trong trình duyệt.

**Duyệt tài khoản đang chờ**

- **FR-020**: Launcher MUST tự chuyển sang màn "Duyệt tài khoản" khi phát hiện tài khoản đang chờ duyệt, theo quy tắc nhận diện trong `docs/design.md` 3.2 (thông báo lỗi kết nối có "pending approval"; hoặc vẫn chưa đăng nhập được ngay sau khi đăng nhập trình duyệt mà danh sách chờ duyệt không rỗng). Trường hợp tín hiệu không rõ mà danh sách rỗng, launcher MUST về màn chào với thông báo "Đăng nhập chưa xong. Hãy thử lại". Không lọc theo thời điểm đăng ký.
- **FR-021**: Launcher MUST lấy danh sách tài khoản đang chờ từ gateway qua đường công khai (máy chưa vào VPN) và hiện mỗi tài khoản thành một thẻ: tên, email đầy đủ, biểu tượng nguồn (Google/Email), thời gian tạo dạng tương đối; sắp xếp mới nhất trước.
- **FR-022**: Mỗi thẻ MUST có nút "Đây là tôi – Duyệt". Bấm nút MUST mở hộp xác nhận "Duyệt tài khoản <email>? Chỉ bấm nếu đây đúng là bạn." với "Duyệt" và "Huỷ".
- **FR-023**: Khi xác nhận, launcher MUST gửi yêu cầu duyệt đúng tài khoản đó tới gateway và khoá các nút duyệt trong lúc chờ.
- **FR-024**: Sau khi duyệt thành công từ luồng tự động, launcher MUST tự chạy lại luồng kết nối mạng; nếu vẫn báo chờ duyệt thì thử lại trong tối đa 30 giây trước khi báo lỗi.
- **FR-025**: Màn duyệt MUST có nút "Làm mới"; danh sách cũng tự làm mới mỗi 15 giây khi màn đang mở.
- **FR-026**: Khi danh sách rỗng, màn duyệt MUST hiện "Chưa thấy tài khoản của bạn. Hãy đăng nhập trước", kèm nút "Đăng nhập lại" (chạy lại kết nối mạng) và "Làm mới".
- **FR-027**: Khi kết nối báo tài khoản bị khoá, launcher MUST hiện màn lỗi "Tài khoản của bạn đã bị khoá. Hãy liên hệ admin" thay vì màn duyệt.
- **FR-028**: Mục "Duyệt TK" trong panel MUST hiện hoặc ẩn theo cờ `approve_pending` trong file cấu hình launcher (`launcher.toml` trên ổ tool, có từ feature 005); cờ này không ảnh hưởng màn duyệt tự động. Trong feature này, khi chưa đọc được file cấu hình, cờ MUST mặc định là bật; launcher MUST đọc cờ qua một nguồn cấu hình thay được để test bật/tắt mà không cần ổ mạng.
- **FR-029**: Duyệt từ mục menu khi máy đang kết nối MUST NOT ngắt kết nối hiện tại.

**Khung launcher và kết nối mạng (phần tối thiểu)**

- **FR-030**: Khi mở, launcher MUST xác định trạng thái thật (NetBird chưa cài, chưa đăng nhập, chờ duyệt, bị khoá, đã kết nối, lỗi) và đưa người dùng tới đúng màn, theo state machine trong `docs/design.md` 3.1.
- **FR-031**: Khi NetBird chưa được cài, launcher MUST hiện "Máy chưa cài NetBird. Hãy liên hệ admin" kèm "Copy thông tin gửi admin"; việc tự cài NetBird không thuộc feature này.
- **FR-032**: Launcher MUST tự chạy kết nối mạng ở quyền người dùng thường, để NetBird mở trình duyệt đăng nhập, và có nút "Mở lại trình duyệt".
- **FR-033**: Launcher MUST theo dõi trạng thái kết nối định kỳ (mặc định mỗi 1,5 giây, hết thời gian sau 5 phút) và hiện từng bước: chờ đăng nhập trình duyệt, đang kết nối, đã kết nối (IP mạng công ty, tên máy), hoặc lỗi cụ thể (hết thời gian, sai máy chủ, không có mạng, đăng nhập thất bại, hết phiên).
- **FR-034**: Launcher MUST nhận diện chờ duyệt và bị khoá theo bảng tín hiệu trong `docs/design.md` 3.2, gồm cả nhánh dự phòng hỏi danh sách chờ duyệt khi tín hiệu không rõ.
- **FR-036**: Launcher MUST có chế độ "Chạy nền khi đóng cửa sổ", mặc định bật, người dùng tắt được ở Trang chủ và lựa chọn được giữ qua lần mở sau. Khi bật, đóng cửa sổ thì giải phóng giao diện, launcher chạy tiếp với icon ở khay hệ thống; bấm icon mở lại đúng màn hiện tại. Khi tắt, đóng cửa sổ là thoát hẳn. Menu khay luôn có "Mở Polym" và "Thoát" (thoát hẳn).
- **FR-035**: Khi đã kết nối, launcher MUST hiện panel chính tối thiểu (thanh trạng thái, mục "Duyệt TK" theo FR-028); các mục khác của panel thuộc feature sau.

**Chung**

- **FR-040**: Mọi lỗi MUST có một câu giải thích, nút "Thử lại", và "Copy thông tin gửi admin" (mã lỗi, version, 50 dòng log cuối, không chứa mật khẩu hay mã mời đầy đủ).
- **FR-041**: Thanh trạng thái MUST hiện vàng "Chờ duyệt" khi ở màn duyệt tự động, xanh khi đã kết nối, đỏ khi lỗi, vàng khi đang chờ đăng nhập hoặc đang kết nối, xám khi chưa đăng nhập.
- **FR-042**: Log MUST ghi các bước (tra lời mời, tạo tài khoản, tải danh sách, duyệt) với kết quả và mã lỗi; mã mời chỉ ghi dạng rút gọn (vài ký tự đầu).

### Key Entities

- **Lời mời**: mã mời; email, tên, người mời, hạn dùng, còn hiệu lực hay không. Do admin tạo, dùng một lần.
- **Mật khẩu mới**: chỉ tồn tại trong bộ nhớ của launcher cho tới khi gửi đi; trạng thái từng điều kiện policy.
- **Tài khoản chờ duyệt**: id, tên, email, nguồn đăng nhập (Google/Email), thời điểm tạo.
- **Trạng thái kết nối**: chưa đăng nhập, đang kết nối, chờ duyệt, bị khoá, đã kết nối, lỗi; quyết định màn hiện ra.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người mới có link mời tạo xong tài khoản và vào được mạng công ty trong dưới 3 phút, không cần admin hỗ trợ thêm.
- **SC-002**: Người dùng Google mới tự duyệt và vào được mạng trong dưới 2 phút kể từ khi đăng nhập Google.
- **SC-003**: 90% người dùng thử nghiệm (không rành máy) hoàn thành đăng ký bằng link mời ở lần thử đầu, không gõ lệnh và không hỏi admin.
- **SC-004**: 100% lần dán link/mã sai, hết hạn, hoặc đã dùng hiện thông báo tiếng Việt cụ thể (không hiện lỗi thô) — kiểm bằng bộ test.
- **SC-005**: Danh sách chờ duyệt hiện ra trong dưới 3 giây sau khi vào màn duyệt với kết nối Internet bình thường.
- **SC-006**: Không có trường hợp nào mật khẩu hay mã mời đầy đủ xuất hiện trong log hoặc thông tin gửi admin (kiểm bằng quét log trong test).
- **SC-007**: Số yêu cầu hỗ trợ "chưa vào được mạng vì chờ duyệt" gửi tới admin giảm về 0 sau khi phát hành.

## Assumptions

- Mô hình bảo mật theo D8 và D14: bất kỳ ai dùng launcher đều thấy được danh sách tài khoản đang chờ (tên, email) và duyệt được; đây là chấp nhận có chủ đích, chỉ có hộp xác nhận nhắc người dùng chọn đúng.
- Tra và chấp nhận lời mời không cần khoá admin (spike S1, NetBird 0.84.0); mã có dạng `nbi_` + 36 ký tự, link có dạng `https://<domain>/invite?token=<mã>`.
- User approval đang bật trên server, và áp dụng cho cả tài khoản Google (spike S2).
- Danh sách chờ duyệt và thao tác duyệt do gateway cung cấp qua đường công khai (`specs/001-polym-gateway-server`, User Story 1); feature này phụ thuộc gateway đã chạy.
- Feature này là feature launcher đầu tiên: dựng khung launcher và phần tối thiểu của luồng kết nối NetBird (FR-030 tới FR-035). Máy người dùng đã được cài NetBird sẵn; cài NetBird qua helper nâng quyền, khoá máy chủ quản lý và tạo firewall rule thuộc feature riêng.
- Nhận diện "chờ duyệt" dựa trên quy tắc S3; chuỗi lỗi chính xác khi chờ duyệt chưa được kiểm chứng thật và MUST được xác minh khi test E2E của feature này (việc còn mở trong `docs/spikes.md`).
- Wizard lần đầu có thanh tiến độ (`docs/design.md` 5.1) không thuộc feature này; feature này dùng màn chào và panel chính tối thiểu. Wizard làm cùng feature ổ mạng (004), khi đã đủ các bước.
- Launcher không tự điền mật khẩu vào trình duyệt; người dùng nhập lại email và mật khẩu vừa đặt trên trang đăng nhập.
- Đăng ký Google không cần lời mời; tài khoản Google được tạo khi đăng nhập lần đầu và rơi vào trạng thái chờ duyệt.
- Thời gian tự làm mới danh sách 15 giây và thời gian thử lại sau duyệt 30 giây là mặc định hợp lý cho vài chục người dùng.
