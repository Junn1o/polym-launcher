# Feature Specification: Ổ mạng tự động

**Feature Branch**: `004-network-drives`

**Created**: 2026-12-06

**Updated**: 2026-12-09 (khớp contract `GET /smb-credential` và kết quả spike S5)

**Status**: Draft

**Input**: User description: "Sau khi kết nối, launcher lấy credential Samba chung từ gateway, lưu vào Credential Manager, map 3 ổ (share rw, release ro, tool ro) theo tên DNS NetBird của server, thêm host vào zone Intranet, tự map lại mỗi lần mở. Có màn Ổ mạng để xem trạng thái, mở, kết nối lại, đổi ký tự ổ. Lỗi SMB được dịch ra tiếng Việt."

Tài liệu tham chiếu: `docs/design.md` (mục 3.1, 3.7, 5.2, D10), `docs/spikes.md` (S5), `specs/001-polym-gateway-server/spec.md` (User Story 2, 4), `specs/001-polym-gateway-server/contracts/private-api.md` (`GET /smb-credential`), `.specify/memory/constitution.md`.

Ghi chú: mô tả gốc nói gắn ổ "theo tên DNS NetBird". Spike S5 cho thấy tên đó không phân giải được trên mọi máy (DNS của mạng công ty có thể bị tắt hoặc bị phần mềm khác ghi đè), nên spec này gắn ổ theo địa chỉ IP của máy chủ trong mạng công ty.

## Clarifications

### Session 2026-12-09

- Q: Trên Fedora, 004 làm gì với ba ổ mạng? → A: 004 chỉ làm Windows; Fedora ẩn màn "Ổ mạng", ghi rõ chưa hỗ trợ, làm ở feature sau.
- Q: Gỡ cài đặt launcher có tự dọn ổ, mật khẩu ổ mạng và mục Intranet không? → A: Có, dọn cả ba, chỉ những gì launcher đã thêm.
- Q: Màn "Ổ mạng" đặt ở đâu, có cần màn "Cài đặt" riêng không? → A: Thêm mục "Ổ mạng" vào thanh điều hướng cạnh Trang chủ và Tài khoản; đổi ký tự ổ chỉ ở màn này; không làm màn Cài đặt.

## User Scenarios & Testing *(mandatory)*

Người dùng là nhân viên không rành máy tính. Họ cần ba ổ đĩa của công ty hiện trong "This PC" như ổ thường:

| Ổ mặc định | Nội dung | Quyền |
|---|---|---|
| `P:` | Share: trao đổi file chung, tự dọn file cũ | đọc và ghi |
| `R:` | Release: bản cài đặt, bản cập nhật | chỉ đọc |
| `T:` | Tool: công cụ chạy trực tiếp | chỉ đọc |

### User Story 1 - Ổ mạng tự có sau khi kết nối (Priority: P1)

Lần đầu máy kết nối mạng công ty, launcher tự lấy thông tin đăng nhập ổ mạng từ máy chủ, cất vào kho bí mật của Windows và gắn ba ổ P:, R:, T:. Người dùng mở "This PC" là thấy ba ổ, không phải nhập gì. Mở tool hoặc file từ ổ mạng không bị Windows cảnh báo bảo mật.

**Why this priority**: Ổ mạng là nơi chứa tool, bản cập nhật và file trao đổi; tính năng chạy tool và cập nhật phụ thuộc vào nó. Đây là bước ④ của wizard lần đầu.

**Independent Test**: Trên máy vừa kết nối lần đầu, kiểm tra ba ổ hiện trong "This PC" với đúng nhãn; ghi được file vào P:, không ghi được vào R: và T:; mở một file `.bat` trên T: không hiện cảnh báo "Open File – Security Warning".

**Acceptance Scenarios**:

