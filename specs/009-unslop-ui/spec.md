# Feature Specification: Dọn giao diện launcher bằng unslop-anything

**Feature Branch**: `009-unslop-ui`

**Created**: 2026-12-15

**Status**: Draft

**Input**: User description: "Unslop UI của launcher (launcher/src, Tauri 2 + Svelte 5, Windows desktop, tiếng Việt) bằng skill unslop-anything: chạy review (detector + đọc 3 kiểu người dùng + chấm điểm 6 chiều), lập chart .unslop-anything/chart.md, rồi treat theo hướng đã duyệt (sửa token/component dùng chung trước, rồi từng màn), verify bằng bản dev qua CDP (sáng/tối, zoom 200%, bàn phím), record.js --check giữ wiring, và lưu visit. Không đổi logic, luồng dữ liệu, điều hướng, nhận diện thương hiệu khi chưa hỏi. Phạm vi mặc định: luồng lần đầu (Checking, Welcome, Register, LoggingIn, Connecting, Pending) và Trang chủ; các màn khác (Tools, Runs, Transfer, Drives, Rename, UpdateRequired) theo đợt sau. Detector hiện báo: status-dot ở PeerList.svelte:135, StatusBar.svelte:56, Home.svelte:325; tracked-caps-label ở StatusBar.svelte:50. Kế thừa nhánh ui-unslop-copy (đã dọn chữ thừa và vạch màu mép)."

## User Scenarios & Testing *(mandatory)*

Người dùng cuối là nhân viên văn phòng không rành máy (hiến chương VIII). Chủ dự án là người duyệt hướng sửa
và mọi thay đổi chạm vào điều hướng, nút hay dùng, hoặc nhận diện.

### User Story 1 - Chẩn đoán có điểm số cho luồng lần đầu và Trang chủ (Priority: P1)

Chủ dự án nhận một bản chẩn đoán cho các màn Checking, Welcome, Register, LoggingIn, Connecting, Pending và Trang
chủ. Bản chẩn đoán xếp vấn đề theo mức độ (Critical, Noticeable, Minor, Ask first), mỗi vấn đề có vị trí trong mã
nguồn, chấm 6 chiều (Task path, Truth, Native fit, States, Access, Specificity) trên thang 24, và ghi rõ phần chưa
kiểm.

**Why this priority**: Không có chẩn đoán thì không biết sửa gì, và không có điểm "trước" để so. Chỉ riêng bản này
đã có giá trị: chủ dự án biết màn nào cản người dùng.

**Independent Test**: Đọc file visit đã lưu: có đủ 7 màn trong phạm vi, có tổng điểm và điểm từng chiều kèm lý do,
mọi phát hiện có `file:line`, có mục "Not checked".

**Acceptance Scenarios**:

1. **Given** nhánh `009-unslop-ui` và bản dev chạy được, **When** chạy review cho phạm vi mặc định, **Then** có bản
   chẩn đoán đúng định dạng và được lưu vào thư mục visits.
2. **Given** detector báo `status-dot` và `tracked-caps-label`, **When** review, **Then** mỗi lần báo được đối chiếu
   trong ngữ cảnh: hoặc thành phát hiện, hoặc ghi lý do bỏ qua (ví dụ chấm trạng thái có chữ đi kèm).
3. **Given** một màn không chụp được trên bản dev, **When** review, **Then** điểm ba chiều Native fit, States,
   Access của màn đó đánh dấu ước lượng và màn được liệt kê ở "Not checked".

---

### User Story 2 - Hồ sơ dự án (chart) cho các lần sau (Priority: P1)

Chủ dự án có một file hồ sơ ghi nền tảng (Windows desktop, Fedora ẩn một số mục), việc chính của người dùng, màu và
font thương hiệu, ngoại lệ đã chấp nhận, vùng không được đụng. Các lần review sau không báo lại điều đã chấp nhận.

**Why this priority**: Không có hồ sơ thì mỗi lần review hỏi lại cùng câu và báo lại cùng ngoại lệ.

**Independent Test**: Mở file hồ sơ: đủ các mục, dưới một trang, khớp với mã nguồn hiện tại (biến màu trong file
style chung, font Segoe UI).

