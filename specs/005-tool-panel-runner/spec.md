# Feature Specification: Bảng công cụ và chạy tool từ ổ mạng

**Feature Branch**: `005-tool-panel-runner`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Launcher đọc launcher.toml trên ổ tool để dựng giao diện: tiêu đề, màu nhấn, thông báo, tool ghim, bật/tắt tính năng, category, tool (tên, mô tả, icon là file ảnh trên ổ hoặc icon Lucide có sẵn, kind python|exe|bat, runtime, entry, args, console, platforms). Chạy tool trực tiếp từ ổ mạng: Python bằng runtime embeddable trên ổ (không cài Python ở client, -B, PYTHONDONTWRITEBYTECODE), exe trực tiếp, bat bằng cmd với thư mục làm việc trên ổ chữ cái. console=true thì mở cửa sổ log trực tiếp có nút Dừng. Tự đọc lại cấu hình, giữ bản hợp lệ gần nhất khi file lỗi. Có ô tìm kiếm."

Tài liệu tham chiếu: `docs/design.md` (mục 3.8, 5.1, 5.2, 5.3, D11, D13), `docs/spikes.md` (S5), `specs/004-network-drives/spec.md`, `specs/001-polym-gateway-server/spec.md` (FR-044), `.specify/memory/constitution.md`.

## Clarifications

### Session 2026-12-09

- Q: Trên Fedora, 005 làm gì với bảng công cụ khi 004 không gắn ổ tool trên Fedora? → A: 005 chỉ làm Windows; Fedora ẩn mục "Công cụ", thẻ ghim và thông báo, ghi rõ chưa hỗ trợ; chạy công cụ trên Fedora làm ở feature sau cùng ổ mạng Fedora.
- Q: Spike S5 chưa làm, xử lý SC-005 thế nào? → A: Đo S5 trong E2E của 005 bằng công cụ Python mẫu trên ổ tool, cả kết nối trực tiếp lẫn relay; 005 không chờ S5. Không đạt SC-005 thì ghi vào `docs/spikes.md` và mở feature sau (chép công cụ về máy hoặc cache).
- Q: Log của công cụ `console=true` hiện ở đâu? → A: Màn "Đang chạy" trong cửa sổ launcher, mỗi lần chạy một tab log; không mở cửa sổ hệ điều hành mới; quay lại bảng công cụ thì công cụ vẫn chạy.
- Q: Công cụ chạy ẩn lỗi khi cửa sổ launcher đang ẩn xuống khay hoặc thu nhỏ thì báo thế nào? → A: Hiện thông báo hệ thống "<tên công cụ> gặp lỗi"; bấm vào mở launcher tới thông báo lỗi (nếu Windows hỗ trợ; không thì lỗi hiện khi mở launcher từ khay). Cửa sổ đang hiện thì chỉ báo trong launcher.
- Q: Mọi người dùng có thấy cùng danh sách công cụ không? → A: Có; chỉ lọc theo nền tảng. Giới hạn công cụ theo nhóm hay email là ngoài phạm vi (ổ tool dùng chung một credential nên ẩn thẻ không chặn được quyền đọc file).

## User Scenarios & Testing *(mandatory)*

Có hai nhóm người dùng:
- **Người dùng launcher**: nhân viên không rành máy tính. Họ chỉ thấy các thẻ công cụ và bấm để chạy.
- **Admin**: soạn file khai báo `launcher.toml` trên ổ tool (trên server) để quyết định giao diện và danh sách công cụ. Admin không cần phát hành bản launcher mới để thêm, sửa hay bỏ công cụ.

### User Story 1 - Bấm một thẻ để chạy công cụ (Priority: P1)

Người dùng mở mục "Công cụ", thấy các thẻ công cụ xếp theo nhóm, mỗi thẻ có icon và tên; rê chuột vào thì thấy mô tả. Bấm một thẻ, công cụ chạy ngay từ ổ mạng mà máy không cần cài gì thêm (kể cả Python). Thẻ hiện biểu tượng xoay khi công cụ đang chạy.

**Why this priority**: Chạy công cụ nội bộ là lý do chính người dùng mở launcher hằng ngày.

