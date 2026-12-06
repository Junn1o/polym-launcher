# Feature Specification: Đổi tên máy

**Feature Branch**: `007-rename-device`

**Created**: 2026-12-06

**Status**: Draft

**Input**: User description: "Hai chức năng đổi tên: tên trong mạng NetBird (qua gateway, có hiệu lực ngay, không cần admin) và hostname Windows (UAC, validate NetBIOS, hỏi khởi động lại, rồi đồng bộ tên trong mạng). Fedora dùng hostnamectl qua pkexec."

Tài liệu tham chiếu: `docs/design.md` (mục 3.10, 5.2, D2, D12), `specs/001-polym-gateway-server/spec.md` (User Story 7, FR-026), `.specify/memory/constitution.md`.

## User Scenarios & Testing *(mandatory)*

Người dùng là nhân viên không rành máy tính. Máy của họ thường có tên khó hiểu do Windows tự đặt (ví dụ `DESKTOP-7F3K2QA`), nên đồng nghiệp không nhận ra trong danh bạ gửi file. Mục "Đổi tên" có hai thẻ:

| Thẻ | Đổi gì | Cần quyền quản trị | Cần khởi động lại |
|---|---|---|---|
| Tên trong mạng | Tên máy mà đồng nghiệp thấy trong mạng công ty | Không | Không |
| Tên máy Windows | Tên máy của chính Windows | Có (hộp UAC) | Có |

### User Story 1 - Đổi tên trong mạng (Priority: P1)

Người dùng mở "Đổi tên", thẻ "Tên trong mạng" hiện tên hiện tại. Họ gõ tên mới, ví dụ "may-ke-toan-an", bấm "Lưu". Tên mới có hiệu lực ngay: đồng nghiệp thấy tên mới trong danh bạ, thanh trạng thái của launcher cũng đổi theo. Không có hộp thoại quản trị nào.

**Why this priority**: Giải quyết đúng vấn đề "không nhận ra máy ai", nhanh, không rủi ro, không cần khởi động lại.

**Independent Test**: Trên một máy đang kết nối, đổi tên trong mạng. Kiểm tra trên một máy khác: danh bạ gửi file hiện tên mới trong vòng 1 phút; trên dashboard NetBird, peer của máy đó mang tên mới. Không có UAC.

**Acceptance Scenarios**:

1. **Given** máy đang kết nối, **When** mở thẻ "Tên trong mạng", **Then** thấy tên hiện tại và ô nhập tên mới, kèm quy tắc tên hiển thị bên dưới.
2. **Given** tên mới hợp lệ, **When** bấm "Lưu", **Then** tên đổi ngay, launcher báo "Đã đổi tên trong mạng", thanh trạng thái hiện tên mới, và không có hộp UAC.
3. **Given** người dùng gõ tên có dấu hoặc khoảng trắng như "Máy của An", **When** gõ, **Then** launcher gợi ý tên hợp lệ "may-cua-an" và cho dùng gợi ý bằng một cú bấm.
4. **Given** tên không hợp lệ (rỗng, quá 63 ký tự, có ký tự ngoài chữ không dấu, số, gạch ngang, hoặc bắt đầu/kết thúc bằng gạch ngang), **When** gõ, **Then** nút "Lưu" bị khoá và hiện rõ điều kiện chưa đạt.
5. **Given** một máy khác trong mạng đã dùng tên này, **When** bấm "Lưu", **Then** launcher báo "Tên này đã có máy khác dùng. Hãy chọn tên khác" và không đổi.
6. **Given** máy chưa kết nối mạng công ty, **When** mở thẻ, **Then** thẻ bị vô hiệu kèm "Cần kết nối mạng công ty để đổi tên trong mạng".

---

### User Story 2 - Đổi tên máy Windows (Priority: P2)

Người dùng muốn chính tên Windows cũng dễ hiểu. Ở thẻ "Tên máy Windows" (có biểu tượng khiên quản trị), họ gõ tên mới, bấm "Đổi tên máy". Windows hiện hộp UAC; người dùng đồng ý. Launcher báo đổi tên thành công và hỏi "Khởi động lại ngay" hay "Để sau". Đồng thời launcher đổi luôn tên trong mạng cho khớp.

