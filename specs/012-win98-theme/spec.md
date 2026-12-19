# Feature Specification: Giao diện cổ điển kiểu Windows 98

**Feature Branch**: `012-win98-theme`

**Created**: 2026-12-19

**Status**: Draft

**Input**: User description: "Thêm theme giao diện theo phong cách Windows 98 (retro) cho launcher Polym. Được phép đổi bố cục theo lối thiết kế thời Windows 98: cửa sổ có title bar xanh gradient, nút 3D bevel (viền sáng trên-trái, tối dưới-phải), nền xám #c0c0c0, font bitmap kiểu MS Sans Serif, menu bar, taskbar/Start-like thanh dưới, group box, tab kiểu 98, thanh cuộn 98, hộp thoại kiểu 98. Theme là một lựa chọn trong mục Giao diện (cạnh Kính / phẳng của 011), không thay thế theme hiện có. Không dùng logo, icon, font hay tài sản có bản quyền của Microsoft; icon và font tự làm hoặc dùng thay thế mở. Debug và kiểm UI qua MCP chrome-devtools (CDP 9222)."

## Clarifications

### Session 2026-12-19
- Q: Thanh tác vụ có một nút hay nhiều nút màn? → A: Mỗi màn đã mở một nút, đóng được bằng ×; Trang chủ luôn có và
  không đóng được (FR-005a, FR-005b).

- Q: Có cho phóng to cửa sổ không? → A: Không, ở cả ba kiểu (người dùng chốt 2026-12-19).
- Q: Khung cửa sổ của hệ điều hành ở Cổ điển? → A: Bỏ khung ở cả ba kiểu, thanh trạng thái làm thanh tiêu đề (phương
  án C). Giữ được đường quay về phương án B (chỉ Cổ điển tự vẽ khung) về sau (FR-019a).

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Chọn giao diện Cổ điển và dùng launcher như bình thường (Priority: P1)

Người dùng mở Tài khoản › Giao diện, chọn kiểu "Cổ điển" (bên cạnh "Phẳng" và "Kính"). Toàn bộ launcher đổi sang
phong cách máy tính cuối thập niên 90: nền xám, cửa sổ con có thanh tiêu đề xanh đậm chuyển màu, nút nổi khối (sáng
cạnh trên-trái, tối cạnh dưới-phải), ô nhập lõm, khung nhóm có tiêu đề cắt ngang viền, thẻ tab, thanh cuộn khối vuông,
hộp thoại có thanh tiêu đề và nút đóng. Mọi chức năng (kết nối, ổ mạng, công cụ, gửi file, đổi tên, tài khoản, cập
nhật) dùng được y như ở giao diện khác.

**Why this priority**: Đây là toàn bộ giá trị của feature. Không có nó thì các phần sau vô nghĩa.

**Independent Test**: Chọn "Cổ điển", đi qua mọi màn chính và màn luồng ngoài (chào, đăng ký, chờ duyệt, cập nhật bắt
buộc), làm mỗi việc chính một lần; mọi việc thành công, mọi màn đúng phong cách.

**Acceptance Scenarios**:

1. **Given** launcher đang ở giao diện Kính, **When** người dùng chọn "Cổ điển", **Then** trong dưới 1 giây toàn bộ
   cửa sổ đổi sang phong cách cổ điển, không phải khởi động lại.
2. **Given** giao diện Cổ điển, **When** người dùng bấm một nút, **Then** nút lún xuống (đảo viền sáng/tối) trong lúc
   giữ chuột và trở lại khi thả.
3. **Given** giao diện Cổ điển, **When** một lỗi xuất hiện, **Then** lỗi hiện trong hộp thoại kiểu cổ điển vẫn có câu
   giải thích, nút "Thử lại" và "Copy thông tin gửi admin".
4. **Given** giao diện Cổ điển, **When** người dùng thoát và mở lại launcher, **Then** launcher mở thẳng vào giao diện
   Cổ điển, không nháy giao diện khác.

---

### User Story 2 - Điều hướng bằng thanh tác vụ và nút menu chính (Priority: P1)