**Independent Test**: Admin khai báo ba công cụ (một Python, một chương trình exe, một file bat) trên ổ tool. Trên một máy Windows sạch (không có Python), bấm từng thẻ: cả ba chạy đúng, đọc được file trong thư mục của chính công cụ, và thẻ hiện trạng thái đang chạy tới khi công cụ kết thúc.

**Acceptance Scenarios**:

1. **Given** file khai báo có công cụ Python dùng runtime khai báo sẵn trên ổ tool, **When** người dùng bấm thẻ, **Then** công cụ chạy bằng runtime đó trên ổ mạng; máy không cần cài Python; công cụ không cố ghi file bộ nhớ đệm vào ổ tool chỉ đọc.
2. **Given** công cụ kiểu chương trình (exe), **When** bấm thẻ, **Then** chương trình chạy trực tiếp từ ổ tool, thư mục làm việc là thư mục của công cụ.
3. **Given** công cụ kiểu file lệnh (bat), **When** bấm thẻ, **Then** file chạy với thư mục làm việc là thư mục công cụ **trên ổ chữ cái** (ví dụ `T:\cleanup`), không phải đường dẫn mạng dạng `\\server\...`.
4. **Given** công cụ có khai báo tham số, **When** chạy, **Then** công cụ nhận đúng các tham số đó theo thứ tự.
5. **Given** công cụ bất kỳ, **When** chạy, **Then** công cụ biết được thư mục share (ví dụ `P:\`) và email người dùng hiện tại thông qua thông tin môi trường được launcher cung cấp.
6. **Given** công cụ đang chạy, **When** nhìn thẻ, **Then** thẻ có biểu tượng xoay; khi công cụ kết thúc, biểu tượng biến mất.
7. **Given** công cụ đang chạy, **When** bấm lại thẻ, **Then** launcher hỏi "Công cụ đang chạy. Chạy thêm một lần nữa?" thay vì chạy ngay.

---

### User Story 2 - Admin đổi giao diện và danh sách công cụ bằng một file (Priority: P1)

Admin sửa file khai báo trên ổ tool: đổi tiêu đề, màu nhấn, dòng thông báo, công cụ ghim ở Trang chủ, bật/tắt các tính năng, thêm nhóm và công cụ. Launcher của mọi người tự cập nhật theo trong vài phút, không cần cài lại.

**Why this priority**: Đây là cách duy nhất để đưa công cụ tới người dùng. Không có thì bảng công cụ trống.

**Independent Test**: Sửa file khai báo (đổi tiêu đề, thêm một công cụ, thêm thông báo). Trên một máy đang mở launcher, sau tối đa 5 phút (hoặc bấm "Làm mới"), thấy tiêu đề mới, công cụ mới và thông báo.

**Acceptance Scenarios**:

1. **Given** file khai báo có tiêu đề, màu nhấn và dòng thông báo, **When** launcher đọc file, **Then** tiêu đề cửa sổ/thanh trên dùng tiêu đề đó, màu nhấn của giao diện đổi theo, và thông báo hiện ở Trang chủ; thông báo rỗng thì ẩn.
2. **Given** danh sách công cụ ghim, **When** mở Trang chủ, **Then** các công cụ ghim hiện theo đúng thứ tự khai báo; mã công cụ không tồn tại bị bỏ qua.
3. **Given** các nhóm có thứ tự và công cụ có thứ tự trong nhóm, **When** mở mục "Công cụ", **Then** nhóm và thẻ hiện đúng thứ tự khai báo; công cụ không khai báo thứ tự đứng sau, xếp theo tên.
4. **Given** cờ tính năng gửi file, đổi tên máy, duyệt tài khoản, **When** cờ tắt, **Then** mục tương ứng trong menu bị ẩn; bật thì hiện.
5. **Given** icon là tên icon có sẵn (dạng `lucide:<tên>`), **When** hiển thị thẻ, **Then** dùng icon có sẵn trong launcher; **Given** icon là đường dẫn ảnh trên ổ tool (png/svg/ico), **Then** hiện ảnh đó; ảnh không tải được thì dùng icon mặc định theo kiểu công cụ.
6. **Given** công cụ khai báo nền tảng không có Windows (ví dụ chỉ `linux`), **When** chạy launcher trên Windows, **Then** công cụ bị ẩn.
7. **Given** launcher đang mở, **When** file khai báo thay đổi, **Then** launcher áp dụng thay đổi khi mở lại, khi bấm "Làm mới", hoặc chậm nhất sau 5 phút.

---

### User Story 3 - Xem log và dừng công cụ (Priority: P2)

Với công cụ được admin đánh dấu cần log, launcher mở một tab log trong màn "Đang chạy" của launcher, hiện trực tiếp mọi dòng công cụ in ra, có nút "Dừng". Người dùng quay lại bảng công cụ được mà công cụ vẫn chạy. Với công cụ chạy ẩn, người dùng chỉ được báo khi công cụ lỗi.

**Why this priority**: Cần cho công cụ chạy lâu hoặc cần theo dõi; công cụ đơn giản chạy được không cần.

**Independent Test**: Chạy một công cụ có log in ra liên tục: dòng mới hiện ngay; bấm "Dừng" thì công cụ và mọi tiến trình con của nó dừng. Chạy một công cụ ẩn kết thúc với mã lỗi: hiện thông báo lỗi.

**Acceptance Scenarios**:

1. **Given** công cụ khai báo cần log, **When** chạy, **Then** launcher chuyển sang màn "Đang chạy" với một tab log mới cho lần chạy đó, hiện trực tiếp cả đầu ra thường và đầu ra lỗi (đầu ra lỗi có màu khác), tự cuộn xuống dòng mới.
2. **Given** tab log đang mở, **When** bấm "Dừng", **Then** công cụ và các tiến trình con của nó dừng trong vòng 5 giây, tab ghi "Đã dừng".
3. **Given** công cụ kết thúc, **When** nhìn tab log, **Then** tab ghi "Hoàn tất" (mã thoát 0) hoặc "Kết thúc với lỗi (mã X)", giữ nguyên nội dung, có nút "Copy log" và "Đóng" (đóng tab); khi kết thúc với lỗi có thêm "Thử lại" (chạy lại công cụ) và "Copy thông tin gửi admin".
4. **Given** công cụ khai báo chạy ẩn, **When** kết thúc với mã khác 0, **Then** launcher hiện thông báo "<tên công cụ> gặp lỗi" kèm nút "Xem chi tiết" (hiện các dòng cuối đầu ra lỗi), "Thử lại" (chạy lại công cụ) và "Copy thông tin gửi admin".
5. **Given** công cụ chạy ẩn kết thúc bình thường, **When** kết thúc, **Then** không có thông báo nào.
6. **Given** cửa sổ launcher đang ẩn xuống khay hoặc thu nhỏ, **When** công cụ chạy ẩn kết thúc với mã khác 0, **Then** Windows hiện thông báo hệ thống "<tên công cụ> gặp lỗi"; khi người dùng mở launcher (bấm thông báo nếu Windows hỗ trợ, hoặc từ khay), thông báo lỗi của kịch bản 4 hiện ngay.

---

### User Story 4 - Tìm công cụ (Priority: P2)

Khi có nhiều công cụ, người dùng gõ vào ô "Tìm công cụ…" để lọc thẻ theo tên, mô tả hoặc nhóm, gõ có dấu hay không dấu đều được.

**Why this priority**: Hữu ích khi danh sách dài; danh sách ngắn vẫn dùng được không cần tìm.

**Independent Test**: Với 20 công cụ, gõ "resize", "anh" (không dấu) và tên một nhóm: mỗi lần chỉ còn thẻ khớp; xoá ô tìm thì hiện lại tất cả.

**Acceptance Scenarios**:

1. **Given** công cụ "Resize ảnh", **When** gõ "resize" hoặc "anh" hoặc "ẢNH", **Then** thẻ đó hiện trong kết quả.
2. **Given** gõ tên một nhóm, **When** lọc, **Then** hiện mọi công cụ trong nhóm đó.
3. **Given** không có công cụ nào khớp, **When** lọc, **Then** hiện "Không tìm thấy công cụ nào".
4. **Given** đang lọc, **When** xoá nội dung ô tìm, **Then** bảng trở về đầy đủ theo nhóm.

---

### User Story 5 - File khai báo bị lỗi không làm hỏng launcher (Priority: P2)

Admin lưu file khai báo bị lỗi (sai cú pháp, thiếu trường, giá trị sai). Launcher của người dùng vẫn hiện bộ công cụ hợp lệ gần nhất, kèm một dải cảnh báo vàng chỉ ra dòng lỗi để admin sửa.

**Why this priority**: Bảo vệ người dùng khỏi lỗi soạn thảo của admin; không ảnh hưởng luồng chính khi file đúng.

**Independent Test**: Khi launcher đang hiện bộ công cụ hợp lệ, sửa file thành lỗi cú pháp ở dòng 12 rồi bấm "Làm mới": các thẻ cũ vẫn còn và chạy được; dải vàng ghi "Cấu hình công cụ có lỗi (dòng 12)". Sửa lại file đúng: dải vàng biến mất.

**Acceptance Scenarios**:

1. **Given** đã có bộ cấu hình hợp lệ, **When** file mới bị lỗi, **Then** launcher giữ bộ hợp lệ gần nhất và hiện dải vàng "Cấu hình công cụ có lỗi (dòng X)".
2. **Given** launcher mở lần đầu trên máy và file đã lỗi sẵn, **When** không có bộ hợp lệ nào trước đó, **Then** bảng công cụ trống kèm dải vàng và dòng "Chưa có công cụ nào. Hãy báo admin".
3. **Given** ổ tool chưa sẵn sàng (chưa kết nối mạng), **When** mở mục "Công cụ", **Then** vẫn hiện bộ công cụ hợp lệ gần nhất nhưng các thẻ mờ đi, kèm "Ổ công cụ chưa sẵn sàng"; bấm thẻ không chạy.
4. **Given** file khai báo dùng phiên bản định dạng không được hỗ trợ, **When** đọc file, **Then** xử lý như file lỗi, dải vàng ghi rõ "phiên bản cấu hình không được hỗ trợ".
5. **Given** file có trường lạ mà launcher không biết, **When** đọc file, **Then** trường đó bị bỏ qua, phần còn lại vẫn dùng được.

---

### Edge Cases

- Công cụ Python khai báo runtime không có trong danh sách runtime, hoặc runtime không tồn tại trên ổ: thẻ vẫn hiện nhưng bấm vào báo "Thiếu môi trường chạy cho công cụ này. Hãy báo admin".
- File chạy (entry) không tồn tại: báo "Không tìm thấy file của công cụ. Hãy báo admin".
- Đường dẫn entry hoặc icon trỏ ra ngoài ổ tool (có `..` hoặc đường dẫn tuyệt đối): coi là lỗi cấu hình của cả file theo FR-003; giữ bộ hợp lệ gần nhất, dải vàng chỉ dòng lỗi.
- Hai công cụ trùng mã, công cụ thuộc nhóm không tồn tại, kiểu công cụ không hợp lệ: coi là lỗi cấu hình (dòng tương ứng).
- Màu nhấn không hợp lệ: dùng màu mặc định, không coi là lỗi toàn file.
- Ổ tool bị ngắt khi công cụ đang chạy: công cụ có thể lỗi; launcher báo theo User Story 3 (mã thoát khác 0); không treo launcher.
- Người dùng đóng launcher khi công cụ đang chạy: công cụ tiếp tục chạy (không bị giết); các tab log mất theo launcher. Đóng cửa sổ ở chế độ chạy nền không thoát launcher nên tab log vẫn còn. Riêng khi launcher thoát hẳn ("Thoát" ở khay, cập nhật) mà công cụ có log còn chạy, công cụ in thêm ra màn hình có thể bị lỗi; đây là giới hạn đã biết.
- Admin cập nhật công cụ sang thư mục phiên bản mới trong khi có người đang chạy bản cũ: người đang chạy không bị ảnh hưởng; lần bấm sau dùng bản mới.
- Công cụ cần ghi dữ liệu: ghi vào thư mục tạm, Documents hoặc ổ share; ghi vào ổ tool bị từ chối (ổ chỉ đọc) — đây là lỗi của công cụ, launcher chỉ hiện log.
- Tên/mô tả công cụ rất dài: thẻ cắt bớt có dấu "…", tooltip hiện đầy đủ.
- Ảnh icon tải chậm: không chặn hiển thị thẻ; hiện icon mặc định cho tới khi ảnh tải xong. Ảnh lớn hơn 512 KB hoặc không phải png/svg/ico: dùng icon mặc định.
- Công cụ in ra rất nhiều dòng: mỗi tab log giữ tối đa 10.000 dòng gần nhất, không làm treo launcher.
- File khai báo bị đọc đúng lúc admin đang lưu dở: xử lý như file lỗi; lần đọc sau sẽ đúng.

## Requirements *(mandatory)*

### Functional Requirements

**Đọc file khai báo**

- **FR-001**: Launcher MUST đọc file khai báo `launcher.toml` ở gốc ổ tool theo định dạng phiên bản 1 (`docs/design.md` 5.3).
- **FR-002**: Launcher MUST đọc lại file khi mở launcher, khi người dùng bấm "Làm mới", và mỗi 5 phút khi đang chạy.
- **FR-003**: Launcher MUST kiểm tra file và từ chối toàn bộ file khi có lỗi cú pháp, sai phiên bản định dạng, hoặc lỗi tham chiếu (trùng mã, nhóm không tồn tại, kiểu không hợp lệ, công cụ Python không có runtime, đường dẫn ra ngoài ổ tool); lỗi MUST có số dòng.
- **FR-004**: Khi file lỗi, launcher MUST giữ và dùng bộ cấu hình hợp lệ gần nhất (kể cả qua các lần mở lại launcher) và hiện dải vàng "Cấu hình công cụ có lỗi (dòng X)" kèm "Làm mới" (đọc lại) và "Copy thông tin gửi admin" (gồm các dòng lỗi).
- **FR-005**: Launcher MUST bỏ qua trường không biết, và dùng giá trị mặc định cho trường tuỳ chọn bị thiếu hoặc màu nhấn không hợp lệ.
- **FR-006**: Quy tắc kiểm tra MUST giống hệt quy tắc của lệnh kiểm tra phía admin (`specs/001-polym-gateway-server` FR-044), để file admin đã kiểm là file launcher chấp nhận.

**Giao diện theo khai báo**

- **FR-010**: Launcher MUST áp dụng tiêu đề, màu nhấn, thông báo (rỗng thì ẩn) và danh sách công cụ ghim ở Trang chủ theo file khai báo.
- **FR-011**: Launcher MUST hiện hoặc ẩn các mục gửi file, đổi tên máy, duyệt tài khoản theo cờ tính năng. Ở 005 chỉ có mục duyệt tài khoản; cờ gửi file và đổi tên máy được đọc sẵn và áp dụng khi các mục này có (006, 007).
- **FR-012**: Mục "Công cụ" MUST hiện thẻ theo nhóm, nhóm và thẻ sắp theo thứ tự khai báo (không khai báo thì sau cùng, theo tên); công cụ không thuộc nhóm nào nằm trong nhóm "Khác" ở cuối; mỗi thẻ có icon, tên, mô tả trong tooltip.
- **FR-013**: Icon dạng `lucide:<tên>` MUST dùng bộ icon có sẵn trong launcher; còn lại là đường dẫn ảnh (png, svg, ico) tương đối trên ổ tool; ảnh lỗi hoặc tên icon không có MUST thay bằng icon mặc định theo kiểu công cụ.
- **FR-014**: Công cụ có danh sách nền tảng không chứa hệ điều hành hiện tại MUST bị ẩn; không khai báo nền tảng nghĩa là mọi nền tảng.
- **FR-015**: Khi ổ tool chưa sẵn sàng, thẻ MUST hiện mờ, không chạy được, kèm thông báo "Ổ công cụ chưa sẵn sàng".

**Tìm kiếm**

- **FR-020**: Mục "Công cụ" MUST có ô "Tìm công cụ…" lọc tức thì theo tên, mô tả, tên nhóm; không phân biệt hoa thường và dấu tiếng Việt.
- **FR-021**: Không có kết quả MUST hiện "Không tìm thấy công cụ nào"; xoá ô tìm trả về bảng đầy đủ.

**Chạy công cụ**

- **FR-030**: Công cụ Python MUST chạy bằng runtime khai báo trên ổ tool, không dùng Python cài trên máy; MUST tắt việc ghi file bộ nhớ đệm và bỏ qua thư viện riêng của người dùng trên máy.
- **FR-031**: Công cụ chương trình (exe) MUST chạy trực tiếp từ ổ tool.
- **FR-032**: Công cụ file lệnh (bat) MUST chạy qua trình thông dịch lệnh của Windows, thư mục làm việc trên ổ chữ cái.
- **FR-033**: Mọi công cụ MUST chạy với thư mục làm việc là thư mục của công cụ trên ổ tool (dạng ổ chữ cái), nhận đúng tham số khai báo theo thứ tự, và nhận thông tin môi trường: đường dẫn ổ share và email người dùng hiện tại.
- **FR-034**: Công cụ MUST chạy với quyền người dùng thường, không bao giờ nâng quyền.
- **FR-035**: Thẻ MUST hiện biểu tượng đang chạy trong khi công cụ (bất kỳ lần chạy nào của nó) còn chạy; bấm lại thẻ khi đang chạy MUST hỏi xác nhận trước khi chạy thêm.
- **FR-036**: Đóng launcher MUST NOT dừng công cụ đang chạy.
- **FR-037**: Thiếu runtime, thiếu file chạy, hoặc không khởi động được MUST hiện thông báo tiếng Việt cụ thể, kèm "Thử lại" và "Copy thông tin gửi admin".

**Log**

- **FR-040**: Công cụ khai báo cần log MUST có một tab log riêng cho mỗi lần chạy trong màn "Đang chạy" bên trong cửa sổ launcher (không mở cửa sổ hệ điều hành mới), hiện trực tiếp đầu ra thường và đầu ra lỗi (phân biệt màu), tự cuộn, giữ tối đa 10.000 dòng gần nhất.
- **FR-041**: Tab log MUST có nút "Dừng" dừng công cụ cùng mọi tiến trình con trong vòng 5 giây; khi kết thúc hiện trạng thái và mã thoát, có "Copy log" và "Đóng"; kết thúc với lỗi thì MUST có thêm "Thử lại" và "Copy thông tin gửi admin" (hiến chương VIII).
- **FR-042**: Công cụ chạy ẩn MUST chỉ báo khi kết thúc với mã khác 0: thông báo kèm "Xem chi tiết" (các dòng cuối đầu ra lỗi), "Thử lại" và "Copy thông tin gửi admin". Khi cửa sổ launcher đang ẩn hoặc thu nhỏ, launcher MUST hiện thêm thông báo hệ thống "<tên công cụ> gặp lỗi", và lỗi MUST hiện ngay khi cửa sổ được mở lại (từ khay hoặc từ thông báo). Bấm vào thông báo hệ thống SHOULD mở launcher tới thông báo lỗi (phụ thuộc khả năng của Windows, kiểm trong E2E).
- **FR-043**: Log của launcher MUST ghi mỗi lần chạy: mã công cụ, thời điểm bắt đầu/kết thúc, mã thoát, có bị người dùng dừng hay không.

**Fedora**

- **FR-050**: Trên Fedora, launcher MUST NOT đọc file khai báo hay chạy công cụ, và MUST ẩn mục "Công cụ", công cụ ghim và thông báo ở Trang chủ, kèm ghi chú chưa hỗ trợ. Ẩn có chủ đích theo hiến chương IX, giống `specs/004-network-drives` FR-040. Trường dành cho Linux trong file khai báo (file chạy Linux, runtime Linux, nền tảng `linux`) vẫn được kiểm tra theo FR-006 nhưng chưa dùng.

### Key Entities

- **Cấu hình launcher**: phiên bản định dạng, giao diện (tiêu đề, màu nhấn, thông báo, công cụ ghim), cờ tính năng, danh sách runtime, nhóm, công cụ; trạng thái hợp lệ, dòng lỗi, thời điểm đọc.
- **Bộ cấu hình hợp lệ gần nhất**: bản sao cấu hình hợp lệ cuối cùng, lưu cục bộ để dùng khi file lỗi hoặc ổ chưa sẵn sàng.
- **Nhóm**: mã, tên, thứ tự.
- **Công cụ**: mã, tên, mô tả, nhóm, thứ tự, icon, kiểu (python/exe/bat), runtime, file chạy (và file chạy Linux), tham số, cần log hay không, nền tảng.
- **Runtime**: tên, đường dẫn trên ổ tool (và biến thể Linux).
- **Lần chạy**: công cụ, thời điểm, trạng thái (đang chạy / hoàn tất / lỗi / đã dừng), mã thoát, đầu ra (khi có tab log).

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng chạy được bất kỳ công cụ nào bằng một cú bấm, trên máy chưa cài Python hay phần mềm nào khác ngoài launcher.
- **SC-002**: Thay đổi của admin trong file khai báo hiện trên 100% launcher đang mở trong vòng 5 phút, không cần cài lại.
- **SC-003**: Với file khai báo lỗi, 100% launcher vẫn hiện và chạy được bộ công cụ hợp lệ gần nhất (kiểm bằng bộ test với các loại lỗi đã liệt kê).
- **SC-004**: Ô tìm kiếm trả kết quả tức thì (người dùng không cảm thấy chờ) với ít nhất 200 công cụ.
- **SC-005**: Công cụ Python mẫu (import vài thư viện phổ biến) bắt đầu hiện cửa sổ/đầu ra trong dưới 5 giây qua kết nối trực tiếp và dưới 15 giây qua relay (đo S5 trong E2E của 005; không đạt thì ghi vào `docs/spikes.md` và mở feature sau, không chặn 005).
- **SC-006**: Bấm "Dừng" kết thúc công cụ và mọi tiến trình con trong dưới 5 giây ở 100% lần thử.
- **SC-007**: 90% người dùng thử nghiệm tìm và chạy được một công cụ được yêu cầu trong dưới 30 giây ở lần đầu dùng.

## Assumptions

- Ổ tool được gắn sẵn và chỉ đọc theo `specs/004-network-drives`; feature này phụ thuộc feature đó.
- Ngoài phạm vi: bảng công cụ và chạy công cụ trên Fedora; làm ở feature sau cùng ổ mạng Fedora.
- Ngoài phạm vi: giới hạn công cụ theo nhóm người dùng hay email. Mọi người dùng thấy cùng danh sách (chỉ lọc theo nền tảng), vì ổ tool dùng chung một credential Samba.
- Spike S5 (tốc độ Python từ ổ mạng qua relay so với kết nối trực tiếp) được đo trong E2E của 005; 005 chạy công cụ thẳng từ ổ, không chép về máy.
- Admin là người tin cậy (D14); launcher kiểm tra file để tránh lỗi soạn thảo, không nhằm chống admin cố ý gây hại. Kiểm tra đường dẫn không ra ngoài ổ tool vẫn được áp dụng.
- Runtime Python embeddable đặt sẵn trên ổ tool (ví dụ `_runtime/python-3.12/`), đã cấu hình để thấy thư viện vendor; admin biên dịch sẵn file bytecode trên server sau mỗi lần cập nhật (design 3.8).
- Cập nhật công cụ bằng thư mục phiên bản mới và sửa file khai báo; không ghi đè file đang được chạy.
- Công cụ tự ghi dữ liệu ra thư mục tạm, Documents hoặc ổ share; ổ tool là chỉ đọc.
- Bộ icon có sẵn là bộ Lucide đóng gói trong launcher; tên không có trong bộ thì dùng icon mặc định.
- Tìm kiếm chỉ trong danh sách công cụ đang hiện (đã lọc theo nền tảng).
- Thời gian 5 phút đọc lại, 10.000 dòng log và 5 giây dừng là mặc định hợp lý cho vài chục người dùng.
