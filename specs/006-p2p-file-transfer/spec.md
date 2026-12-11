# Feature Specification: Gửi file trực tiếp giữa các máy

**Feature Branch**: `006-p2p-file-transfer`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Người dùng chọn một máy đang online trong danh bạ và gửi nhiều file. Người nhận thấy popup Chấp nhận/Từ chối (60 giây). File truyền trực tiếp qua IP NetBird, có tiến trình, resume, kiểm sha256. Receiver chỉ nghe trên IP NetBird khi đang bật Nhận file, và chỉ nhận từ dải NetBird. Người nhận offline thì có thể gửi vào hộp thư trên ổ share, và người nhận được báo khi mở launcher. Có lịch sử gửi/nhận."

Tài liệu tham chiếu: `docs/design.md` (mục 3.9, 5.1, 5.2), `specs/001-polym-gateway-server/spec.md` (User Story 6), `specs/004-network-drives/spec.md`, `.specify/memory/constitution.md`.

## Clarifications

### Session 2026-12-11

- Q: Ai tạo quy tắc tường lửa Windows cho cổng nhận 47800? → A: Không cần tạo. NetBird client (0.85, kiểm trên máy dev) tự tạo quy tắc `Netbird` cho phép mọi kết nối vào IP NetBird của máy, mọi hồ sơ mạng. Không làm `polym-helper.exe`, không UAC (đổi từ câu trả lời ban đầu "helper `firewall-p2p`" sau khi kiểm máy thật, trong lúc plan).
- Q: Trên Fedora, 006 làm những phần nào? → A: Không làm; Fedora ẩn cả mục "Gửi file" ở bản này (như 004/005), làm ở feature sau cùng ổ mạng Fedora.
- Q: "Nhận file" mặc định bật hay tắt? → A: Tắt. Lần đầu vào mục "Gửi file" có thẻ mời bật kèm nút "Bật"; bấm là bật ngay (FR-010a).
- Q: Hộp thư thuộc về người dùng hay từng máy? → A: Người dùng: `_inbox\<mã user NetBird>\`; gateway thêm danh sách user đã duyệt (trừ service user); máy nào của người nhận "Lưu về máy" trước thì hộp thư trống ở mọi máy.
- Q: Launcher thoát hẳn giữa chừng thì lần mở sau "Gửi tiếp" được không? → A: Được, trong 24 giờ; cả hai bên lưu trạng thái lần truyền xuống đĩa, người nhận chấp nhận lại rồi truyền tiếp từ phần đã nhận.

## User Scenarios & Testing *(mandatory)*

Người gửi và người nhận là nhân viên không rành máy tính, cùng ở trong mạng công ty (VPN). Tính năng hiện trong mục "Gửi file" khi admin bật nó trong file cấu hình launcher.

### User Story 1 - Gửi file cho người đang online (Priority: P1)

An mở mục "Gửi file", thấy danh bạ những máy đang online (tên, chữ cái đầu làm ảnh đại diện, chấm xanh nếu máy đó đang bật "Nhận file"). An chọn Bình, kéo-thả ba file vào vùng gửi và bấm "Gửi". Máy Bình hiện popup "An muốn gửi bạn 3 file (120 MB)" với danh sách tên file, nút "Chấp nhận" / "Từ chối" và đếm ngược 60 giây. Bình bấm "Chấp nhận"; file đi thẳng từ máy An sang máy Bình, cả hai thấy thanh tiến trình. Xong, Bình nhận thông báo và file nằm trong thư mục `Downloads\Polym\An\`.

**Why this priority**: Đây là giá trị cốt lõi: chuyển file nhanh giữa hai người mà không cần USB, email hay ổ chung.

**Independent Test**: Hai máy trong VPN cùng bật "Nhận file". Gửi 3 file (tổng hơn 100 MB) từ máy A, chấp nhận trên máy B: file tới đủ, đúng nội dung (kiểm tra mã băm), đúng thư mục; cả hai bên thấy tiến trình và trạng thái hoàn tất.

**Acceptance Scenarios**:

1. **Given** An mở mục "Gửi file", **When** danh bạ hiện, **Then** gồm các máy đang online trong mạng (không có máy của chính An), mỗi máy có tên hiển thị, tên người dùng, chữ cái đầu, và chấm xanh nếu đang bật "Nhận file".
2. **Given** An chọn Bình (đang nhận) và thêm 3 file bằng kéo-thả hoặc nút "Chọn file", **When** bấm "Gửi", **Then** máy Bình hiện popup với tên người gửi, số file, tổng dung lượng, danh sách tên file, nút "Chấp nhận" / "Từ chối" và đếm ngược 60 giây; máy An hiện "Đang chờ Bình chấp nhận…".
3. **Given** Bình bấm "Chấp nhận", **When** truyền, **Then** file đi trực tiếp giữa hai máy qua mạng công ty; cả hai bên thấy tiến trình theo từng file và tổng, kèm tốc độ và thời gian còn lại.
4. **Given** truyền xong, **When** mọi file được kiểm tra nội dung khớp, **Then** file nằm trong `Downloads\Polym\<tên người gửi>\`, Bình nhận thông báo hệ thống "Đã nhận 3 file từ An" và thẻ lần nhận trong launcher có nút "Mở thư mục", An thấy "Đã gửi xong".
5. **Given** Bình bấm "Từ chối" hoặc không bấm gì trong 60 giây, **When** popup đóng, **Then** An thấy "Bình đã từ chối" hoặc "Bình không phản hồi", không có dữ liệu nào được gửi.
6. **Given** tên file trùng với file đã có trong thư mục nhận, **When** lưu, **Then** file mới được đặt tên kèm số thứ tự (ví dụ `bao-cao (1).xlsx`), không ghi đè file cũ.

---

### User Story 2 - Truyền tiếp sau khi bị ngắt (Priority: P1)

Đang gửi file lớn thì mạng chập chờn hoặc máy nhận ngủ một lúc. Khi kết nối trở lại, việc gửi tự tiếp tục từ chỗ đã dừng, không gửi lại từ đầu. Nếu nội dung nhận được không khớp, người nhận không bao giờ thấy file hỏng.

**Why this priority**: File thiết kế thường lớn; truyền lại từ đầu mỗi lần ngắt là không chấp nhận được, và file hỏng âm thầm còn tệ hơn.

**Independent Test**: Gửi một file 2 GB, ngắt mạng của máy nhận ở khoảng 50% trong 30 giây rồi bật lại: việc gửi tự tiếp tục từ khoảng 50% và hoàn tất; mã băm khớp. Làm hỏng dữ liệu nhận giữa chừng (test): file bị loại và báo lỗi.

**Acceptance Scenarios**:

1. **Given** đang truyền, **When** kết nối bị ngắt dưới 5 phút rồi trở lại, **Then** việc gửi tự tiếp tục từ phần đã nhận, tiến trình không quay về 0.
2. **Given** kết nối ngắt quá 5 phút, **When** hết thời gian chờ, **Then** cả hai bên thấy "Gửi bị gián đoạn" và người gửi có nút "Gửi tiếp"; bấm "Gửi tiếp" thì tiếp tục từ phần đã nhận nếu người nhận vẫn còn giữ phần đó (cần người nhận chấp nhận lại).
3. **Given** một file nhận xong nhưng nội dung không khớp mã băm người gửi khai báo, **When** kiểm tra, **Then** file đó bị loại (không xuất hiện trong thư mục nhận), cả hai bên thấy "File <tên> bị lỗi khi truyền", và người gửi có nút "Gửi lại file này".
4. **Given** file đang nhận dở, **When** người nhận mở thư mục nhận, **Then** không thấy file dở (chỉ file đã hoàn tất và đã kiểm tra mới xuất hiện).
5. **Given** người gửi bấm "Huỷ" giữa chừng, **When** huỷ, **Then** việc truyền dừng, người nhận thấy "An đã huỷ", phần dở bị xoá.

---

### User Story 3 - Gửi vào hộp thư khi người nhận offline (Priority: P2)

Bình không online hoặc không bật "Nhận file". An vẫn chọn được Bình từ danh sách người dùng và chọn "Gửi vào hộp thư". File được chép vào hộp thư của Bình trên ổ share. Lần sau Bình mở launcher, Bình thấy "Bạn có 3 file từ An" và bấm "Lưu về máy".

**Why this priority**: Bổ sung cho trường hợp không gặp nhau online; luồng chính vẫn là gửi trực tiếp.

**Independent Test**: Máy B tắt launcher. Từ máy A gửi 2 file vào hộp thư của B. Mở launcher trên B: thấy thông báo có 2 file; bấm "Lưu về máy": file nằm trong `Downloads\Polym\<A>\`, nội dung khớp, và hộp thư trống.

**Acceptance Scenarios**:

1. **Given** Bình không online hoặc không bật "Nhận file", **When** An chọn Bình, **Then** nút gửi đổi thành "Gửi vào hộp thư" kèm lời nhắc "Bình sẽ nhận khi mở launcher. File trong hộp thư nằm trên ổ chung và tự xoá sau 30 ngày".
2. **Given** An gửi vào hộp thư, **When** chép xong, **Then** file và thông tin đi kèm (người gửi, thời điểm, mã băm) nằm trong hộp thư của Bình trên ổ share; An thấy "Đã gửi vào hộp thư của Bình".
3. **Given** hộp thư của Bình có file, **When** Bình mở launcher (đã kết nối), **Then** Bình thấy thông báo "Bạn có N file" (theo từng người gửi) ở Trang chủ và một thông báo hệ thống.
4. **Given** Bình bấm "Lưu về máy", **When** chép về, **Then** file được kiểm tra nội dung, lưu vào `Downloads\Polym\<người gửi>\`, rồi xoá khỏi hộp thư; file không khớp mã băm bị giữ lại trong hộp thư và báo lỗi.
5. **Given** Bình bấm "Bỏ qua", **When** đóng thông báo, **Then** file vẫn ở hộp thư; lần mở sau vẫn báo.

---

### User Story 4 - Bật/tắt nhận file (Priority: P2)

Người dùng bật hoặc tắt "Nhận file" ở đầu mục "Gửi file" hoặc ở Trang chủ (launcher không có màn Cài đặt riêng). Khi bật, máy xuất hiện với chấm xanh trong danh bạ của người khác và biểu tượng khay đổi sang dạng "đang nhận". Khi tắt, máy không nhận bất kỳ kết nối gửi file nào.

**Why this priority**: Bảo vệ người không muốn bị làm phiền và giảm bề mặt tấn công. Mặc định tắt; launcher mời bật một lần ở mục "Gửi file".

**Independent Test**: Tắt "Nhận file" trên máy B: máy A thấy B không có chấm xanh; thử kết nối gửi file tới B bị từ chối ở mức mạng. Bật lại: B có chấm xanh trong vòng 1 phút và nhận được file.

**Acceptance Scenarios**:

1. **Given** "Nhận file" bật, **When** launcher chạy, **Then** máy chỉ chờ nhận file trên địa chỉ mạng công ty của nó, biểu tượng khay ở dạng "đang nhận", và báo trạng thái "đang nhận" cho danh bạ định kỳ.
2. **Given** "Nhận file" tắt, **When** có máy khác thử gửi, **Then** máy không phản hồi kết nối nào; người gửi thấy người này không nhận file trực tiếp và được gợi ý gửi vào hộp thư.
3. **Given** một kết nối gửi file tới từ địa chỉ ngoài dải mạng công ty, **When** tới máy nhận, **Then** bị từ chối ngay, không hiện popup.
4. **Given** người dùng đổi thư mục lưu file nhận ở đầu mục "Gửi file", **When** nhận file, **Then** file nằm trong `<thư mục đã chọn>\<tên người gửi>\`.
5. **Given** launcher đóng, **When** người khác xem danh bạ sau tối đa 90 giây, **Then** máy này không còn chấm xanh.

---

### User Story 5 - Lịch sử gửi và nhận (Priority: P3)

Người dùng xem tab "Lịch sử" bên dưới vùng gửi: các lần gửi và nhận gần đây với người, file, dung lượng, thời điểm, trạng thái; từ một lần nhận có thể mở thư mục chứa file.

**Why this priority**: Tiện tra cứu; không ảnh hưởng việc gửi/nhận.

**Independent Test**: Sau vài lần gửi, nhận, từ chối, lỗi: tab Lịch sử liệt kê đúng từng lần với trạng thái đúng; "Mở thư mục" mở đúng chỗ.

**Acceptance Scenarios**:

1. **Given** đã có các lần gửi/nhận, **When** mở tab "Lịch sử", **Then** thấy danh sách mới nhất trước, mỗi mục có chiều (gửi/nhận), người kia, số file và tên file, tổng dung lượng, thời điểm, trạng thái (hoàn tất / bị từ chối / không phản hồi / gián đoạn / lỗi / đã huỷ / qua hộp thư).
2. **Given** một lần nhận hoàn tất, **When** bấm "Mở thư mục", **Then** Explorer mở thư mục chứa file đó; nếu file đã bị xoá thì báo "File không còn ở vị trí cũ".
3. **Given** lịch sử nhiều hơn giới hạn lưu, **When** thêm mục mới, **Then** mục cũ nhất bị bỏ.

---

### Edge Cases

- Người gửi khai báo tên/email giả trong lời mời gửi: máy nhận hiện danh tính xác định từ địa chỉ mạng của người gửi qua danh bạ; nếu không xác định được, từ chối.
- Tên file chứa đường dẫn (`..\`, `C:\`, `/`) hoặc ký tự không hợp lệ trên Windows: được làm sạch thành tên file đơn thuần; không thể ghi ra ngoài thư mục nhận.
- Máy nhận không đủ dung lượng: từ chối trước khi truyền, người gửi thấy "Máy của Bình không đủ chỗ trống".
- Hai lời mời gửi tới cùng lúc: mỗi lời mời có popup và đếm ngược riêng.
- Người nhận đang ở màn khoá hoặc cửa sổ launcher thu nhỏ: popup vẫn hiện (thông báo hệ thống + cửa sổ nhỏ trên cùng); hết 60 giây thì tự từ chối.
- Gửi thư mục: chưa hỗ trợ; kéo thả thư mục hiện "Hãy nén thư mục thành file .zip rồi gửi".
- File 0 byte: gửi được.
- File đang bị chương trình khác khoá ghi hoặc thay đổi trong lúc gửi: báo lỗi cho file đó, các file khác vẫn gửi.
- Máy gửi ngủ giữa chừng: xử lý như ngắt kết nối (User Story 2).
- Launcher bên gửi hoặc bên nhận thoát hẳn giữa chừng: lần truyền thành "gián đoạn"; mở lại trong 24 giờ thì "Gửi tiếp" được (FR-023a).
- Người nhận đổi tên peer giữa chừng: không ảnh hưởng lần truyền đang chạy.
- Hộp thư của người nhận chưa tồn tại: được tạo khi gửi lần đầu.
- Ổ share chưa sẵn sàng: "Gửi vào hộp thư" bị vô hiệu kèm lý do.
- File trong hộp thư bị xoá bởi lịch dọn hộp thư (mặc định 30 ngày) trước khi người nhận lấy: thông báo không còn tính file đó.
- Người nhận tắt "Nhận file" khi đang nhận: lần truyền đang chạy vẫn hoàn tất; không nhận lời mời mới.

## Requirements *(mandatory)*

### Functional Requirements

**Danh bạ**

- **FR-001**: Mục "Gửi file" MUST hiện danh bạ máy đang online lấy từ gateway: tên hiển thị, tên người dùng, chữ cái đầu, chấm xanh khi đang nhận; không gồm máy của chính người dùng; làm mới mỗi 30 giây và khi bấm "Làm mới".
- **FR-002**: Mục "Gửi file" MUST hiện hoặc ẩn theo cờ tính năng gửi file trong file cấu hình launcher. Trên Fedora mục này MUST bị ẩn có chủ đích (không nghe cổng nhận, không báo "đang nhận"), bất kể cờ.
- **FR-003**: Người gửi MUST chọn được người nhận không online từ danh sách người dùng để gửi vào hộp thư. Gateway MUST cung cấp danh sách này qua private API: mọi user đã duyệt, không bị khoá, không phải service user, trừ chính người gọi; mỗi mục có mã user NetBird, tên, email.

**Nhận file**

- **FR-010**: Khi "Nhận file" bật, launcher MUST chờ nhận chỉ trên địa chỉ mạng công ty của máy, và MUST từ chối mọi kết nối có địa chỉ nguồn ngoài dải mạng công ty.
- **FR-010a**: Bật "Nhận file" MUST NOT cần quyền admin hay UAC. Launcher dựa vào quy tắc tường lửa NetBird tự tạo cho IP NetBird. Không mở được cổng nhận (cổng bận, chưa có IP NetBird) thì "Nhận file" vẫn tắt, kèm câu giải thích và "Thử lại".
- **FR-011**: Khi "Nhận file" tắt hoặc launcher đóng, máy MUST NOT nhận kết nối gửi file nào.
- **FR-012**: Khi "Nhận file" bật, launcher MUST báo trạng thái "đang nhận" cho gateway mỗi 30 giây, và biểu tượng khay hệ thống MUST đổi sang dạng "đang nhận" (icon và tooltip riêng) chỉ khi đang bật.
- **FR-012a**: "Nhận file" MUST mặc định tắt. Khi còn tắt và người dùng chưa đóng lời mời, mục "Gửi file" MUST hiện thẻ "Bật nhận file để đồng nghiệp gửi trực tiếp cho bạn" với nút "Bật" (dẫn tới FR-010a) và nút đóng; đã đóng thì không hiện lại, vẫn bật được bằng công tắc "Nhận file" ở đầu mục "Gửi file" và ở Trang chủ.
- **FR-013**: Máy nhận MUST xác định người gửi từ địa chỉ mạng nguồn qua danh bạ và hiện danh tính đó trong popup; không xác định được thì từ chối.
- **FR-014**: Mỗi lời mời gửi MUST hiện popup với người gửi, số file, tổng dung lượng, danh sách tên file, "Chấp nhận" / "Từ chối" và đếm ngược 60 giây; hết giờ coi như từ chối.
- **FR-015**: Máy nhận MUST kiểm tra dung lượng trống trước khi chấp nhận và từ chối kèm lý do nếu thiếu.
- **FR-016**: Máy nhận MUST làm sạch tên file thành tên đơn thuần hợp lệ, không cho ghi ra ngoài thư mục nhận, và đặt tên kèm số thứ tự khi trùng.
- **FR-017**: File MUST chỉ xuất hiện trong thư mục nhận sau khi nhận đủ và mã băm SHA-256 khớp giá trị người gửi khai báo; file không khớp MUST bị loại và báo lỗi cho cả hai bên.
- **FR-018**: Thư mục nhận mặc định là `Downloads\Polym\<tên người gửi>\`, đổi được ở đầu mục "Gửi file".
- **FR-019**: Nhận xong MUST có thông báo hệ thống "Đã nhận N file từ <người gửi>", và thẻ lần nhận trong launcher MUST có "Mở thư mục". Thông báo hệ thống trên Windows không có nút bấm (research R10).

**Gửi và truyền**

- **FR-020**: Người gửi MUST thêm được nhiều file bằng kéo-thả hoặc hộp chọn file; thư mục bị từ chối kèm hướng dẫn nén.
- **FR-021**: File MUST truyền trực tiếp giữa hai máy qua mạng công ty, không đi qua máy chủ.
- **FR-022**: Cả hai bên MUST thấy tiến trình theo từng file và tổng, tốc độ, thời gian còn lại; người gửi có "Huỷ".
- **FR-023**: Khi kết nối bị ngắt, việc truyền MUST tự tiếp tục từ phần đã nhận khi kết nối trở lại trong vòng 5 phút; quá 5 phút thì báo gián đoạn và cho "Gửi tiếp" (tiếp tục từ phần đã nhận nếu người nhận vẫn giữ và chấp nhận lại).
- **FR-023a**: Trạng thái lần truyền chưa xong (danh sách file, mã băm, số byte đã nhận) MUST được lưu xuống đĩa ở cả hai bên. Launcher bên nào thoát hẳn giữa chừng thì lần truyền thành "gián đoạn"; mở lại trong 24 giờ, người gửi có "Gửi tiếp" và việc truyền tiếp tục từ phần đã nhận sau khi người nhận chấp nhận lại.
- **FR-024**: Phần dở MUST bị xoá khi bị huỷ, bị từ chối lại, hoặc sau 24 giờ không được tiếp tục.
- **FR-025**: Lỗi của một file MUST NOT làm hỏng các file khác trong cùng lần gửi.

**Hộp thư**

- **FR-030**: Khi người nhận không online hoặc không nhận, người gửi MUST có "Gửi vào hộp thư", kèm lời nhắc hộp thư nằm trên ổ chung và tự xoá sau 30 ngày.
- **FR-031**: Gửi vào hộp thư MUST chép file vào `_inbox\<mã user NetBird của người nhận>\` trên ổ share (hộp thư theo người dùng, không theo máy) kèm thông tin người gửi, thời điểm, tên và mã băm từng file.
- **FR-032**: Khi mở launcher (đã kết nối), launcher MUST quét hộp thư của người dùng và báo "Bạn có N file" theo người gửi, ở Trang chủ và bằng thông báo hệ thống.
- **FR-033**: "Lưu về máy" MUST chép file về thư mục nhận, kiểm tra mã băm, rồi xoá khỏi hộp thư; file không khớp giữ lại và báo lỗi. "Bỏ qua" giữ nguyên.

**Lịch sử và chung**

- **FR-040**: Launcher MUST lưu lịch sử gửi/nhận trên máy (chiều, người kia, tên file, dung lượng, thời điểm, trạng thái, nơi lưu), tối đa 500 mục hoặc 90 ngày, và hiện trong tab "Lịch sử" mới nhất trước, có "Mở thư mục".
- **FR-041**: Mọi lỗi MUST có câu giải thích tiếng Việt, "Thử lại" khi phù hợp, và "Copy thông tin gửi admin" (không chứa nội dung file).
- **FR-042**: Log MUST ghi mỗi lần gửi/nhận (người kia, số file, dung lượng, kết quả, mã lỗi), không ghi nội dung file.

### Key Entities

- **Mục danh bạ**: máy (tên hiển thị, địa chỉ mạng công ty), người dùng (tên, email), đang nhận hay không, lần báo gần nhất.
- **Lời mời gửi**: người gửi (xác định theo địa chỉ mạng), danh sách file (tên, dung lượng, mã băm), thời điểm, hạn 60 giây, kết quả.
- **Lần truyền**: lời mời đã chấp nhận, tiến trình từng file (đã nhận bao nhiêu), trạng thái, thời điểm tiếp tục gần nhất; lưu trên đĩa ở cả hai bên tới khi xong hoặc quá 24 giờ.
- **Mục hộp thư**: người nhận (mã user NetBird), người gửi, thời điểm, danh sách file kèm mã băm.
- **Mục lịch sử**: chiều, người kia, file, dung lượng, thời điểm, trạng thái, nơi lưu.
- **Cài đặt nhận**: bật/tắt nhận file, thư mục lưu, đã đóng lời mời bật hay chưa.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng gửi được nhiều file cho đồng nghiệp đang online trong dưới 30 giây thao tác (chọn người, thêm file, gửi), không cần USB, email hay ổ chung.
- **SC-002**: Khi hai máy kết nối trực tiếp, tốc độ truyền đạt ít nhất 80% tốc độ chép cùng file qua ổ share trên cùng đường mạng.
- **SC-003**: 100% lần truyền bị ngắt dưới 5 phút tự tiếp tục mà không gửi lại phần đã nhận (kiểm bằng test ngắt mạng).
- **SC-004**: 0 file hỏng hoặc dở xuất hiện trong thư mục nhận (kiểm bằng test làm hỏng dữ liệu và ngắt giữa chừng).
- **SC-005**: 100% kết nối gửi file từ ngoài dải mạng công ty, hoặc tới máy đang tắt "Nhận file", bị từ chối (kiểm bằng test).
- **SC-006**: 0 trường hợp tên file độc hại ghi được ra ngoài thư mục nhận (kiểm bằng bộ test đường dẫn).
- **SC-007**: Người nhận offline thấy thông báo file trong hộp thư trong vòng 10 giây sau khi mở launcher và đã kết nối.

## Assumptions

- Danh bạ và trạng thái "đang nhận" do gateway cung cấp (`specs/001-polym-gateway-server` User Story 6); máy online quá 90 giây không báo thì coi là không nhận.
- Danh sách người dùng để gửi vào hộp thư lấy từ endpoint private mới của gateway (FR-003); feature này đổi cả gateway.
- Người có nhiều máy: hộp thư dùng chung; hai máy cùng "Lưu về máy" một lúc thì máy chép xong trước xoá file, máy kia bỏ qua file đã mất mà không báo lỗi.
- NetBird client trên Windows tự tạo quy tắc tường lửa `Netbird` (inbound, mọi giao thức, LocalIP = IP NetBird, mọi hồ sơ). Chỉ peer trong VPN tới được IP đó, và ACL của NetBird vẫn áp dụng: policy phải cho máy user tới máy user ở TCP 47800 (policy mặc định "All" đã cho).
- Dải mạng công ty mặc định `100.64.0.0/10`, đọc từ trạng thái NetBird nếu có; cổng nhận cố định theo design (47800).
- Mô hình D10/D14: hộp thư nằm trên ổ share dùng một tài khoản chung, nên người khác có quyền truy cập ổ share về mặt kỹ thuật xem được file trong hộp thư. Đây là rủi ro chấp nhận có chủ đích; người gửi được nhắc trước khi gửi.
- File trong hộp thư chịu lịch dọn ổ share riêng của `_inbox` (mặc định 30 ngày, cấu hình được, `specs/001-polym-gateway-server` FR-055). Launcher không đọc được giá trị cấu hình nên lời nhắc ghi mặc định.
- Không hỗ trợ gửi thư mục ở phiên bản này; người dùng nén thành .zip.
- Không giới hạn dung lượng file; chỉ giới hạn bởi dung lượng trống của máy nhận (hoặc ổ share với hộp thư).
- Truyền trực tiếp có thể đi qua relay của NetBird khi hai máy không kết nối thẳng được; SC-002 áp dụng cho kết nối trực tiếp.
- Fedora: chưa hỗ trợ ở bản này; mục "Gửi file" bị ẩn (hiến chương IX). Máy Fedora không bao giờ có chấm xanh trong danh bạ.