1. **Given** máy vừa kết nối mạng công ty và chưa có ổ nào, **When** launcher chạy bước ổ mạng, **Then** ba ổ P:, R:, T: được gắn tới máy chủ theo địa chỉ IP của nó trong mạng công ty, với nhãn "Polym Share", "Polym Release", "Polym Tool".
2. **Given** ba ổ đã gắn, **When** người dùng chép file vào P:, **Then** thành công; **When** chép vào R: hoặc T:, **Then** Windows báo không có quyền ghi.
3. **Given** ba ổ đã gắn, **When** người dùng mở một chương trình hoặc file script trên T:, **Then** Windows không hiện hộp cảnh báo bảo mật cho file mạng.
4. **Given** ổ được gắn, **When** người dùng khởi động lại Windows và mở launcher, **Then** ba ổ vẫn có và dùng được sau khi mạng công ty kết nối.
5. **Given** việc gắn ổ đang chạy, **When** người dùng nhìn thanh dưới cùng, **Then** thấy trạng thái "Ổ P: R: T: ✓" khi xong, hoặc biểu tượng cảnh báo trên ổ bị lỗi.
6. **Given** việc gắn ổ không cần quyền quản trị, **When** launcher gắn ổ, **Then** không có hộp thoại UAC nào hiện ra và ổ hiển thị trong Explorer của chính người dùng.

---

### User Story 2 - Tự sửa ổ mỗi lần mở (Priority: P1)

Mỗi lần mở launcher, và mỗi khi mạng công ty kết nối lại, launcher kiểm tra ba ổ. Ổ nào bị mất, bị ngắt, hoặc trỏ sai chỗ thì được gắn lại lặng lẽ. Nếu mật khẩu ổ mạng trên máy chủ đã đổi, launcher tự lấy mật khẩu mới và gắn lại.

**Why this priority**: Ổ mạng hay bị Windows ngắt sau khi mất mạng hoặc ngủ máy. Người dùng không biết cách gắn lại.

**Independent Test**: Gỡ một ổ bằng tay, đóng và mở lại launcher: ổ được gắn lại. Đổi mật khẩu ổ mạng trên máy chủ (`smb-rotate`), mở lại launcher: ổ vẫn dùng được, không hỏi gì.

**Acceptance Scenarios**:

1. **Given** ổ R: bị gỡ, **When** mở launcher sau khi đã kết nối, **Then** R: được gắn lại, P: và T: không bị đụng tới.
2. **Given** máy mất mạng công ty rồi kết nối lại, **When** kết nối trở lại, **Then** launcher kiểm tra và gắn lại ổ bị ngắt trong vòng 30 giây.
3. **Given** admin vừa đổi mật khẩu ổ mạng, **When** launcher gắn ổ và bị từ chối vì sai thông tin đăng nhập, **Then** launcher lấy thông tin mới từ máy chủ, cập nhật kho bí mật, và thử lại đúng một lần.
4. **Given** máy chưa kết nối mạng công ty, **When** mở launcher, **Then** launcher không cố gắn ổ (tránh lỗi dồn dập) và hiện ổ ở trạng thái "Chờ kết nối mạng".
5. **Given** ba ổ đều đang hoạt động đúng, **When** mở launcher, **Then** launcher không gỡ hay gắn lại gì.

---

### User Story 3 - Màn "Ổ mạng" để xem và xử lý (Priority: P2)

Người dùng mở mục "Ổ mạng" trên thanh điều hướng để xem trạng thái từng ổ, mở ổ trong Explorer, bấm "Kết nối lại" khi ổ lỗi, và đổi ký tự ổ nếu bị trùng với ổ khác của họ (ví dụ USB đã dùng P:).

**Why this priority**: Phần lớn thời gian ổ tự hoạt động (User Story 1, 2); màn này dành cho lúc có sự cố hoặc nhu cầu riêng.

**Independent Test**: Mở màn Ổ mạng, kiểm tra trạng thái ba ổ đúng thực tế; bấm "Mở" thì Explorer mở đúng ổ; đổi T: sang Y:, kiểm tra T: biến mất, Y: hoạt động, và lựa chọn được nhớ sau khi mở lại launcher.

**Acceptance Scenarios**:

1. **Given** màn "Ổ mạng" mở, **When** hiển thị, **Then** mỗi ổ là một thẻ với: ký tự ổ, tên ("Share", "Release", "Tool"), quyền ("Đọc và ghi" / "Chỉ đọc"), trạng thái ("Đã kết nối", "Đang kết nối", "Chờ kết nối mạng", "Lỗi" kèm lý do), và các nút "Mở", "Kết nối lại".
2. **Given** ổ đã kết nối, **When** bấm "Mở", **Then** Explorer mở ở thư mục gốc của ổ đó.
3. **Given** ổ đang lỗi, **When** bấm "Kết nối lại", **Then** launcher gỡ và gắn lại riêng ổ đó, cập nhật trạng thái.
4. **Given** người dùng chọn "Đổi ký tự ổ" cho T:, **When** danh sách hiện, **Then** chỉ gồm các ký tự đang trống trên máy; chọn Y: thì T: được gỡ, Y: được gắn, nhãn giữ nguyên, và lựa chọn được lưu cho các lần sau.
5. **Given** có nút "Kết nối lại tất cả", **When** bấm, **Then** cả ba ổ được kiểm tra và sửa như User Story 2.