Ở giao diện Cổ điển, thanh điều hướng dọc bên trái được thay bằng bố cục thời 98: thanh tác vụ nằm dưới đáy cửa sổ, có
nút menu chính ở góc trái (chữ "Polym" và icon riêng của Polym), nút của màn đang mở, và vùng thông báo bên phải
(trạng thái kết nối, đồng hồ). Bấm nút menu chính mở menu dọc liệt kê các màn (Trang chủ, Ổ mạng, Công cụ, Gửi file, Đổi
tên, Tài khoản) và mục Thoát.

**Why this priority**: Người dùng cho phép đổi bố cục; điều hướng là phần bố cục dễ nhận ra nhất của phong cách này.

**Independent Test**: Chỉ dùng thanh tác vụ và menu chính (chuột rồi bàn phím) để tới được mọi màn.

**Acceptance Scenarios**:

1. **Given** giao diện Cổ điển, **When** người dùng bấm nút menu chính, **Then** menu mở phía trên nút, mục đầu được
   focus; phím mũi tên di chuyển, Enter mở màn, Esc đóng menu và trả focus về nút.
2. **Given** menu chính đang mở, **When** người dùng bấm ra ngoài menu, **Then** menu đóng.
3. **Given** đang ở màn Ổ mạng, **When** nhìn thanh tác vụ, **Then** nút của màn Ổ mạng ở trạng thái lún (đang chọn).
4. **Given** kết nối mạng đổi trạng thái, **When** nhìn vùng thông báo, **Then** icon trạng thái đổi theo trong dưới
   2 giây và có chú thích khi rê chuột.

---

### User Story 3 - Nội dung mỗi màn nằm trong "cửa sổ" cổ điển (Priority: P2)

Mỗi màn hiện như một cửa sổ cổ điển chiếm vùng làm việc: thanh tiêu đề xanh chuyển màu có icon và tên màn, thanh menu
chữ ngay dưới (ví dụ "File", "Menu", "Trợ giúp" với các lệnh có sẵn của màn đó như Làm mới, Phiên bản), thân cửa sổ nền
xám. Thông tin trạng thái nằm ở vùng thông báo của thanh tác vụ (US2). Trang chủ hiện các ô của 011 dưới dạng khung
nhóm cổ điển.

**Why this priority**: Làm phong cách trọn vẹn, nhưng chức năng vẫn dùng được nếu chỉ có US1 + US2.

**Independent Test**: Mở từng màn, kiểm thanh tiêu đề, thanh menu, khung nhóm; chạy được mọi lệnh trong thanh menu bằng
chuột và bằng Alt + chữ gạch chân.

**Acceptance Scenarios**:

1. **Given** màn Công cụ ở giao diện Cổ điển, **When** người dùng nhấn Alt, **Then** thanh menu nhận focus và chữ tắt
   được gạch chân.
2. **Given** một lệnh trong thanh menu không áp dụng ở trạng thái hiện tại, **When** mở menu, **Then** lệnh hiện mờ
   kiểu khắc chìm và không bấm được.
3. **Given** nội dung dài hơn cửa sổ, **When** cuộn, **Then** thanh cuộn kiểu cổ điển (rãnh caro, nút mũi tên hai
   đầu, khối kéo nổi) hiện và dùng được bằng chuột.

---

### User Story 4 - Đọc tốt và dùng được bằng bàn phím, kể cả máy cấu hình trợ năng (Priority: P2)

Người dùng cần chữ rõ, có dấu tiếng Việt đầy đủ, và dùng được bằng bàn phím; người dùng bật High Contrast của Windows
vẫn đọc được.

**Why this priority**: Hiến chương VIII (người không rành máy) và yêu cầu tương phản của 011 áp dụng cho mọi giao diện.

**Independent Test**: Duyệt mọi màn bằng Tab/Shift+Tab/Enter/Space/Esc, đo tương phản chữ, phóng to 200 %, bật High
Contrast.

**Acceptance Scenarios**:

1. **Given** giao diện Cổ điển, **When** dùng Tab, **Then** phần tử đang focus có khung chấm chấm kiểu cổ điển nhìn
   thấy rõ.
2. **Given** chữ tiếng Việt có dấu chồng (ví dụ "Thiết lập ổ mạng", "Người dùng"), **When** hiển thị, **Then** mọi dấu
   hiện đúng, không mất, không đè dòng trên.
