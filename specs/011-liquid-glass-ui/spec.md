# Feature Specification: Giao diện kính lỏng (Liquid Glass) cho launcher

**Feature Branch**: `011-liquid-glass-ui`

**Created**: 2026-12-18

**Status**: Draft

**Input**: User description: "Cải thiện giao diện Polym launcher (Tauri 2 + Svelte 5, WebView2 trên Windows, webkit2gtk trên Fedora) bằng ngôn ngữ thiết kế Liquid Glass (skill liquid-glass, bộ web assets/liquid-glass.js, liquid-glass.css, canh-nen.js). Thay style monochrome của 009 trên các màn hiện có (lần đầu/Welcome, Trang chủ, Công cụ, Đang chạy, Gửi file, Ổ mạng, Đổi tên, Tài khoản, hộp thoại, thanh trạng thái, điều hướng). Phân lớp: thanh điều hướng = nav, các khối nội dung = pane, thanh trạng thái/đầu trang = bar, hộp thoại/menu bung = pop; có hình nền nhiều mảng màu (ngày/đêm theo chế độ sáng/tối). Ràng buộc: chữ luôn đạt tương phản ≥ 4,5:1; có chế độ phẳng (không kính) và tự rơi về khi không có WebGL hoặc máy yếu; đứng yên không vẽ lại; không làm vượt giới hạn hiến chương (bộ cài ≤ 15 MB, RAM tiến trình launcher); giữ nguyên chức năng, chỉ đổi giao diện; người dùng chỉnh được (Phẳng/Kính, độ mờ, hình nền) và lưu theo máy."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Dùng launcher với giao diện kính (Priority: P1)

Nhân viên mở launcher và thấy mọi màn (luồng lần đầu, Trang chủ, Công cụ, Đang chạy, Gửi file, Ổ mạng, Đổi tên,
Tài khoản, các hộp thoại, thanh điều hướng, thanh trạng thái) nằm trên một hình nền nhiều mảng màu. Thanh điều hướng,
các khối nội dung, thanh trạng thái và hộp thoại là các tấm kính: hình nền phía sau bị làm mờ và bẻ cong ở mép. Mọi
nút, ô nhập, danh sách vẫn ở đúng chỗ và làm đúng việc như trước.

**Why this priority**: đây là toàn bộ giá trị của feature: launcher trông có chủ đích, khác giao diện mẫu, mà người
dùng không phải học lại.

**Independent Test**: mở bản build, đi qua từng màn ở chế độ sáng và tối; mọi thao tác của các feature 002–008 vẫn
chạy, và mỗi màn có nền + kính đúng phân lớp.

**Acceptance Scenarios**:

1. **Given** máy có tăng tốc đồ họa, chế độ kính đang bật, **When** mở Trang chủ, **Then** thanh điều hướng, các khối
   nội dung và thanh trạng thái hiện dạng kính trên hình nền, mép kính bẻ cong hình nền phía sau.
2. **Given** đang ở màn có danh sách dài (Công cụ), **When** cuộn, **Then** mép kính đi cùng khối trong cùng khung
   hình, không rung, không trễ.
3. **Given** hệ điều hành đang ở chế độ tối, **When** mở launcher, **Then** hình nền dùng bản đêm, kính và chữ đổi sang
   bản tối; đổi chế độ hệ điều hành lúc launcher đang mở thì giao diện đổi theo.
4. **Given** một hộp thoại (xác nhận, cập nhật, nhận file) mở, **When** nhìn, **Then** hộp thoại là kính nổi trên nội
   dung, giữ focus và Esc như trước.
5. **Given** bất kỳ màn nào, **When** đo tương phản chữ với nền thật phía sau, **Then** mọi chữ đạt ít nhất 4,5:1.

---

### User Story 2 - Máy yếu hoặc không có tăng tốc đồ họa vẫn dùng tốt (Priority: P1)

Máy văn phòng cũ, máy ảo hoặc máy Fedora không có tăng tốc đồ họa mở launcher. Launcher tự dùng giao diện phẳng:
cùng bố cục, cùng màu, các khối là nền đặc đọc rõ, không có hiệu ứng bẻ cong, không giật.

**Why this priority**: người dùng là nhân viên không rành máy (hiến chương VIII); giao diện đẹp mà làm máy chậm hay
khó đọc là hỏng.

**Independent Test**: mở launcher với tăng tốc đồ họa bị tắt; giao diện phẳng hiện ngay, mọi chức năng như User
Story 1.

**Acceptance Scenarios**:

1. **Given** máy không có tăng tốc đồ họa, **When** mở launcher, **Then** giao diện phẳng hiện ngay từ khung hình đầu,
   không nháy sang kính rồi về phẳng.
2. **Given** giao diện phẳng, **When** so với giao diện kính, **Then** bố cục, chữ, nút, thứ tự focus giống hệt; chỉ
   khác chất liệu các khối.
