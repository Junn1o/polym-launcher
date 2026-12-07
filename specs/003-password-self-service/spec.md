# Feature Specification: Tự đổi và đặt lại mật khẩu

**Feature Branch**: `003-password-self-service`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Lần đầu kết nối, launcher đăng ký recovery key gắn máy và lưu an toàn (Credential Manager / keyring). Người dùng đổi hoặc đặt lại mật khẩu mà không cần admin: nếu đang kết nối thì xác thực qua mạng, nếu mất kết nối thì dùng recovery key của máy. Tài khoản admin/owner bị từ chối kèm hướng dẫn. Tài khoản Google không có chức năng này. Máy không có key mà đang offline thì hướng dẫn liên hệ admin. Sau khi đổi, launcher tự kết nối lại."

Tài liệu tham chiếu: `docs/design.md` (mục 3.6, 4.1, 4.2, 5.2), `docs/spikes.md` (S4), `specs/001-polym-gateway-server/spec.md` (User Story 3), `.specify/memory/constitution.md`.

## Clarifications

### Session 2026-12-07

- Q: Lối vào "Quên mật khẩu?" chỉ ở màn Chào, hay thêm ở màn đang đăng nhập trong trình duyệt và màn lỗi đăng nhập? → A: Màn Chào, màn đang đăng nhập (LoggingIn) và màn lỗi đăng nhập; bấm ở màn đang đăng nhập thì huỷ lần đăng nhập đang chờ rồi mở form.
- Q: E2E đổi mật khẩu thật (đóng S4) có chạy trên server thật bằng tài khoản local test không? → A: Có; admin tạo tài khoản local test riêng, chạy E2E trên server thật, xong thì admin xoá hoặc khoá tài khoản đó.

## User Scenarios & Testing *(mandatory)*

Người dùng là nhân viên không rành máy tính, có tài khoản đăng nhập bằng email và mật khẩu (tài khoản local). "Đang kết nối" nghĩa là máy đang ở trong mạng công ty (VPN). "Mất kết nối" nghĩa là máy có Internet nhưng không vào được VPN, ví dụ vì đã quên mật khẩu.

### User Story 1 - Đặt lại mật khẩu khi đã quên (máy mất kết nối) (Priority: P1)

Người dùng quên mật khẩu nên không đăng nhập được, máy không vào được mạng công ty. Ở màn chào, họ bấm "Quên mật khẩu?". Launcher nhận ra máy này có khoá khôi phục của tài khoản họ, hiện sẵn email, và chỉ yêu cầu nhập mật khẩu mới hai lần. Bấm "Đặt lại", mật khẩu được đổi, launcher tự kết nối lại và nhắc họ đăng nhập trong trình duyệt bằng mật khẩu mới.

**Why this priority**: Quên mật khẩu là lý do phổ biến nhất khiến người dùng bị kẹt ngoài mạng và phải gọi admin. Đây là giá trị chính của tính năng.

**Independent Test**: Trên một máy đã từng kết nối (đã có khoá), ngắt VPN, bấm "Quên mật khẩu?", đặt mật khẩu mới. Đăng nhập bằng mật khẩu mới thành công; mật khẩu cũ bị từ chối.

**Acceptance Scenarios**:

1. **Given** máy đã có khoá khôi phục của tài khoản a@cty.vn và đang mất kết nối, **When** người dùng bấm "Quên mật khẩu?", **Then** launcher hiện form với email a@cty.vn điền sẵn (không sửa được), hai ô mật khẩu mới và danh sách điều kiện kiểm tra trực tiếp.
2. **Given** mật khẩu mới đạt mọi điều kiện, **When** người dùng bấm "Đặt lại", **Then** mật khẩu được đổi, launcher hiện "Đã đổi mật khẩu", rồi tự chạy lại kết nối mạng và nhắc "Đã đổi mật khẩu. Bạn cần đăng nhập lại bằng mật khẩu mới trong cửa sổ trình duyệt".
3. **Given** máy có khoá của hai tài khoản (hai người dùng chung máy), **When** bấm "Quên mật khẩu?", **Then** launcher cho chọn tài khoản trước khi hiện form.
4. **Given** máy **không** có khoá khôi phục nào và đang mất kết nối, **When** bấm "Quên mật khẩu?", **Then** launcher hiện "Không thể tự đặt lại trên máy này. Hãy liên hệ admin" kèm "Copy thông tin gửi admin", không hiện form.
5. **Given** khoá trên máy đã bị admin thu hồi hoặc không còn khớp, **When** gửi yêu cầu đặt lại, **Then** launcher hiện "Máy này không còn quyền tự đặt lại mật khẩu. Hãy liên hệ admin".
6. **Given** trang đăng nhập đã mở trong trình duyệt và launcher đang chờ, **When** người dùng bấm "Quên mật khẩu?" trên launcher, **Then** launcher huỷ lần đăng nhập đang chờ và mở form đặt lại như kịch bản 1.
7. **Given** máy không có Internet, **When** bấm "Đặt lại", **Then** launcher hiện "Không có kết nối Internet" với nút "Thử lại", và giữ nguyên mật khẩu đã nhập.