3. **Given** Windows bật High Contrast, **When** đang ở giao diện Cổ điển, **Then** launcher dùng màu của High Contrast,
   bố cục cổ điển giữ nguyên, chữ vẫn đọc được.

---

### Edge Cases

- Phóng to 200 % hoặc cửa sổ hẹp < 720 px: thanh tác vụ không tràn; nút màn đang mở thu lại chỉ còn icon; menu chính
  vẫn mở được và không vượt ra ngoài cửa sổ.
- Chủ đề Sáng/Tối/Theo Windows của 011: giao diện Cổ điển có một bảng màu sáng; chọn Tối thì dùng bảng màu tối riêng
  của Cổ điển (giữ nguyên hình khối, đổi màu) — xem Assumptions.
- Độ mờ, Nền (cảnh, Không ảnh, Trong suốt) của 011 không áp dụng cho Cổ điển: các mục này bị ẩn hoặc mờ kèm chú thích
  "Không dùng với kiểu Cổ điển"; giá trị đã chọn được giữ để khi quay về Kính vẫn còn.
- Chuyển động: "Tắt" hoặc hệ điều hành yêu cầu giảm chuyển động thì menu, hộp thoại mở tức thì; không có chuyển động nào
  khác ngoài kiểu "mở menu cuộn xuống" vốn có của phong cách.
- Màu nhấn của admin (FR-015 của 011): ở Cổ điển, màu nhấn chỉ dùng cho vùng chọn (mục menu đang trỏ, dòng chọn) và
  thanh tiêu đề cửa sổ đang hoạt động; nếu màu nhấn làm tương phản < 4,5:1 thì dùng màu xanh đậm mặc định.
- Font cổ điển không tải được: dùng font hệ thống thay thế ngay, bố cục không vỡ.
- Máy Fedora: giao diện Cổ điển hoạt động như trên Windows (không phụ thuộc hiệu ứng riêng của Windows).
- Hộp thoại xác nhận chồng hộp thoại: hộp trên cùng nhận focus, Esc đóng từng hộp một.
- Khung tự vẽ: kéo cửa sổ sang mép màn hình vẫn ghép nửa màn; cửa sổ phóng to không có viền đổi cỡ; trên Fedora kéo
  thanh tiêu đề và đổi cỡ vẫn dùng được.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: Mục "Giao diện" ở màn Tài khoản MUST có thêm lựa chọn kiểu "Cổ điển" cạnh "Phẳng" và "Kính". Chọn kiểu
  khác MUST áp dụng trong dưới 1 giây, không cần khởi động lại.
- **FR-002**: Lựa chọn MUST được lưu trên máy cùng các lựa chọn giao diện khác (FR-011 của 011) và áp dụng từ khung hình
  đầu tiên khi mở lại launcher.
- **FR-003**: Giao diện Phẳng và Kính MUST không đổi bố cục, màu, hành vi so với 011, trừ khung cửa sổ (FR-019). Mặc
  định cho người dùng mới vẫn là Kính (theo 011).
- **FR-004**: Ở Cổ điển, mọi màn chính và màn luồng ngoài MUST dùng bộ thành phần cổ điển: nền xám trung tính, nút nổi
  khối với viền sáng trên-trái và tối dưới-phải, trạng thái nhấn đảo viền, ô nhập và danh sách lõm, khung nhóm có tiêu
  đề cắt viền, thẻ tab nối liền thân, ô chọn và nút chọn vuông/tròn kiểu cổ điển, thanh tiến trình khối, thanh cuộn cổ
  điển, chú thích nền vàng nhạt.
- **FR-005**: Ở Cổ điển, điều hướng MUST là thanh tác vụ dưới đáy cửa sổ gồm: nút menu chính (chữ "Polym" + icon Polym),
  một nút cho mỗi màn đã mở, vùng thông báo với trạng thái kết nối và đồng hồ. Thanh điều hướng dọc của 011 MUST không hiện.
- **FR-005a**: Mở một màn (từ menu chính, thanh menu hay nút trong trang) MUST thêm nút của màn đó vào thanh tác vụ nếu
  chưa có, và chuyển sang màn đó. Nút của màn đang xem ở trạng thái lún. Bấm nút khác chuyển màn, không đóng màn nào.
