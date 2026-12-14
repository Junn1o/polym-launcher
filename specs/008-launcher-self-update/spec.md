# Feature Specification: Launcher tự cập nhật

**Feature Branch**: `008-launcher-self-update`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Mỗi lần mở, launcher kiểm tra manifest phiên bản do gateway phục vụ từ thư mục release. Có bản mới thì hiện ghi chú và cho cập nhật. Dưới min_supported thì bắt buộc. Gói cập nhật phải đúng chữ ký, cài xong tự khởi động lại."

Tài liệu tham chiếu: `docs/design.md` (mục 3.1, 3.11, 5.2, D1), `specs/001-polym-gateway-server/spec.md` (User Story 8, FR-027), `.specify/memory/constitution.md` (nguyên tắc II, VI).

## Clarifications

### Session 2026-12-13

- Q: Đặt nút "Kiểm tra cập nhật" và số phiên bản ở đâu (launcher không có màn Cài đặt)? → A: Màn "Tài khoản": dòng "Phiên bản <x.y.z>" và nút "Kiểm tra cập nhật"; thanh dưới cùng hiện số phiên bản.
- Q: Khi chạy nền liên tục có kiểm tra định kỳ không? → A: Có, mỗi 6 giờ; thấy bản mới thì tự tải gói trong nền và kiểm chữ ký sẵn. Bản tuỳ chọn: dấu "Có bản mới" + toast một lần, không popup. Bản bắt buộc: màn khoá hiện ngay khi người dùng mở cửa sổ.
- Q: Fedora có tự cập nhật không? → A: Chỉ thông báo: hiện bản mới, ghi chú, màn khoá khi bắt buộc; nút "Tải bản mới" mở gói RPM trên gateway bằng trình duyệt; người dùng tự cài. Không tải nền, không tự cài.
- Q: Ai build, ký gói và tạo manifest? → A: Máy dev build và ký; khoá riêng chỉ nằm trên máy dev (có mật khẩu); script trong repo sinh manifest và chép gói + manifest lên thư mục release qua SSH.

## User Scenarios & Testing *(mandatory)*

Có hai nhóm người dùng:
- **Người dùng launcher**: nhân viên không rành máy tính. Họ chỉ cần bấm một nút để có bản mới.
- **Admin**: đặt gói cập nhật đã ký và file mô tả phiên bản (manifest) vào thư mục release trên server. Admin quyết định bản mới là tuỳ chọn hay bắt buộc bằng cách đặt "phiên bản tối thiểu được hỗ trợ".

### User Story 1 - Cập nhật khi có bản mới (Priority: P1)

Người dùng mở launcher. Sau khi kết nối mạng công ty, launcher thấy có bản mới và hiện hộp thoại: "Có bản mới 1.3.0" kèm ghi chú thay đổi, nút "Cập nhật ngay" và "Để sau". Người dùng bấm "Cập nhật ngay": launcher tải gói, kiểm tra chữ ký, cài đặt (không có hộp thoại quản trị), rồi tự mở lại ở bản mới.

**Why this priority**: Là cách duy nhất đưa sửa lỗi và tính năng mới tới vài chục máy mà admin không phải đi cài từng máy.

**Independent Test**: Cài bản 1.2.0 trên một máy. Admin đặt bản 1.3.0 (đã ký) và manifest vào thư mục release. Mở launcher: thấy hộp thoại kèm ghi chú; bấm "Cập nhật ngay": launcher tự mở lại, màn Tài khoản hiện "Phiên bản 1.3.0", không có UAC.

**Acceptance Scenarios**:

1. **Given** máy chạy 1.2.0 và manifest báo 1.3.0 (tối thiểu 1.1.0), **When** mở launcher và đã kết nối, **Then** hiện hộp thoại "Có bản mới 1.3.0" kèm ghi chú thay đổi, "Cập nhật ngay" và "Để sau".
2. **Given** người dùng bấm "Cập nhật ngay", **When** tải, **Then** nếu gói chưa tải sẵn thì thấy thanh tiến trình tải; gói đã tải sẵn và chữ ký hợp lệ thì cài ngay; cài đặt không hiện UAC.
3. **Given** cài đặt xong, **When** hoàn tất, **Then** launcher tự đóng và mở lại ở bản mới, đưa người dùng về màn chính; thông báo "Đã cập nhật lên 1.3.0" hiện một lần.
4. **Given** người dùng bấm "Để sau", **When** dùng tiếp, **Then** launcher hoạt động bình thường, thanh dưới cùng có dấu "Có bản mới"; lần mở launcher sau hỏi lại.
5. **Given** manifest báo phiên bản bằng hoặc thấp hơn phiên bản đang chạy, **When** kiểm tra, **Then** không hiện gì (không bao giờ hạ phiên bản).
6. **Given** người dùng bấm "Kiểm tra cập nhật" ở màn Tài khoản, **When** kiểm tra xong, **Then** hiện hộp thoại bản mới, hoặc "Bạn đang dùng bản mới nhất (1.3.0)".