---

### User Story 4 - Thông báo lỗi dễ hiểu (Priority: P2)

Khi gắn ổ thất bại, người dùng thấy một câu tiếng Việt nói rõ chuyện gì xảy ra và nên làm gì, thay vì mã lỗi của Windows.

**Why this priority**: Người dùng không đọc được lỗi Windows; admin cần lý do rõ để hỗ trợ từ xa.

**Independent Test**: Gây từng loại lỗi (máy chủ tắt Samba, sai mật khẩu, ký tự ổ đã bị chiếm, mất mạng công ty) và kiểm tra mỗi lỗi hiện đúng thông báo tiếng Việt, kèm "Thử lại" và "Copy thông tin gửi admin".

**Acceptance Scenarios**:

1. **Given** máy chủ ổ mạng không phản hồi, **When** gắn ổ thất bại, **Then** hiện "Không tới được máy chủ ổ mạng. Kiểm tra kết nối mạng công ty rồi thử lại".
2. **Given** thông tin đăng nhập ổ mạng sai ngay cả sau khi đã lấy lại, **When** gắn ổ thất bại, **Then** hiện "Máy chủ từ chối đăng nhập ổ mạng. Hãy báo admin".
3. **Given** ký tự ổ đã bị ổ khác dùng, **When** gắn ổ thất bại, **Then** hiện "Ký tự T: đang được ổ khác dùng" kèm nút "Đổi ký tự ổ".
4. **Given** Windows đang giữ một kết nối khác tới cùng máy chủ bằng tài khoản khác, **When** gắn ổ thất bại, **Then** launcher hiện "Máy đang có kết nối khác tới máy chủ này" kèm nút "Gỡ kết nối cũ và thử lại".
5. **Given** máy không đáp ứng yêu cầu bảo mật của máy chủ (phiên bản giao thức hoặc mã hoá phiên), **When** gắn ổ thất bại, **Then** hiện "Máy này chưa đáp ứng yêu cầu bảo mật của ổ mạng. Hãy báo admin" và đưa chi tiết vào thông tin gửi admin.
6. **Given** bất kỳ lỗi nào ở trên, **When** bấm "Copy thông tin gửi admin", **Then** bản copy có mã lỗi gốc của Windows, ổ bị lỗi, địa chỉ máy chủ, version launcher và 50 dòng log cuối, không chứa mật khẩu ổ mạng.

---

### Edge Cases

- Ký tự mặc định (P:, R:, T:) đã bị USB, ổ cứng hoặc ổ mạng khác chiếm từ trước: không gỡ ổ của người dùng; đánh dấu ổ Polym đó là lỗi "trùng ký tự" và gợi ý đổi ký tự.
- Ổ Polym đã được gắn bằng tay ở một ký tự khác (ví dụ Z: trỏ tới share): coi là ổ không do launcher quản lý, không đụng tới; vẫn gắn ở ký tự đã cấu hình.
- Ký tự đã cấu hình đang trỏ tới một máy chủ cũ hoặc thư mục khác của Polym: gỡ và gắn lại đúng đích.
- Người dùng gỡ ổ trong Explorer khi launcher đang chạy: lần kiểm tra kế tiếp (mở lại hoặc kết nối lại mạng) gắn lại.
- Ổ đang có file mở khi cần gắn lại hoặc đổi ký tự: hỏi "Có file đang mở trên ổ T:. Đóng các file đó rồi thử lại", không ép gỡ.
- Máy chủ chưa phản hồi ngay sau khi kết nối (đường mạng tới máy chủ chưa thông): thử lại vài lần trong 30 giây trước khi báo lỗi.
- Địa chỉ IP máy chủ mà gateway trả về khác lần trước: gắn lại ba ổ tới địa chỉ mới, chuyển thông tin đăng nhập sang địa chỉ mới, đưa địa chỉ mới vào vùng Intranet và gỡ địa chỉ cũ mà launcher đã thêm.
- Máy không phân giải được tên máy chủ trong mạng công ty: không ảnh hưởng, vì ổ gắn theo địa chỉ IP.
- Người dùng hoặc chính sách công ty đã tự thêm mục vào vùng Intranet: launcher không sửa hay xoá các mục đó.
- Hai người dùng Windows trên cùng máy: mỗi người có ổ và thông tin đăng nhập riêng trong phiên của mình.
- Máy chạy launcher ở chế độ quản trị (bị chạy "Run as administrator"): không gắn ổ (ổ gắn từ phiên quản trị không hiện trong Explorer của người dùng); báo người dùng đóng và mở lại launcher bình thường.
- Máy ngủ rồi thức dậy: nếu mạng công ty bị ngắt rồi kết nối lại, ổ được kiểm tra lại như User Story 2. Nếu mạng không bị ngắt, Windows tự nối lại ổ; ổ nào vẫn lỗi thì người dùng bấm "Kết nối lại".
- Lấy thông tin đăng nhập ổ mạng từ máy chủ thất bại: giữ thông tin cũ trong kho bí mật nếu có và vẫn thử gắn; báo lỗi chỉ khi gắn thất bại.
- Fedora: launcher không gắn ổ, không lấy thông tin đăng nhập ổ mạng, ẩn màn và thẻ "Ổ mạng"; xem FR-040.