- **FR-005b**: Mỗi nút màn (trừ Trang chủ) MUST có nút đóng (×) dùng được bằng chuột và bàn phím; Ctrl+W MUST đóng màn
  đang xem (không làm gì khi đang ở Trang chủ). Đóng màn đang xem thì
  chuyển sang màn mở ngay trước nó. Trang chủ luôn có nút và MUST không đóng được. Màn bị ẩn (ví dụ mất quyền) tự rời khỏi
  thanh tác vụ.
- **FR-006**: Menu chính MUST liệt kê mọi màn mà giao diện hiện tại có (cùng danh sách và điều kiện ẩn/hiện của thanh
  điều hướng 011) và mục Thoát; mở/đóng và di chuyển được hoàn toàn bằng bàn phím.
- **FR-007**: Mỗi màn ở Cổ điển MUST hiện trong khung cửa sổ có thanh tiêu đề (icon + tên màn) và thanh menu chữ chứa các
  lệnh có sẵn của màn đó. Thanh menu MUST không thêm chức năng mới; mọi lệnh trong đó MUST đã có ở dạng nút trên màn.
- **FR-008**: Hộp thoại và thông báo nổi ở Cổ điển MUST có thanh tiêu đề, nút đóng ở góc phải, các nút xếp ở đáy phải;
  Enter kích hoạt nút mặc định (viền đậm), Esc tương đương nút đóng/Hủy.
- **FR-009**: Mọi chữ ở Cổ điển MUST đạt tương phản ≥ 4,5:1 với nền phía sau, ở bảng màu sáng và tối.
- **FR-010**: Font dùng ở Cổ điển MUST hiển thị đúng toàn bộ chữ tiếng Việt có dấu, MUST có giấy phép mở cho phép đóng
  gói trong bộ cài, và MUST có font hệ thống thay thế khi không tải được.
- **FR-011**: Feature MUST không chứa logo, icon, font, âm thanh, hình nền hay tài sản đồ hoạ nào của Microsoft. Nhãn
  của phần mới (menu chính, thanh tác vụ, thanh menu, tên kiểu) MUST không dùng chữ "Start", "Windows", "Microsoft" hay
  logo cửa sổ bốn màu. Chữ có sẵn từ 002–011 nhắc tới hệ điều hành (ví dụ "Theo Windows") giữ nguyên (FR-015). Icon dùng
  ở Cổ điển MUST là icon tự vẽ cho dự án hoặc từ bộ icon có giấy phép mở.
- **FR-012**: Ở Cổ điển, phần tử đang focus MUST có chỉ báo nhìn thấy rõ (khung chấm chấm), thứ tự focus MUST theo thứ
  tự đọc, và mọi việc làm được bằng chuột MUST làm được bằng bàn phím.
- **FR-013**: Khi Windows bật High Contrast, Cổ điển MUST dùng màu hệ thống của High Contrast và giữ bố cục.
- **FR-014**: Cổ điển MUST đọc được và không vỡ bố cục ở mức phóng to 200 % và ở cửa sổ rộng tối thiểu của launcher.
- **FR-015**: Feature MUST không đổi chức năng, luồng dữ liệu, chữ hiển thị (trừ nhãn của thanh menu/menu chính mới) và
  mã lỗi của các feature 002–011.
- **FR-016**: Các lựa chọn Độ mờ và Nền MUST bị ẩn hoặc vô hiệu kèm lý do khi kiểu là Cổ điển; giá trị cũ MUST được giữ.
- **FR-017**: Cổ điển MUST không phụ thuộc tăng tốc đồ họa: hiển thị giống nhau trên máy có và không có tăng tốc.
- **FR-018**: Khi giao diện đứng yên, Cổ điển MUST không vẽ lại khung hình (trừ đồng hồ ở vùng thông báo, cập nhật tối
  đa mỗi phút một lần).