---

### User Story 2 - Cập nhật bắt buộc (Priority: P1)

Admin nâng "phiên bản tối thiểu" vì bản cũ có lỗi nghiêm trọng hoặc không còn tương thích với máy chủ. Máy đang chạy bản thấp hơn mức tối thiểu chỉ thấy một màn hình "Cần cập nhật để tiếp tục sử dụng" và nút "Cập nhật"; các chức năng khác bị khoá cho tới khi cập nhật.

**Why this priority**: Cho phép admin thay đổi máy chủ hoặc vá lỗi bảo mật mà không bị bản cũ cản trở.

**Independent Test**: Máy chạy 1.0.0, manifest báo 1.3.0 với tối thiểu 1.1.0. Mở launcher: chỉ thấy màn hình bắt buộc; không vào được các mục khác; bấm "Cập nhật": lên 1.3.0 và dùng bình thường.

**Acceptance Scenarios**:

1. **Given** phiên bản đang chạy thấp hơn phiên bản tối thiểu, **When** kiểm tra, **Then** launcher hiện màn hình chiếm toàn cửa sổ "Cần cập nhật để tiếp tục sử dụng" kèm ghi chú thay đổi và chỉ một nút "Cập nhật"; không có "Để sau".
2. **Given** màn hình bắt buộc đang hiện, **When** người dùng cố mở mục khác, chạy công cụ, hoặc gửi file, **Then** không được; thanh trạng thái hiện vàng "Cần cập nhật".
3. **Given** màn hình bắt buộc, **When** người dùng bấm "Cập nhật", **Then** việc tải, kiểm tra chữ ký, cài đặt và mở lại diễn ra như User Story 1.
4. **Given** việc cập nhật bắt buộc thất bại, **When** báo lỗi, **Then** màn hình vẫn khoá, có "Thử lại" và "Copy thông tin gửi admin".
5. **Given** đang có lần nhận file hoặc công cụ có cửa sổ log đang chạy, **When** người dùng bấm "Cập nhật" (bắt buộc hoặc không), **Then** launcher cảnh báo những việc sẽ bị gián đoạn và chờ người dùng xác nhận; công cụ đang chạy không bị dừng.

---

### User Story 3 - Từ chối gói không đáng tin (Priority: P1)

Nếu gói cập nhật không có chữ ký hợp lệ của Polym (bị sửa, bị thay, tải hỏng), launcher không cài và báo rõ cho người dùng và admin.

**Why this priority**: Launcher có quyền chạy trên mọi máy; một gói giả mạo sẽ chiếm toàn bộ máy người dùng. Đây là yêu cầu không thương lượng của constitution (nguyên tắc VI).

**Independent Test**: Đặt vào thư mục release một gói bị sửa một byte (hoặc ký bằng khoá khác). Bấm "Cập nhật ngay": launcher từ chối, giữ nguyên bản đang chạy, báo lỗi; log ghi rõ chữ ký không hợp lệ.

**Acceptance Scenarios**:

1. **Given** gói tải về có chữ ký không khớp, **When** kiểm tra, **Then** launcher không cài, xoá gói đã tải, hiện "Gói cập nhật không hợp lệ. Hãy báo admin" kèm "Copy thông tin gửi admin".
2. **Given** gói tải bị ngắt giữa chừng, **When** kết nối trở lại, **Then** launcher tải tiếp phần còn lại; gói chỉ được cài khi tải đủ và chữ ký hợp lệ.
3. **Given** manifest không đọc được hoặc thiếu trường bắt buộc, **When** kiểm tra, **Then** launcher bỏ qua lần kiểm tra này (không khoá người dùng), ghi log, và thử lại lần mở sau.
4. **Given** manifest không có gói cho nền tảng của máy, **When** kiểm tra, **Then** không hiện cập nhật cho máy này (kể cả khi dưới phiên bản tối thiểu), ghi log.

---

### Edge Cases

- Chưa kết nối mạng công ty khi mở: không kiểm tra; kiểm tra ngay khi kết nối thành công lần đầu trong phiên.
- Cài đặt bị ngắt (mất điện, tắt máy giữa chừng): bản cũ vẫn mở được; lần mở sau kiểm tra lại.
- Máy hết dung lượng khi tải: báo "Không đủ chỗ trống để tải bản cập nhật" kèm dung lượng cần.
- Ghi chú thay đổi rất dài hoặc rỗng: hộp thoại cuộn được; rỗng thì hiện "Không có ghi chú".
- Phiên bản tối thiểu cao hơn phiên bản mới nhất (admin cấu hình sai): coi như bắt buộc cập nhật lên bản mới nhất; ghi log cảnh báo.
- Hai cửa sổ launcher (không xảy ra vì chỉ cho một phiên bản chạy) — nếu người dùng mở lại khi đang cập nhật, lần mở mới bị bỏ qua.
- Người dùng tắt launcher khi đang tải: lần mở sau tải tiếp phần còn lại.
- Gói cập nhật được tải qua mạng công ty, không qua Internet; máy chủ ngừng phục vụ giữa chừng: báo lỗi với "Thử lại".
- Bản mới thay đổi cấu hình lưu trên máy: dữ liệu người dùng (cài đặt, lịch sử, khoá khôi phục, ký tự ổ) giữ nguyên sau cập nhật.