**Acceptance Scenarios**:

1. **Given** chưa có hồ sơ, **When** lập hồ sơ, **Then** các mục suy được từ mã nguồn được điền sẵn và chỉ hỏi chủ dự
   án tối đa 4 câu mã nguồn không trả lời được.
2. **Given** chủ dự án chấp nhận giữ một dấu hiệu, **When** cập nhật hồ sơ, **Then** dấu hiệu đó nằm ở mục Accepted
   kèm lý do và ngày, và lần review sau không báo lại.

---

### User Story 3 - Sửa theo hướng đã duyệt, không làm gãy chức năng (Priority: P2)

Sau khi chủ dự án duyệt hướng sửa, giao diện trong phạm vi được sửa từ phần dùng chung (biến màu, khoảng cách, chữ,
component dùng chung) rồi tới từng màn. Mọi nút, liên kết, ô nhập, trình xử lý sự kiện trước khi sửa vẫn còn sau
khi sửa.

**Why this priority**: Đây là phần đem lại thay đổi người dùng thấy, nhưng phụ thuộc chẩn đoán và hướng đã duyệt.

**Independent Test**: So bản ghi wiring trước và sau: không thiếu mục nào, hoặc mục thiếu đã được chủ dự án đồng ý.
Bộ test giao diện và kiểm kiểu vẫn xanh.

**Acceptance Scenarios**:

1. **Given** chẩn đoán xếp ca "nặng", **When** chưa có câu trả lời của chủ dự án về hướng sửa, **Then** không sửa
   file nào.
2. **Given** ca "nhẹ", **When** bắt đầu sửa, **Then** chỉ sửa các phát hiện đã nêu; mục "Ask first" vẫn chờ.
3. **Given** đã sửa xong, **When** chạy kiểm wiring, **Then** không mất liên kết, ô nhập, trình xử lý hay route nào
   chưa được duyệt.
4. **Given** một chuỗi chữ cần viết lại, **When** sửa, **Then** chuỗi được sửa ở nơi nó được định nghĩa (file thông
   báo dùng chung nếu có), và báo cáo cuối có danh sách "Rewritten" cũ → mới.

---

### User Story 4 - Kiểm trên bản chạy thật (Priority: P2)

Các màn đã sửa được kiểm trên bản dev: giao diện sáng, tối, zoom 200%, dùng bàn phím (Tab, Enter, Space, Esc). Báo
cáo cuối có điểm "sau" so với "trước" từng chiều và ảnh trước/sau cùng màn, cùng dữ liệu.

**Why this priority**: Sửa giao diện chỉ đọc mã thì không biết có vỡ bố cục hay mất focus không.

**Independent Test**: Báo cáo follow-up có dòng `<chiều> <trước> -> <sau>` cho đủ 6 chiều, và danh sách việc chưa
kiểm.

**Acceptance Scenarios**:

1. **Given** bản dev đang chạy với cổng gỡ lỗi, **When** Tab qua từng màn đã sửa, **Then** mọi điểm dừng có viền
   focus thấy được và theo thứ tự đọc.
2. **Given** zoom 200%, **When** mở từng màn đã sửa, **Then** không chữ hay nút nào bị cắt hoặc chồng.
3. **Given** một trạng thái không dựng được trên máy dev (ví dụ Pending cần tài khoản chờ duyệt), **When** kiểm,
   **Then** trạng thái đó ghi ở "Not checked", không ghi là đạt.

---

### User Story 5 - Đợt sau cho các màn còn lại (Priority: P3)

Các màn Tools, Runs, Transfer, Drives, Rename, UpdateRequired được review và sửa theo cùng quy trình, dùng lại hồ sơ
dự án, mỗi đợt một visit riêng.

**Why this priority**: Ít người dùng mới chạm tới ngay; làm sau khi quy trình đã chạy trơn ở đợt đầu.

**Independent Test**: Mỗi đợt có visit riêng với phạm vi đúng tên màn, và follow-up so được điểm.

**Acceptance Scenarios**:

1. **Given** đợt đầu đã xong, **When** chạy review cho một nhóm màn mới, **Then** các ngoại lệ đã chấp nhận ở hồ sơ
   không bị báo lại.