- **FR-019**: Ở cả ba kiểu (Phẳng, Kính, Cổ điển), launcher MUST bỏ khung cửa sổ của hệ điều hành và dùng thanh trạng
  thái trên cùng làm thanh tiêu đề: kéo thanh để di chuyển cửa sổ, có nút thu nhỏ và đóng tự vẽ theo phong cách của
  kiểu đang chọn. Cửa sổ MUST không phóng to được (không nút, không nhấp đúp, không Win+↑, không kéo lên mép trên). Cửa sổ MUST đổi cỡ được bằng cách kéo mép và góc. Ở Cổ điển,
  thanh này mang dáng thanh tiêu đề xanh chuyển màu.
- **FR-019a**: Việc dùng khung tự vẽ MUST là một lựa chọn theo từng kiểu, đổi được về sau mà không phải làm lại bố cục
  (để có thể chuyển sang phương án chỉ Cổ điển tự vẽ, Phẳng và Kính dùng lại khung hệ điều hành).
- **FR-019b**: Nút cửa sổ tự vẽ MUST dùng được bằng bàn phím và có tên đọc được cho trình đọc màn hình; Alt+F4 và
  Win+←/→ MUST vẫn hoạt động.

### Key Entities

- **Lựa chọn giao diện**: thêm giá trị "Cổ điển" cho thuộc tính Kiểu (đang có Phẳng, Kính). Các thuộc tính khác (Chủ
  đề, Độ mờ, Nền, Chuyển động) giữ nguyên; Độ mờ và Nền không dùng khi Kiểu là Cổ điển.
- **Bảng màu Cổ điển**: bộ màu sáng và tối của phong cách (nền, viền sáng, viền tối, viền rất tối, thanh tiêu đề đang
  hoạt động/không hoạt động, vùng chọn, chữ, chữ khắc chìm).
- **Mục điều hướng**: dùng chung danh sách màn của 011 (tên, icon, điều kiện hiện), hiện dưới dạng mục menu chính và
  nút thanh tác vụ.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: 100 % chữ trên mọi màn ở Cổ điển đạt tương phản ≥ 4,5:1 ở bảng màu sáng và tối.
- **SC-002**: Mọi kịch bản E2E của 002–009 đang chạy được trên máy dev vẫn đạt khi bật Cổ điển.
- **SC-003**: Bộ cài Windows vẫn ≤ 15 MB và tăng không quá 0,5 MB so với 0.2.5.
- **SC-004**: RAM tiến trình launcher khi idle vẫn ≤ 80 MB; RAM WebView ở Cổ điển không cao hơn ở Phẳng quá 10 %.
- **SC-005**: Đổi sang/khỏi Cổ điển áp dụng trong dưới 1 giây và còn nguyên sau khi mở lại launcher.
- **SC-006**: Tới được mọi màn chỉ bằng bàn phím trong không quá 4 lần nhấn từ nút menu chính.
- **SC-007**: Đứng yên 10 giây ở Cổ điển: không có khung hình nào được vẽ lại ngoài cập nhật đồng hồ.
- **SC-008**: Người dùng xem trên máy thật xác nhận "nhìn ra phong cách máy tính cuối thập niên 90" và không thấy tài sản
  của Microsoft (duyệt danh sách tài sản kèm giấy phép).

## Assumptions

- "Cổ điển" là tên hiển thị của kiểu này trong UI (tiếng Việt, đời thường, không dùng tên thương hiệu).
- Chủ đề Tối của Cổ điển là bảng màu tối tự thiết kế giữ nguyên hình khối; Theo Windows chọn sáng/tối như 011.
- Các màn giữ nội dung và thứ tự phần tử của 011; feature chỉ đổi khung, chất liệu và điều hướng.
- Chỉ một màn hiện tại một lúc; các màn đã mở nằm thành nút trên thanh tác vụ (FR-005a). Không có cửa sổ con chồng nhau,
  kéo thả nút, thu nhỏ màn. Danh sách màn đã mở không lưu qua lần mở launcher sau.
- Đồng hồ ở vùng thông báo hiện giờ:phút theo giờ máy.
- Kiểm và gỡ lỗi UI làm qua chrome-devtools trên bản debug mở CDP 9222 (đã có từ 011).
- Phụ thuộc: hạ tầng lựa chọn giao diện của 011 (lưu trên máy, áp dụng từ khung hình đầu, High Contrast, chuyển động).