## Requirements *(mandatory)*

### Functional Requirements

**Kiểm tra**

- **FR-001**: Launcher MUST kiểm tra manifest phiên bản từ gateway qua kênh trong mạng công ty mỗi lần mở (ngay khi đã kết nối), mỗi 6 giờ khi đang chạy (kể cả chạy nền ở khay), và khi người dùng bấm "Kiểm tra cập nhật" ở màn Tài khoản.
- **FR-002**: Manifest MUST chứa phiên bản mới nhất, phiên bản tối thiểu được hỗ trợ, ghi chú thay đổi, và cho mỗi nền tảng: địa chỉ gói và chữ ký. Manifest thiếu trường bắt buộc hoặc không đọc được MUST bị bỏ qua (không khoá người dùng) và ghi log.
- **FR-003**: Launcher MUST so sánh phiên bản theo thứ tự ngữ nghĩa (major.minor.patch); chỉ đề nghị khi bản trong manifest mới hơn bản đang chạy; MUST NOT bao giờ hạ phiên bản.
- **FR-004**: Khi chưa kết nối mạng công ty, launcher MUST NOT kiểm tra và MUST NOT hiện lỗi; kiểm tra khi kết nối thành công.

**Cập nhật tuỳ chọn**

- **FR-010**: Khi có bản mới và phiên bản đang chạy không thấp hơn mức tối thiểu, launcher MUST hiện hộp thoại có số phiên bản, ghi chú thay đổi, "Cập nhật ngay" và "Để sau".
- **FR-011**: "Để sau" MUST cho dùng tiếp bình thường, hiện dấu "Có bản mới" ở thanh dưới cùng, và hỏi lại ở lần mở sau.
- **FR-012**: Khi lần kiểm tra định kỳ (FR-001) thấy bản tuỳ chọn mới, launcher MUST NOT hiện hộp thoại; MUST hiện dấu "Có bản mới" và một toast cho mỗi phiên bản mới. Khi thấy bản bắt buộc, màn hình bắt buộc (FR-020) MUST hiện ngay khi cửa sổ đang mở hoặc lần kế tiếp người dùng mở cửa sổ.

**Cập nhật bắt buộc**

- **FR-020**: Khi phiên bản đang chạy thấp hơn phiên bản tối thiểu, launcher MUST hiện màn hình bắt buộc chiếm toàn cửa sổ với ghi chú và chỉ nút "Cập nhật"; mọi chức năng khác MUST bị khoá cho tới khi cập nhật xong.
- **FR-021**: Khi cập nhật bắt buộc thất bại, màn hình MUST vẫn khoá, kèm "Thử lại" và "Copy thông tin gửi admin".

**Tải, kiểm tra, cài đặt**

- **FR-030**: Launcher MUST tải gói qua mạng công ty và tải tiếp được sau khi bị ngắt (kể cả sau khi đóng/mở lại launcher). Thấy bản mới (tuỳ chọn hoặc bắt buộc) thì MUST tự tải gói trong nền và kiểm chữ ký ngay khi tải xong; MUST NOT cài khi người dùng chưa bấm "Cập nhật"/"Cập nhật ngay". Người dùng bấm khi gói chưa tải xong thì hiện tiến trình.
- **FR-031**: Launcher MUST kiểm tra chữ ký gói bằng khoá công khai cập nhật của Polym được gắn sẵn trong launcher trước khi cài; chữ ký không hợp lệ MUST dẫn tới từ chối cài, xoá gói đã tải, và báo "Gói cập nhật không hợp lệ. Hãy báo admin".
- **FR-032**: Trên Windows, cài đặt MUST chạy trong phạm vi người dùng, không hiện UAC (D1, constitution II).
- **FR-033**: Trước khi cài, nếu đang có việc sẽ bị gián đoạn (nhận/gửi file, cửa sổ log công cụ), launcher MUST liệt kê và chờ người dùng xác nhận; công cụ đang chạy MUST NOT bị dừng.
- **FR-034**: Cài xong, launcher MUST tự khởi động lại ở bản mới và hiện "Đã cập nhật lên <phiên bản>" một lần.
- **FR-035**: Cài thất bại hoặc bị ngắt MUST để bản cũ vẫn mở và dùng được.
- **FR-036**: Dữ liệu người dùng trên máy (cài đặt, lịch sử gửi/nhận, khoá khôi phục, ký tự ổ, cấu hình công cụ hợp lệ gần nhất) MUST được giữ nguyên qua cập nhật.