3. **Given** người dùng bật tùy chọn hệ điều hành giảm hiệu ứng trong suốt hoặc giảm chuyển động, **When** mở
   launcher, **Then** launcher dùng giao diện phẳng / bỏ chuyển động tương ứng.

---

### User Story 3 - Tự chỉnh giao diện (Priority: P2)

Người dùng thấy kính khó đọc trên màn hình của mình, hoặc thích hình nền khác. Ở màn Tài khoản, mục "Giao diện", họ
chọn Phẳng / Kính, kéo độ mờ, chọn hình nền trong danh sách có sẵn. Thay đổi áp dụng ngay và còn sau khi mở lại
launcher. Có nút trả về mặc định.

**Why this priority**: màn hình và card đồ họa mỗi máy khác nhau; một bộ số không hợp mọi máy. Nhưng launcher vẫn
dùng được khi chưa có phần này (dùng mặc định).

**Independent Test**: đổi từng lựa chọn, thoát hẳn launcher, mở lại; lựa chọn còn nguyên. Máy khác không bị ảnh
hưởng.

**Acceptance Scenarios**:

1. **Given** đang dùng kính, **When** chọn Phẳng, **Then** giao diện đổi ngay, không cần mở lại.
2. **Given** đã chỉnh độ mờ và hình nền, **When** thoát hẳn rồi mở lại launcher, **Then** giữ nguyên lựa chọn.
3. **Given** máy không có tăng tốc đồ họa, **When** mở mục Giao diện, **Then** lựa chọn Kính bị tắt kèm một câu giải
   thích ngắn bằng tiếng Việt.
4. **Given** đã chỉnh nhiều thứ, **When** bấm "Về mặc định", **Then** mọi lựa chọn giao diện về giá trị mặc định.

---

### Edge Cases

- Cửa sổ bị thu nhỏ hoặc đóng xuống khay (chạy nền): không vẽ gì; mở lại thì kính hiện đúng ngay khung đầu.
- Đổi kích thước cửa sổ, kéo sang màn hình khác tỉ lệ (DPI) khác: mép kính khớp khối sau khi đổi, chữ không mờ.
- Nội dung đổi lúc đang hiện (danh sách máy online nạp lại, tiến độ gửi file, log tool đang chạy): khối thêm/bớt/đổi
  cỡ thì kính theo, không chớp.
- Bộ vẽ kính gặp lỗi giữa chừng (mất ngữ cảnh đồ họa sau khi máy ngủ dậy, đổi card đồ họa): tự về phẳng, không màn
  trắng, không mất thao tác đang làm.
- Phóng to 200% (Ctrl + / cài đặt chữ to của hệ điều hành): đọc được, không vỡ bố cục.
- High Contrast (Windows): dùng màu hệ thống, bỏ kính và hình nền.
- Màu nhấn tùy chỉnh của công ty (từ cấu hình chung) vẫn áp dụng cho nút chính và chỗ đánh dấu, vẫn đạt tương phản.
- Màn khoá cập nhật (UpdateRequired) và màn lỗi: cùng chất liệu, thông báo vẫn đọc rõ.
- Fedora (webkit2gtk) có hoặc không có tăng tốc: theo đúng quy tắc tự rơi về phẳng như Windows.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Launcher MUST hiện một hình nền nhiều mảng màu phía sau toàn bộ giao diện, có bản ngày và bản đêm theo
  chế độ sáng/tối của hệ điều hành.
- **FR-002**: Mỗi vùng giao diện MUST thuộc đúng một lớp: thanh điều hướng (kính cố định), khối nội dung (kính trong
  trang), thanh trạng thái/đầu trang (kính có nội dung trôi qua phía sau), hộp thoại và menu bung (kính nổi). Không
  chồng kính lên kính; phần tử bên trong kính chỉ tô nhẹ.
- **FR-003**: Ở chế độ kính, mỗi tấm kính MUST làm mờ hình nền phía sau đều từ giữa ra tận mép và bẻ cong hình nền ở
  một dải mép nhìn thấy được.
- **FR-004**: Mép kính MUST đi cùng khối của nó trong cùng khung hình khi cuộn, đổi cỡ cửa sổ, thêm/bớt nội dung.
- **FR-005**: Khi giao diện đứng yên (không cuộn, không đổi cỡ, không chuyển động), launcher MUST không vẽ lại khung
  hình nào.
- **FR-006**: Mọi chữ MUST đạt tương phản ít nhất 4,5:1 với nền thật phía sau, ở cả chế độ kính và phẳng, sáng và
  tối, với mọi hình nền có sẵn; kính MUST tự đặc thêm ở chỗ nền ngược sáng với chữ.