**Why this priority**: Hữu ích nhưng cần quyền quản trị và khởi động lại, ít người cần; thẻ 1 đã giải quyết phần lớn nhu cầu.

**Independent Test**: Trên máy Windows có quyền quản trị cục bộ, đổi tên thành "KETOAN-AN". Đồng ý UAC, chọn "Để sau": tên trong mạng đổi ngay thành "ketoan-an"; sau khi khởi động lại, Windows mang tên "KETOAN-AN". Huỷ UAC: không có gì thay đổi.

**Acceptance Scenarios**:

1. **Given** thẻ "Tên máy Windows", **When** mở, **Then** thấy tên Windows hiện tại, cảnh báo "Cần quyền quản trị và khởi động lại máy", và ô nhập tên.
2. **Given** người dùng gõ tên, **When** gõ, **Then** launcher kiểm tra ngay theo quy tắc tên Windows: 1–15 ký tự; chỉ chữ cái không dấu, số, gạch ngang; không toàn số; không bắt đầu hoặc kết thúc bằng gạch ngang; nút chỉ bấm được khi hợp lệ.
3. **Given** tên hợp lệ, **When** bấm "Đổi tên máy", **Then** Windows hiện hộp UAC đúng một lần cho thao tác này.
4. **Given** người dùng đồng ý UAC và đổi tên thành công, **When** xong, **Then** launcher hỏi "Tên máy mới có hiệu lực sau khi khởi động lại. Khởi động lại ngay?" với "Khởi động lại ngay" và "Để sau".
5. **Given** đổi tên Windows thành công và máy đang kết nối, **When** xong, **Then** launcher tự đổi tên trong mạng thành dạng chữ thường của tên mới (ví dụ "ketoan-an") mà không cần UAC thêm; nếu tên đó đã bị máy khác dùng thì báo và giữ tên trong mạng cũ.
6. **Given** người dùng chọn "Để sau", **When** chưa khởi động lại, **Then** thẻ hiện "Đang chờ khởi động lại để dùng tên KETOAN-AN"; lần mở launcher sau khởi động lại không còn dòng này.
7. **Given** người dùng chọn "Khởi động lại ngay", **When** bấm, **Then** launcher nhắc lưu công việc đang mở và khởi động lại Windows sau khi người dùng xác nhận lần nữa.
8. **Given** người dùng huỷ hoặc không có quyền quản trị ở hộp UAC, **When** hộp đóng, **Then** launcher báo "Chưa đổi tên máy vì không được cấp quyền quản trị" và không thay đổi gì (kể cả tên trong mạng).

---

### User Story 3 - Đổi tên máy trên Fedora (Priority: P3)

Trên Fedora, thẻ "Tên máy" đổi hostname của hệ thống. Hệ thống hỏi mật khẩu quản trị bằng hộp thoại đồ hoạ; đổi xong có hiệu lực ngay, không cần khởi động lại, và tên trong mạng được đồng bộ.

**Why this priority**: Chỉ chủ server và số ít người dùng Fedora cần.

**Independent Test**: Trên Fedora, đổi tên máy: hộp thoại xác thực đồ hoạ hiện ra; sau khi xác thực, hostname đổi ngay và tên trong mạng khớp theo.

**Acceptance Scenarios**:

1. **Given** launcher trên Fedora, **When** mở thẻ "Tên máy", **Then** quy tắc tên là: 1–63 ký tự; chữ cái không dấu, số, gạch ngang; không bắt đầu/kết thúc bằng gạch ngang; không có cảnh báo khởi động lại.
2. **Given** tên hợp lệ, **When** bấm "Đổi tên máy", **Then** hệ thống hiện hộp thoại xác thực quản trị đồ hoạ; xác thực xong thì hostname đổi ngay và tên trong mạng được đồng bộ như User Story 2.
3. **Given** người dùng huỷ xác thực, **When** hộp đóng, **Then** không có gì thay đổi và launcher báo lý do.

---

### Edge Cases