## Requirements *(mandatory)*

### Functional Requirements

**Thông tin đăng nhập**

- **FR-001**: Khi đã kết nối mạng công ty, launcher MUST lấy thông tin đăng nhập ổ mạng chung (địa chỉ IP máy chủ trong mạng công ty, tên máy chủ, tài khoản, mật khẩu) từ gateway qua kênh trong mạng công ty.
- **FR-002**: Launcher MUST lưu thông tin đăng nhập vào kho bí mật của hệ điều hành, gắn với địa chỉ IP máy chủ, và cập nhật khi thông tin thay đổi; MUST NOT lưu mật khẩu ở file, log, cấu hình, hay thông tin gửi admin.
- **FR-003**: Khi gắn ổ bị từ chối vì sai thông tin đăng nhập, launcher MUST lấy lại thông tin từ gateway và thử lại đúng một lần trước khi báo lỗi.

**Gắn ổ**

- **FR-010**: Launcher MUST gắn ba ổ tới ba thư mục chia sẻ của máy chủ: share (mặc định P:), release (mặc định R:), tool (mặc định T:), theo địa chỉ IP máy chủ trong mạng công ty mà gateway trả về. Launcher MUST NOT phụ thuộc vào việc tên máy chủ phân giải được trên máy người dùng.
- **FR-011**: Ổ MUST được gắn trong phiên của người dùng hiện tại, không cần quyền quản trị, không hiện UAC, và hiện trong Explorer của người dùng đó.
- **FR-012**: Ổ MUST được gắn bền vững qua khởi động lại Windows, với nhãn hiển thị "Polym Share", "Polym Release", "Polym Tool".
- **FR-013**: Launcher MUST đưa đúng một địa chỉ IP của máy chủ ổ mạng (không phải một dải, không phải tên miền) vào vùng tin cậy nội bộ (Intranet) của người dùng hiện tại, không cần quyền quản trị, để mở chương trình hoặc script trên ổ không bị cảnh báo bảo mật. Launcher MUST NOT hạ mức tin cậy của bất kỳ vùng nào khác, MUST NOT sửa hay xoá mục vùng không do launcher thêm, và MUST gỡ mục đã thêm khi địa chỉ máy chủ đổi.
- **FR-014**: Launcher MUST kiểm tra và sửa ổ khi: mở launcher, mạng công ty chuyển sang đã kết nối, và khi người dùng bấm "Kết nối lại". Chỉ ổ bị mất, ngắt, hoặc trỏ sai đích mới bị gắn lại.
- **FR-015**: Launcher MUST NOT cố gắn ổ khi chưa kết nối mạng công ty; ổ hiện trạng thái "Chờ kết nối mạng".
- **FR-015a** (tạm tắt 2026-12-09: gỡ ổ còn file mở khi mất mạng làm Explorer treo ~45 giây; code giữ lại, `offline_grace: None`): Mất mạng công ty liên tục 10 giây thì launcher MUST tạm gỡ các ổ do launcher gắn (không ép; ổ còn file mở thì giữ), để Explorer không treo vì ổ chết. Khi kết nối lại, ổ được gắn mới. Mất mạng ngắn hơn 10 giây thì không gỡ gì.
- **FR-016**: Launcher MUST NOT gỡ hay ghi đè ổ không do launcher quản lý (USB, ổ cứng, ổ mạng khác, ổ Polym gắn tay ở ký tự khác). Ngoại lệ: khi người dùng bấm "Gỡ kết nối cũ và thử lại" (User Story 4, kịch bản 4), launcher gỡ mọi kết nối tới máy chủ ổ mạng, kể cả kết nối gắn tay.
- **FR-017**: Khi máy chủ chưa phản hồi ngay sau khi kết nối, launcher MUST thử lại trong tối đa 30 giây trước khi báo lỗi.
- **FR-018**: Khi gỡ cài đặt launcher, bộ gỡ cài đặt MUST gỡ các ổ do launcher quản lý, xoá thông tin đăng nhập ổ mạng khỏi kho bí mật, và gỡ mục vùng Intranet launcher đã thêm; MUST NOT đụng tới ổ, thông tin đăng nhập hay mục vùng không do launcher thêm. Gỡ cài đặt không bị chặn nếu bước dọn lỗi (ví dụ ổ có file đang mở); lỗi được bỏ qua.