- **FR-007**: Launcher MUST có chế độ phẳng: cùng bố cục, chữ, nút, thứ tự focus; các khối là nền đặc; không bẻ
  cong.
- **FR-008**: Launcher MUST tự dùng chế độ phẳng, ngay từ khung hình đầu, khi không có tăng tốc đồ họa, khi bộ vẽ kính
  lỗi, khi bật High Contrast, hoặc khi hệ điều hành yêu cầu giảm hiệu ứng trong suốt.
- **FR-009**: Khi hệ điều hành yêu cầu giảm chuyển động, launcher MUST bỏ hiệu ứng chuyển động của giao diện.
- **FR-010**: Màn Tài khoản MUST có mục "Giao diện" cho chọn Phẳng / Kính, độ mờ, hình nền (trong danh sách có sẵn),
  và "Về mặc định". Thay đổi áp dụng ngay.
- **FR-011**: Lựa chọn giao diện MUST lưu trên máy, còn sau khi thoát và mở lại launcher, và không đồng bộ sang máy
  khác.
- **FR-012**: Chế độ mặc định khi chưa có lựa chọn của người dùng MUST là [NEEDS CLARIFICATION: Kính bật sẵn cho mọi
  người, hay Phẳng mặc định và người dùng tự bật Kính?].
- **FR-013**: Danh sách hình nền MUST là [NEEDS CLARIFICATION: chỉ các cảnh có sẵn trong launcher, hay thêm hình nền
  của công ty do admin đặt trong cấu hình chung?].
- **FR-014**: Feature MUST không đổi chức năng, luồng dữ liệu, điều hướng, chữ hiển thị và mã lỗi của các feature
  002–008; chỉ đổi chất liệu, màu, hình nền và cách trình bày.
- **FR-015**: Màu nhấn tùy chỉnh từ cấu hình chung (nếu có) MUST tiếp tục áp dụng cho nút chính và chỗ đánh dấu.
- **FR-016**: Mỗi vùng MUST có tối đa một nút mang màu nhấn.
- **FR-017**: Giao diện MUST đọc được và không vỡ bố cục ở mức phóng to 200%.

### Key Entities

- **Lựa chọn giao diện (theo máy)**: chế độ (Phẳng / Kính), độ mờ, hình nền đã chọn. Lưu cạnh các cài đặt khác của
  launcher trên máy.
- **Hình nền**: một cảnh có bản ngày và bản đêm.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100% chữ trên mọi màn đạt tương phản ≥ 4,5:1, đo ở chế độ kính và phẳng, sáng và tối, với ít nhất 2
  hình nền (gồm hình rối nhất).
- **SC-002**: Mọi kịch bản E2E của các feature 002–009 đang chạy được trên máy dev vẫn đạt sau feature này.
- **SC-003**: Bộ cài Windows vẫn ≤ 15 MB và tăng không quá 1 MB so với 0.2.4.
- **SC-004**: RAM tiến trình launcher khi idle vẫn ≤ 80 MB; RAM WebView được đo và ghi lại ở cả chế độ kính và phẳng.
- **SC-005**: Đứng yên 10 giây ở chế độ kính: không có khung hình nào được vẽ lại; CPU của launcher và WebView gần 0.
- **SC-006**: Cuộn trên máy dev thật ở chế độ kính không thấy giật hay mép kính lệch khối (người dùng xác nhận bằng
  mắt).
- **SC-007**: Trên máy không có tăng tốc đồ họa, giao diện phẳng hiện ngay khi mở, không nháy sang kính.
- **SC-008**: Đổi lựa chọn giao diện áp dụng trong dưới 1 giây và còn nguyên sau khi mở lại launcher.

## Assumptions

- Mục "Giao diện" đặt ở màn Tài khoản vì launcher không có màn Cài đặt (như quyết định ở 004, 006, 008).
- Dùng bộ web của skill liquid-glass (bộ vẽ, CSS, cảnh nền) và bộ thông số đã được người dùng duyệt (`chuan`) làm
  điểm xuất phát; chỉ chỉnh tối đa 2–3 thông số cho launcher.
- Bố cục của 009 (khối trạng thái + chữ cái ổ ở Trang chủ, công cụ dạng danh sách, màn lần đầu căn trái) giữ nguyên;
  feature này thay chất liệu và màu (style monochrome), không làm lại bố cục.
- "Không có tăng tốc đồ họa" được xác định khi khởi động launcher; không đo hiệu năng liên tục.
- Fedora theo cùng quy tắc với Windows; không có kiểm thử riêng trên máy Fedora thật trong feature này (CI Fedora
  đang tắt).
- Biểu tượng khay, thông báo hệ thống (toast) và bộ cài NSIS không thuộc phạm vi.
- Kiểm tra độ mượt cần máy thật có card đồ họa; trình duyệt tự động trong kiểm thử không kết luận được độ mượt.