---

### User Story 2 - Đăng ký khoá khôi phục tự động lần đầu kết nối (Priority: P1)

Lần đầu máy kết nối thành công vào mạng công ty bằng một tài khoản local, launcher lặng lẽ xin máy chủ một khoá khôi phục dành riêng cho máy và tài khoản đó, rồi cất vào kho bí mật an toàn của hệ điều hành. Người dùng không phải làm gì và không bao giờ nhìn thấy khoá.

**Why this priority**: Không có khoá thì User Story 1 không thể chạy. Phải xảy ra trước khi người dùng quên mật khẩu.

**Independent Test**: Kết nối lần đầu trên một máy mới bằng tài khoản local. Kiểm tra kho bí mật của hệ điều hành có một mục khoá cho tài khoản đó, và máy chủ ghi nhận một khoá cho (tài khoản, máy). Kết nối lần hai không tạo khoá mới.

**Acceptance Scenarios**:

1. **Given** máy chưa có khoá cho tài khoản local đang kết nối, **When** kết nối thành công, **Then** launcher đăng ký khoá và lưu vào kho bí mật của hệ điều hành dưới người dùng hệ điều hành hiện tại.
2. **Given** máy đã có khoá cho tài khoản này, **When** kết nối lại, **Then** launcher không đăng ký lại.
3. **Given** khoá trong kho bí mật bị xoá (ví dụ người dùng dọn Credential Manager) hoặc lần đặt lại trước báo khoá không hợp lệ, **When** kết nối thành công lần sau, **Then** launcher đăng ký khoá mới, thay khoá cũ của máy này trên máy chủ.
4. **Given** tài khoản là Google, owner, hoặc admin, **When** kết nối thành công, **Then** launcher không đăng ký khoá (không dùng được cho các tài khoản này).
5. **Given** việc đăng ký thất bại (máy chủ lỗi), **When** kết nối vẫn thành công, **Then** người dùng vẫn dùng launcher bình thường; launcher thử đăng ký lại ở lần mở hoặc kết nối sau, chỉ ghi log, không hiện lỗi.

---

### User Story 3 - Đổi mật khẩu khi đang kết nối (Priority: P2)

Người dùng đang trong mạng muốn đổi mật khẩu (nhớ hay quên mật khẩu cũ đều được). Ở mục "Tài khoản", họ bấm "Đổi/Đặt lại mật khẩu", nhập mật khẩu mới hai lần, bấm "Đổi". Launcher không hỏi mật khẩu cũ, vì máy đang kết nối đã đủ chứng minh danh tính. Đổi xong, phiên đăng nhập cũ bị huỷ và launcher tự kết nối lại.

**Why this priority**: Cần thiết nhưng ít khẩn cấp hơn: người đang kết nối không bị kẹt.

**Independent Test**: Trên máy đang kết nối, đổi mật khẩu từ mục Tài khoản. Launcher kết nối lại, đăng nhập bằng mật khẩu mới thành công.

**Acceptance Scenarios**:

1. **Given** máy đang kết nối bằng tài khoản local thường, **When** người dùng mở "Đổi/Đặt lại mật khẩu", **Then** form chỉ có hai ô mật khẩu mới và danh sách điều kiện, không có ô mật khẩu cũ.
2. **Given** mật khẩu hợp lệ, **When** bấm "Đổi", **Then** mật khẩu được đổi, launcher báo "Đã đổi mật khẩu", rồi tự chạy lại kết nối mạng. Nếu NetBird yêu cầu đăng nhập lại, launcher nhắc "Đã đổi mật khẩu. Bạn cần đăng nhập lại bằng mật khẩu mới trong cửa sổ trình duyệt"; nếu NetBird tự kết nối lại được thì về thẳng panel chính.
3. **Given** kết nối bị mất giữa lúc người dùng đang điền form, **When** bấm "Đổi", **Then** launcher tự chuyển sang cách đặt lại bằng khoá của máy (User Story 1) nếu có khoá, hoặc hiện hướng dẫn liên hệ admin nếu không có.

---

### User Story 4 - Tài khoản không được tự đặt lại (Priority: P2)

Tài khoản Google không có mật khẩu trong hệ thống nên chức năng bị ẩn. Tài khoản quản trị (owner, admin) bị từ chối và được hướng dẫn cách đổi đúng.

**Why this priority**: Bảo vệ tài khoản quản trị và tránh làm người dùng Google bối rối.

**Independent Test**: Đăng nhập lần lượt bằng tài khoản Google, admin, owner. Kiểm tra giao diện và thông báo đúng như kịch bản; máy chủ không đổi gì.

**Acceptance Scenarios**:

1. **Given** tài khoản Google đang kết nối, **When** mở mục "Tài khoản", **Then** không có nút đổi mật khẩu; thay vào đó hiện "Mật khẩu do Google quản lý".
2. **Given** tài khoản admin hoặc owner, **When** mở mục "Tài khoản", **Then** nút đổi mật khẩu được thay bằng hướng dẫn "Tài khoản quản trị không tự đặt lại qua launcher. Hãy đổi mật khẩu trên trang quản trị NetBird (mục Change Password), hoặc nhờ người quản trị server."
3. **Given** máy chủ vẫn từ chối vì tài khoản là quản trị hoặc không phải local (ví dụ vai trò vừa đổi), **When** gửi yêu cầu theo bất kỳ cách nào, **Then** launcher hiện đúng hướng dẫn tương ứng ở trên, không hiện lỗi thô.

---

### Edge Cases

- Mật khẩu mới không đạt policy dù kiểm tra phía launcher đã qua (policy máy chủ đổi): máy chủ chỉ trả mã lỗi, nên launcher hiện "Mật khẩu chưa đủ mạnh theo máy chủ" kèm danh sách điều kiện của launcher, và giữ mật khẩu đã nhập.
- Mật khẩu mới trùng mật khẩu cũ: chấp nhận (không có quy định cấm).
- Đặt lại thành công nhưng kết nối lại thất bại (ví dụ người dùng đóng trình duyệt): vẫn báo "Đã đổi mật khẩu"; màn kết nối hiện lỗi riêng với "Thử lại".
- Hai Windows user trên cùng máy: mỗi người có kho bí mật riêng; khoá của người này không thấy được từ phiên của người kia.
- Người dùng cài lại launcher: khoá trong kho bí mật vẫn còn (không bị xoá khi gỡ cài đặt) và vẫn dùng được.
- Cài lại Windows hoặc đổi máy: máy mới không có khoá; lần kết nối đầu trên máy mới tự đăng ký khoá mới; khoá của máy cũ vẫn còn trên máy chủ cho tới khi admin thu hồi.
- Nhiều lần đặt lại liên tiếp: mỗi lần đều hợp lệ; khoá không bị tiêu hao sau khi dùng.
- Người dùng bấm "Đặt lại" hai lần: chỉ gửi một yêu cầu; nút bị khoá trong lúc chờ.
- Máy chủ NetBird đang khởi động lại: hiện "Máy chủ đang bận, hãy thử lại sau ít phút" với "Thử lại"; không xoá khoá.
- Kho bí mật của hệ điều hành không dùng được (bị khoá, dịch vụ tắt trên Fedora): không đăng ký khoá, ghi log, và "Quên mật khẩu?" hiện hướng dẫn liên hệ admin.

## Requirements *(mandatory)*

### Functional Requirements

**Khoá khôi phục**