**Màn "Ổ mạng"**

- **FR-020**: Màn "Ổ mạng" MUST mở từ mục "Ổ mạng" trên thanh điều hướng (cạnh Trang chủ, Tài khoản), và MUST hiện một thẻ cho mỗi ổ với ký tự, tên, quyền, trạng thái (Đã kết nối / Đang kết nối / Chờ kết nối mạng / Lỗi + lý do) và nút "Mở", "Kết nối lại"; cùng nút "Kết nối lại tất cả".
- **FR-021**: "Mở" MUST mở Explorer tại gốc ổ.
- **FR-022**: "Đổi ký tự ổ" MUST chỉ cho chọn ký tự đang trống, gỡ ký tự cũ, gắn ký tự mới, và lưu lựa chọn. Đổi ký tự ổ chỉ có ở màn "Ổ mạng".
- **FR-023**: Khi ổ có file đang mở, đổi ký tự hoặc gắn lại MUST NOT ép gỡ; launcher hiện hướng dẫn đóng file rồi thử lại.
- **FR-024**: Thanh dưới cùng của launcher MUST tóm tắt trạng thái ổ ("Ổ P: R: T: ✓" hoặc đánh dấu ổ lỗi); thẻ "Ổ mạng" ở Trang chủ hiện cùng thông tin.

**Lỗi**

- **FR-030**: Launcher MUST dịch lỗi gắn ổ thành thông báo tiếng Việt theo nhóm: không tới được máy chủ; sai thông tin đăng nhập; ký tự ổ bị chiếm; đã có kết nối khác tới máy chủ bằng tài khoản khác (kèm thao tác gỡ kết nối cũ); không đáp ứng yêu cầu bảo mật (giao thức/mã hoá phiên); không có quyền; lỗi khác.
- **FR-031**: Mọi lỗi MUST có "Thử lại" và "Copy thông tin gửi admin" (mã lỗi gốc, ổ, địa chỉ máy chủ, version launcher, 50 dòng log cuối, không chứa mật khẩu).
- **FR-032**: Log MUST ghi mỗi lần kiểm tra/gắn/gỡ ổ với kết quả và mã lỗi gốc.

**Fedora**

- **FR-040**: Trên Fedora, launcher MUST NOT lấy thông tin đăng nhập ổ mạng hay gắn ổ, và MUST ẩn màn "Ổ mạng", thẻ "Ổ mạng" ở Trang chủ và phần ổ trên thanh dưới cùng. Ẩn có chủ đích theo hiến chương IX; truy cập share trên Fedora làm ở feature sau.

### Key Entities