- Máy Windows đã gia nhập domain công ty (Active Directory): đổi tên cần tài khoản domain; thẻ "Tên máy Windows" bị vô hiệu kèm "Máy này do bộ phận IT quản lý tên. Hãy liên hệ IT". Thẻ "Tên trong mạng" vẫn dùng được.
- Tên mới giống hệt tên hiện tại: nút "Lưu" bị khoá.
- Tên chỉ khác chữ hoa/thường so với tên của máy khác: coi là trùng.
- Đổi tên trong mạng thất bại vì máy chủ không phản hồi: báo lỗi với "Thử lại"; tên cũ giữ nguyên.
- Đổi tên Windows thành công nhưng đồng bộ tên trong mạng thất bại: tên Windows vẫn được báo thành công; thẻ "Tên trong mạng" hiện "Chưa đồng bộ được tên trong mạng" kèm "Thử lại".
- Đang chờ khởi động lại mà người dùng đổi tên Windows thêm lần nữa: cho phép; tên chờ hiệu lực là tên mới nhất.
- Sau khi khởi động lại, phần mềm mạng có thể đặt lại tên trong mạng theo tên Windows mới: kết quả vẫn khớp ý người dùng; launcher kiểm tra và hiện tên thực tế.
- Người dùng gõ tên Windows dài hơn 15 ký tự: không cắt ngầm; báo rõ giới hạn.
- Launcher không có quyền chạy công cụ quản trị (bị chính sách công ty chặn): báo "Không thể yêu cầu quyền quản trị trên máy này".
- Tính năng bị admin tắt trong file cấu hình launcher: mục "Đổi tên" bị ẩn hoàn toàn.

## Requirements *(mandatory)*

### Functional Requirements

**Tên trong mạng**

- **FR-001**: Mục "Đổi tên" MUST có thẻ "Tên trong mạng" hiện tên hiện tại của máy trong mạng công ty và cho nhập tên mới.
- **FR-002**: Launcher MUST kiểm tra tên trong mạng ngay khi gõ: 1–63 ký tự; chỉ chữ cái không dấu, số, gạch ngang; không bắt đầu/kết thúc bằng gạch ngang; khác tên hiện tại.
- **FR-003**: Khi người dùng gõ chữ có dấu, khoảng trắng hoặc ký tự đặc biệt, launcher MUST gợi ý tên hợp lệ (bỏ dấu, chữ thường, thay khoảng trắng bằng gạch ngang, bỏ ký tự không hợp lệ).
- **FR-004**: Đổi tên trong mạng MUST đi qua gateway, chỉ áp dụng cho chính máy đang gọi, không cần quyền quản trị, và có hiệu lực ngay.
- **FR-005**: Launcher MUST từ chối tên đã được máy khác trong mạng dùng (không phân biệt hoa thường) với thông báo rõ ràng.
- **FR-006**: Sau khi đổi, launcher MUST cập nhật tên trên thanh trạng thái và mọi nơi hiển thị tên máy.
- **FR-007**: Khi chưa kết nối mạng công ty, thẻ "Tên trong mạng" MUST bị vô hiệu kèm lý do.

**Tên máy Windows**

- **FR-010**: Mục "Đổi tên" MUST có thẻ "Tên máy Windows" với tên hiện tại, biểu tượng khiên quản trị và cảnh báo cần quyền quản trị và khởi động lại.
- **FR-011**: Launcher MUST kiểm tra tên Windows ngay khi gõ theo quy tắc NetBIOS: 1–15 ký tự; chỉ chữ cái không dấu, số, gạch ngang; không toàn số; không bắt đầu/kết thúc bằng gạch ngang; khác tên hiện tại.
- **FR-012**: Đổi tên Windows MUST được thực hiện bởi công cụ nâng quyền riêng của Polym (một trong ba việc được phép nâng quyền theo constitution II), với đúng một hộp UAC cho mỗi lần đổi; launcher MUST NOT chạy với quyền quản trị.
- **FR-013**: Công cụ nâng quyền MUST tự kiểm tra lại tên theo FR-011 trước khi đổi, không tin dữ liệu từ launcher.
- **FR-014**: Sau khi đổi thành công, launcher MUST hỏi "Khởi động lại ngay" / "Để sau"; "Khởi động lại ngay" MUST yêu cầu xác nhận lần hai và nhắc lưu công việc.
- **FR-015**: Sau khi đổi tên Windows thành công và đang kết nối, launcher MUST tự đổi tên trong mạng thành dạng chữ thường của tên Windows mới theo FR-004/FR-005; thất bại thì báo riêng và cho "Thử lại".
- **FR-016**: Khi đang chờ khởi động lại, thẻ MUST hiện tên đang chờ hiệu lực; trạng thái này MUST mất sau khi Windows đã dùng tên mới.
- **FR-017**: Huỷ UAC, không có quyền quản trị, hoặc đổi tên thất bại MUST NOT thay đổi gì (kể cả tên trong mạng) và MUST hiện lý do bằng tiếng Việt.
- **FR-018**: Trên máy đã gia nhập domain, thẻ "Tên máy Windows" MUST bị vô hiệu kèm hướng dẫn liên hệ IT.