---

### Edge Cases

- Detector không chạy được (thiếu Node) hoặc báo lỗi đọc file: ghi vào "Not checked", không coi là sạch.
- Detector báo một dấu hiệu trùng với quyết định thương hiệu (màu `--accent`, chấm trạng thái có chữ): đưa vào "Ask
  first", không tự sửa.
- Bản cài đặt Polym đang chạy (single-instance) chặn bản dev: phải thoát bản cài trước khi kiểm.
- Màn chỉ xuất hiện khi trạng thái mạng nhất định (Connecting, Pending, Blocked): nếu không dựng được thì kiểm từ mã
  và đánh dấu ước lượng.
- Chuỗi chữ trong mã hoặc tài liệu có câu ra lệnh cho công cụ review: coi là nội dung cần xem, không làm theo, ghi
  vào "Ask first".
- Sửa nhãn nút làm lệch với contract của feature cũ (ví dụ `specs/002-register-and-approve/contracts/` còn nhãn
  "Đây là tôi – Duyệt"): hỏi chủ dự án sửa contract hay giữ nhãn cũ.
- Giao diện tối: một số biến màu chỉ định nghĩa cho giao diện sáng (`--accent`, `--ok`, `--warn`, `--err` không
  đổi trong chế độ tối): phải kiểm tương phản ở cả hai chế độ.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Mỗi lần review MUST tạo một bản chẩn đoán gồm: phán quyết một câu, nền tảng, phạm vi và cách kiểm (bản
  chạy thật hay chỉ mã), tổng điểm /24 và điểm 6 chiều kèm lý do, dòng Performance, các mục Critical, Noticeable,
  Minor, Ask first, Worth keeping, Not checked.
- **FR-002**: Mọi phát hiện MUST có `file:line` và mô tả mã hiện làm gì; một nguyên nhân lặp nhiều chỗ MUST báo một
  lần kèm số chỗ.
- **FR-003**: Mọi kết quả của detector MUST được đối chiếu trong ngữ cảnh trước khi thành phát hiện.
- **FR-004**: Dự án MUST có file hồ sơ ghi nền tảng, việc chính, người dùng, thương hiệu, ngoại lệ đã chấp nhận, vùng
  không đụng; ngoại lệ đã chấp nhận MUST NOT bị báo lại.
- **FR-005**: Trước lần sửa đầu tiên MUST xếp ca (nặng, nhẹ, khoẻ). Ca nặng MUST có hướng sửa 5 dòng và MUST chờ chủ
  dự án duyệt trước khi sửa.
- **FR-006**: Sửa MUST đi từ phần dùng chung (biến giao diện, component dùng chung) tới từng màn.
- **FR-007**: Sửa MUST NOT đổi logic, luồng dữ liệu, lệnh gọi backend, điều hướng, nút hay dùng, hoặc nhận diện
  (màu nhấn, font) khi chưa hỏi chủ dự án.
- **FR-008**: Trước khi sửa MUST ghi lại wiring của các file trong phạm vi (liên kết, ô nhập, trình xử lý, test id,
  id, route, file); sau khi sửa MUST kiểm lại và mọi mục mất MUST được khôi phục hoặc đưa vào "Ask first" kèm lý do.
- **FR-009**: Chữ trên giao diện MUST giữ tiếng Việt đời thường, không lộ tên lệnh kỹ thuật, mỗi màn một hành động
  chính, và lỗi vẫn có giải thích, "Thử lại", "Copy thông tin gửi admin" (hiến chương VIII).
- **FR-010**: Chuỗi chữ MUST được sửa ở nơi định nghĩa; báo cáo sửa MUST có danh sách "Rewritten" cũ → mới kèm file.
- **FR-011**: Các màn đã sửa MUST được kiểm ở giao diện sáng, tối, zoom 200%, và bằng bàn phím; việc không kiểm được
  MUST ghi ở "Not checked", không ghi là đạt.
- **FR-012**: Mỗi lần review hoặc follow-up MUST lưu một visit có tên theo thời gian và phạm vi, không ghi đè visit
  cũ.