- **FR-001**: Launcher MUST có một mã máy ổn định cho mỗi cài đặt trên mỗi người dùng hệ điều hành, giữ nguyên qua các lần cập nhật và cài lại launcher.
- **FR-002**: Khi kết nối thành công bằng tài khoản local có vai trò người dùng thường, và chưa có khoá hợp lệ cho cặp (tài khoản, máy), launcher MUST đăng ký khoá khôi phục với gateway qua kênh trong mạng công ty.
- **FR-003**: Launcher MUST lưu khoá vào kho bí mật của hệ điều hành (Windows Credential Manager; Secret Service/keyring trên Fedora), gắn với email tài khoản; MUST NOT lưu khoá vào file thường, log, cấu hình, hay "Copy thông tin gửi admin".
- **FR-004**: Launcher MUST NOT đăng ký khoá cho tài khoản Google, owner, hoặc admin.
- **FR-005**: Đăng ký thất bại MUST NOT chặn hay báo lỗi cho người dùng; launcher MUST thử lại ở lần kết nối hoặc lần mở sau.
- **FR-006**: Khi gateway báo khoá không hợp lệ trong một lần đặt lại, launcher MUST xoá khoá cục bộ của tài khoản đó, nhờ vậy lần kết nối thành công tiếp theo đăng ký khoá mới (FR-002).

**Đặt lại / đổi mật khẩu**

- **FR-010**: Launcher MUST có lối vào "Quên mật khẩu?" ở màn chào (chưa kết nối), màn đang đăng nhập trong trình duyệt và màn lỗi đăng nhập; bấm ở màn đang đăng nhập MUST huỷ lần đăng nhập đang chờ trước khi mở form. Launcher MUST có nút "Đổi/Đặt lại mật khẩu" ở mục "Tài khoản" (khi đang kết nối).
- **FR-011**: Form MUST có hai ô mật khẩu mới, kiểm tra trực tiếp policy (ít nhất 8 ký tự; có chữ hoa; có chữ số; có ký tự đặc biệt, kể cả khoảng trắng; hai ô khớp), và chỉ cho gửi khi mọi điều kiện đạt. Form MUST NOT hỏi mật khẩu cũ.
- **FR-012**: Khi đang kết nối, launcher MUST đặt lại qua kênh trong mạng công ty, trong đó gateway nhận ra người dùng từ máy đang kết nối.
- **FR-013**: Khi mất kết nối và máy có khoá, launcher MUST đặt lại qua đường công khai, gửi email, mã máy, khoá và mật khẩu mới; email lấy từ khoá đã lưu, người dùng không gõ.
- **FR-014**: Khi máy có khoá cho nhiều tài khoản, launcher MUST cho người dùng chọn tài khoản trước khi đặt lại.
- **FR-015**: Khi mất kết nối và máy không có khoá dùng được, launcher MUST hiện "Không thể tự đặt lại trên máy này. Hãy liên hệ admin" kèm "Copy thông tin gửi admin".
- **FR-016**: Launcher MUST tự chọn đường đặt lại theo trạng thái kết nối tại thời điểm gửi, không bắt người dùng chọn.
- **FR-017**: Sau khi đặt lại thành công, launcher MUST báo "Đã đổi mật khẩu", rồi tự chạy lại luồng kết nối mạng (feature kết nối NetBird) và nhắc đăng nhập bằng mật khẩu mới.
- **FR-018**: Mật khẩu mới MUST chỉ tồn tại trong bộ nhớ cho tới khi gửi xong; MUST NOT ghi đĩa hoặc log.

**Tài khoản bị loại trừ**

- **FR-020**: Với tài khoản Google, mục "Tài khoản" MUST ẩn chức năng và hiện "Mật khẩu do Google quản lý"; "Quên mật khẩu?" không áp dụng cho tài khoản Google đã biết trên máy.
- **FR-021**: Với owner/admin, launcher MUST ẩn form và hiện hướng dẫn đổi trên trang quản trị NetBird hoặc nhờ người quản trị server.
- **FR-022**: Launcher MUST dịch các từ chối của gateway thành thông báo tiếng Việt: tài khoản quản trị (`ADMIN_RESET_FORBIDDEN`), không phải tài khoản email (`NOT_LOCAL_USER`), khoá không hợp lệ (`INVALID_KEY`), mật khẩu yếu (`WEAK_PASSWORD`), máy chủ bận (`UPSTREAM_UNAVAILABLE`), không có mạng.
- **FR-023**: Khi đặt lại trong mạng mà gateway không nhận ra máy (`UNKNOWN_PEER`, ví dụ vừa mất kết nối), launcher MUST xử lý như mất kết nối (User Story 3, kịch bản 3).