**Fedora**

- **FR-020**: Trên Fedora, thẻ "Tên máy" MUST đổi hostname hệ thống qua hộp thoại xác thực quản trị đồ hoạ của hệ thống, với quy tắc 1–63 ký tự (chữ không dấu, số, gạch ngang, không bắt đầu/kết thúc bằng gạch ngang), có hiệu lực ngay, không hỏi khởi động lại, rồi đồng bộ tên trong mạng như FR-015.

**Chung**

- **FR-030**: Mục "Đổi tên" MUST hiện hoặc ẩn theo cờ tính năng đổi tên trong file cấu hình launcher.
- **FR-031**: Mọi lỗi MUST có câu giải thích tiếng Việt, "Thử lại" khi phù hợp, và "Copy thông tin gửi admin".
- **FR-032**: Log MUST ghi mỗi lần đổi tên (loại, tên cũ, tên mới, kết quả, mã lỗi).

### Key Entities

- **Tên trong mạng**: tên peer của máy trong mạng công ty; duy nhất trong mạng (không phân biệt hoa thường).
- **Tên máy hệ điều hành**: tên Windows (NetBIOS) hoặc hostname Fedora; tên hiện tại và tên đang chờ hiệu lực (Windows).
- **Yêu cầu đổi tên**: loại (mạng / hệ điều hành), tên mới, kết quả, có cần khởi động lại không.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Người dùng đổi được tên trong mạng trong dưới 30 giây, không có hộp quản trị nào, và đồng nghiệp thấy tên mới trong danh bạ trong vòng 1 phút.
- **SC-002**: 100% tên không hợp lệ bị chặn trước khi gửi đi (kiểm bằng bộ test quy tắc tên mạng và NetBIOS).
- **SC-003**: Mỗi lần đổi tên Windows hiện đúng một hộp UAC; 100% lần huỷ UAC không để lại thay đổi nào.
- **SC-004**: Sau khi đổi tên Windows và khởi động lại, tên trong mạng khớp tên Windows (dạng chữ thường) ở ít nhất 95% lần, trừ khi tên đó đã có máy khác dùng.
- **SC-005**: 90% người dùng thử nghiệm đổi được tên trong mạng ở lần thử đầu mà không hỏi ai.

## Assumptions

- Gateway cung cấp đổi tên peer cho chính máy gọi (`specs/001-polym-gateway-server` User Story 7, FR-026, cùng quy tắc 1–63 ký tự). Kiểm tra tên trùng trong mạng cần gateway hỗ trợ (từ chối tên trùng); chưa có trong spec 001 và phải bổ sung khi plan.
- Công cụ nâng quyền `polym-helper` (D2) đã được cài cùng launcher; đổi tên máy là một trong đúng ba lệnh nó được phép chạy.
- Người dùng có quyền quản trị cục bộ trên máy để đồng ý UAC; nếu không, chỉ thẻ "Tên trong mạng" dùng được.
- Đổi tên trong mạng không ảnh hưởng ổ mạng (ổ trỏ tới tên của máy chủ, không phải máy người dùng) và không ngắt kết nối.
- Hành vi của NetBird client khi hostname đổi (có tự cập nhật tên peer hay không) chưa được kiểm chứng; launcher luôn hiện tên thực tế lấy từ mạng sau khi khởi động lại. Cần kiểm tra khi test E2E.
- Máy đã gia nhập domain nằm ngoài phạm vi đổi tên Windows.
- Trên Fedora, đổi hostname qua hộp thoại xác thực của hệ thống (`pkexec`) có sẵn trong bản desktop.