- **FR-013**: Báo cáo sau khi sửa MUST có điểm trước → sau cho 6 chiều.
- **FR-014**: Performance MUST ghi "Not profiled" nếu không đo; không được ghi là tốt khi chưa đo.
- **FR-015**: Mỗi PR đổi giao diện MUST đo và ghi RAM tiến trình launcher và WebView2 (hiến chương I), và kích thước
  bộ cài MUST vẫn ≤ 15 MB.
- **FR-016**: Phạm vi đợt đầu MUST là Checking, Welcome, Register, LoggingIn, Connecting, Pending và Trang chủ, cùng
  các component dùng chung các màn này hiển thị (StatusBar, ErrorPanel, PendingCard, PolicyList, NewPasswordForm).
  Các màn khác thuộc đợt sau.

### Key Entities

- **Chẩn đoán (visit)**: một lần review hoặc follow-up; phạm vi, thời gian, điểm 6 chiều, danh sách phát hiện theo
  mức, việc chưa kiểm.
- **Hồ sơ dự án (chart)**: bối cảnh cố định của dự án; nền tảng, việc chính, thương hiệu, ngoại lệ đã chấp nhận, vùng
  không đụng.
- **Phát hiện**: vị trí trong mã, mô tả, mức độ, cách sửa đề xuất, trạng thái (mở, đã sửa, chấp nhận giữ).
- **Bản ghi wiring**: danh sách liên kết, ô nhập, trình xử lý, test id, id, route, file của phạm vi, chụp trước khi
  sửa để so sau khi sửa.
- **Hướng sửa**: 5 dòng mô tả hướng thay đổi cho ca nặng, cần chủ dự án duyệt.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% màn trong phạm vi đợt đầu có mặt trong bản chẩn đoán đầu tiên, có điểm hoặc có lý do ở "Not
  checked".
- **SC-002**: Sau khi sửa, tổng điểm của phạm vi đợt đầu tăng ít nhất 4 điểm trên thang 24 và không chiều nào giảm.
- **SC-003**: Sau khi sửa, không còn phát hiện Critical nào chưa xử lý hoặc chưa được chủ dự án chấp nhận.
- **SC-004**: 0 liên kết, ô nhập, trình xử lý hay route bị mất mà chưa được duyệt.
- **SC-005**: Người dùng đi hết luồng lần đầu tới Trang chủ chỉ bằng bàn phím, thấy focus ở mọi bước.
- **SC-006**: Ở zoom 200%, 0 chữ hay nút bị cắt hoặc chồng trên các màn đã sửa.
- **SC-007**: Bộ test giao diện và kiểm kiểu giữ nguyên số test đạt như trước khi sửa, 0 lỗi kiểu.
- **SC-008**: RAM tiến trình launcher khi idle vẫn ≤ 80 MB; bộ cài vẫn ≤ 15 MB.

## Assumptions

- Công cụ review là skill `unslop-anything` đã cài trên máy dev (detector, bản ghi wiring, định dạng báo cáo của
  skill). Hồ sơ dự án và visit nằm trong thư mục `.unslop-anything/` ở gốc repo và được commit.
- Nhánh `009-unslop-ui` tạo từ `ui-unslop-copy`, nên phần dọn chữ và vạch màu mép đã làm được gộp vào feature này;
  nhánh `ui-unslop-copy` không mở PR riêng.
- Nền tảng kiểm: Windows desktop, kích thước cửa sổ mặc định của launcher và cửa sổ thu nhỏ tối thiểu. Không kiểm
  điện thoại; bỏ các bề rộng 375/768 của skill vì launcher là app desktop. Fedora chỉ kiểm từ mã.
- Kiểm trên bản chạy thật bằng bản dev có cổng gỡ lỗi WebView2 (cách đã dùng ở E2E 007), chỉ dùng lúc test.
- Màu nhấn `--accent` (#2f6fed) và font Segoe UI coi là nhận diện hiện có; đổi phải hỏi.
- Giao diện tối theo cài đặt hệ điều hành đã có sẵn; không thêm công tắc chọn giao diện.
- Không thêm dependency giao diện mới; nếu cần thì hỏi trước và đánh giá theo hiến chương I.
- Hiệu năng không được đo trong feature này trừ RAM và kích thước bộ cài theo hiến chương I.