**Chung**

- **FR-030**: Mọi lỗi MUST có câu giải thích, "Thử lại" (giữ nguyên dữ liệu đã nhập) và "Copy thông tin gửi admin" (mã lỗi, version, 50 dòng log cuối, không chứa mật khẩu hay khoá).
- **FR-031**: Log MUST ghi các sự kiện: đăng ký khoá (thành công/thất bại), đặt lại (đường nào, kết quả, mã lỗi) mà không ghi bí mật.

### Key Entities

- **Mã máy**: định danh ổn định của một cài đặt launcher trên một người dùng hệ điều hành.
- **Khoá khôi phục (phía máy)**: bí mật gắn với (email tài khoản, mã máy), nằm trong kho bí mật của hệ điều hành; bị xoá khỏi máy khi gateway báo không hợp lệ.
- **Yêu cầu đặt lại**: đường (trong mạng hoặc công khai), tài khoản, mật khẩu mới (chỉ trong bộ nhớ), kết quả.
- **Thông tin tài khoản hiện tại**: email, nguồn đăng nhập (local/Google), vai trò; quyết định chức năng nào hiện ra.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng quên mật khẩu trên máy đã từng kết nối tự đặt lại và vào lại được mạng trong dưới 2 phút, không cần admin.
- **SC-002**: Ít nhất 95% máy dùng tài khoản local có khoá khôi phục hợp lệ sau lần kết nối thành công đầu tiên.
- **SC-003**: 100% yêu cầu đặt lại cho tài khoản Google, owner, admin bị từ chối và người dùng thấy hướng dẫn tiếng Việt tương ứng (kiểm bằng bộ test).
- **SC-004**: 0 lần khoá khôi phục hoặc mật khẩu xuất hiện trong file log, file cấu hình, hay thông tin gửi admin (kiểm bằng quét trong test).
- **SC-005**: Số yêu cầu "quên mật khẩu" gửi tới admin giảm ít nhất 80% sau khi phát hành.
- **SC-006**: 90% người dùng thử nghiệm hoàn tất đặt lại ở lần thử đầu mà không hỏi ai.

## Assumptions

- Gateway cung cấp đăng ký khoá và đặt lại mật khẩu (trong mạng và công khai) theo `specs/001-polym-gateway-server` User Story 3; feature này phụ thuộc gateway đã chạy.
- Việc đổi mật khẩu trên máy chủ huỷ phiên đăng nhập cũ (spike S4), nên luôn phải kết nối lại sau khi đổi. S4 mới xác minh cú pháp; E2E của feature này đóng S4 trên server thật (chưa có staging) bằng một tài khoản local test do admin tạo riêng, xoá hoặc khoá sau khi xong. Không dùng tài khoản thật của nhân viên.
- Thông tin vai trò và nguồn đăng nhập của người dùng lấy từ gateway khi đang kết nối (`specs/001-polym-gateway-server` User Story 4) và được launcher nhớ lại để quyết định giao diện khi mất kết nối.
- Mô hình bảo mật theo D9 và D14: khi đang kết nối, máy trong mạng là đủ chứng minh danh tính (không hỏi mật khẩu cũ); không giới hạn số lần thử.
- Khoá không hết hạn và không bị tiêu hao khi dùng; mất hiệu lực khi máy đăng ký lại hoặc admin thu hồi.
- Gỡ cài đặt launcher không xoá khoá trong kho bí mật, để cài lại vẫn dùng được.
- Việc chạy lại kết nối mạng và mở trình duyệt đăng nhập đã có ở launcher của `specs/002-register-and-approve`; feature này chỉ gọi vào.
- Tài khoản admin/owner tự đổi mật khẩu được trên dashboard NetBird (chức năng Change Password dành cho tài khoản local trên bản self-hosted).