**Chung**

- **FR-040**: Mọi lỗi MUST có câu giải thích tiếng Việt, "Thử lại" và "Copy thông tin gửi admin" (phiên bản hiện tại, phiên bản đích, mã lỗi, 50 dòng log cuối).
- **FR-041**: Log MUST ghi mỗi lần kiểm tra (kết quả, phiên bản thấy được), tải (thành công/thất bại), kiểm tra chữ ký (hợp lệ/không), cài đặt (kết quả).
- **FR-042**: Màn Tài khoản (dòng "Phiên bản <x.y.z>" cạnh nút "Kiểm tra cập nhật") và thanh dưới cùng MUST hiện phiên bản đang chạy.

**Fedora**

- **FR-050**: Trên Fedora, launcher MUST kiểm tra và hiện bản mới như trên (hộp thoại, dấu "Có bản mới", màn hình bắt buộc), nhưng MUST NOT tự tải hay tự cài. Nút "Cập nhật"/"Cập nhật ngay" được thay bằng "Tải bản mới": mở địa chỉ gói RPM trên gateway bằng trình duyệt mặc định; người dùng tự cài rồi mở lại launcher. FR-030 đến FR-034 chỉ áp dụng cho Windows.

**Phát hành**

- **FR-060**: Repo MUST có script phát hành chạy trên máy dev: nhận phiên bản, phiên bản tối thiểu và file ghi chú; ký gói Windows bằng khoá riêng (hỏi mật khẩu, không ghi khoá hay mật khẩu vào repo, log hay manifest); sinh manifest; kiểm chữ ký vừa ký bằng khoá công khai gắn trong launcher; rồi chép gói (Windows, RPM nếu có) và manifest lên thư mục release qua SSH, manifest chép sau cùng.

### Key Entities

- **Manifest phiên bản**: phiên bản mới nhất, phiên bản tối thiểu, ghi chú, danh sách gói theo nền tảng (địa chỉ, chữ ký).
- **Gói cập nhật**: nền tảng, phiên bản, phần đã tải, trạng thái chữ ký.
- **Trạng thái cập nhật**: không có bản mới / có bản mới (tuỳ chọn) / bắt buộc / đang tải / đang cài / lỗi; lần hoãn gần nhất.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Ít nhất 90% máy đang hoạt động chạy bản mới nhất trong vòng 3 ngày làm việc sau khi admin phát hành bản tuỳ chọn.
- **SC-002**: 100% máy chạy dưới phiên bản tối thiểu không dùng được chức năng nào khác cho tới khi cập nhật (kiểm bằng test).
- **SC-003**: Từ lúc bấm "Cập nhật ngay" tới khi launcher mở lại ở bản mới mất dưới 2 phút trên mạng công ty bình thường.
- **SC-004**: 100% gói có chữ ký sai, bị sửa, hoặc tải hỏng bị từ chối và không được cài (kiểm bằng bộ test).
- **SC-005**: 0 lần cập nhật trên Windows hiện hộp UAC.
- **SC-006**: 0 lần cập nhật thất bại làm máy không còn mở được launcher.

## Assumptions

- Gateway phục vụ manifest và gói từ thư mục release qua kênh trong mạng, hỗ trợ tải tiếp theo khoảng byte, chặn đường dẫn ra ngoài thư mục (`specs/001-polym-gateway-server` User Story 8, FR-027). Cùng nội dung cũng có trên ổ release (`R:\launcher\manifest.json`) nhưng launcher dùng gateway làm nguồn chính.
- Khoá ký riêng chỉ nằm trên máy dev, có mật khẩu, không lên GitHub hay server; khoá công khai được gắn vào launcher lúc build. Sao lưu và thay khoá nằm ngoài phạm vi feature này.
- Phát hành bằng script FR-060 trên máy dev; không có giao diện phát hành.
- Chỉ một phiên bản launcher chạy tại một thời điểm trên mỗi người dùng hệ điều hành.
- Launcher kiểm tra mỗi 6 giờ khi đang chạy liên tục (Clarifications 2026-12-13); gói tải sẵn chỉ giữ một bản (bản mới nhất), bản cũ hơn bị xoá.
- Ghi chú thay đổi là văn bản thuần (có thể xuống dòng); không hiển thị định dạng phức tạp.
- Trên Fedora, gói là RPM; người dùng tự cài bằng công cụ của hệ thống (cần quyền quản trị). Launcher không kiểm chữ ký RPM.