- **Ổ Polym**: loại (share/release/tool), ký tự ổ đã cấu hình, đích trên máy chủ, quyền (đọc-ghi / chỉ đọc), nhãn, trạng thái, lỗi gần nhất.
- **Thông tin đăng nhập ổ mạng**: địa chỉ IP máy chủ trong mạng công ty (dùng để gắn ổ), tên máy chủ (chỉ để hiển thị và chẩn đoán), tài khoản chung, mật khẩu (chỉ trong kho bí mật).
- **Mục vùng Intranet do launcher thêm**: địa chỉ IP máy chủ đã đưa vào vùng Intranet, để gỡ khi địa chỉ đổi hoặc khi gỡ cài đặt.
- **Cấu hình ký tự ổ**: ký tự cho từng loại ổ, mặc định P:, R:, T:.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Ba ổ sẵn sàng trong dưới 30 giây sau khi máy kết nối mạng công ty lần đầu, không cần người dùng thao tác, khi máy chủ phản hồi bình thường (lúc máy chủ chậm, thời gian thử lại theo FR-017 tính thêm).
- **SC-002**: Trên ít nhất 95% lần mở launcher (đã kết nối), ba ổ ở trạng thái dùng được mà người dùng không phải bấm gì.
- **SC-003**: Sau khi admin đổi mật khẩu ổ mạng, 100% máy tự dùng được ổ ở lần mở launcher tiếp theo, không cần hỗ trợ.
- **SC-004**: 100% nhóm lỗi đã liệt kê hiện thông báo tiếng Việt cụ thể, không hiện mã lỗi thô cho người dùng (kiểm bằng bộ test).
- **SC-005**: 0 lần mở tool/script từ ổ tool bị Windows cảnh báo bảo mật ("Open File – Security Warning") trên Windows 10 và 11, khi ổ gắn theo địa chỉ IP.
- **SC-006**: 0 lần mật khẩu ổ mạng xuất hiện trong log hoặc thông tin gửi admin (kiểm bằng quét trong test).
- **SC-007**: Số yêu cầu hỗ trợ "mất ổ mạng" gửi tới admin giảm ít nhất 80% so với gắn ổ thủ công.

## Assumptions

- Máy chủ ổ mạng chạy theo `specs/001-polym-gateway-server` (User Story 2): ba share `polym-share` (đọc-ghi), `polym-release`, `polym-tool` (chỉ đọc), một tài khoản chung, chỉ phục vụ trong mạng công ty, bắt buộc SMB3 và mã hoá phiên (bảo đảm toàn vẹn thay cho ký gói). Quyền đọc/ghi do máy chủ thực thi; launcher chỉ hiển thị.
- Gateway cung cấp thông tin đăng nhập ổ mạng qua kênh trong mạng (`specs/001-polym-gateway-server` FR-024, contract `GET /smb-credential`): tên máy chủ dạng `<tên peer>.<domain DNS mạng NetBird>`, địa chỉ IP máy chủ trong mạng công ty, tài khoản `polym`, mật khẩu hiện hành. Gateway đọc mật khẩu mới mỗi lần hỏi.
- Spike S5 (`docs/spikes.md`, lần chạy 2026-12-06, Windows 11 26H2) đã kiểm phần feature này cần: máy chủ phục vụ ổ mạng qua mạng công ty và chặn từ mạng LAN; gắn ổ theo địa chỉ IP bằng tài khoản `polym` chạy được; phiên dùng SMB 3.1.1 có mã hoá (Windows báo phiên "không ký" vì đã mã hoá, như mong đợi); ghi vào share được, ghi vào release và tool bị từ chối. Tên máy chủ không phân giải được trên máy thử, nên ổ gắn theo IP.
- Chưa kiểm trên Windows 10 22H2 và Windows 11 24H2; việc đo tốc độ chạy tool qua kết nối trực tiếp và qua relay thuộc feature chạy tool (005). Hai việc này không chặn feature này, nhưng SC-005 phải kiểm lại trên Windows 10 khi có máy.
- Mô hình D10: mọi người dùng dùng chung một tài khoản ổ mạng; không phân quyền theo người.
- Ký tự mặc định P:, R:, T:; người dùng tự đổi khi trùng. Launcher không tự chọn ký tự khác khi trùng.
- Địa chỉ IP máy chủ trong mạng công ty hiếm khi đổi; khi đổi, gateway trả địa chỉ mới và launcher xử lý ở lần kiểm tra kế tiếp.
- Việc kết nối mạng công ty và báo trạng thái kết nối thuộc feature kết nối NetBird; feature này nhận sự kiện "đã kết nối / mất kết nối".
- Ngoài phạm vi: ổ mạng trên Fedora (gắn vào thư mục trong home hoặc bookmark trình quản lý file) để feature sau.
