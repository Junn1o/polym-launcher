# Research: Gửi file trực tiếp giữa các máy

Nguồn: `spec.md` (Clarifications 2026-12-11), `docs/design.md` 3.9, `/netbird-docs`
(`about-netbird/ports-and-firewalls.mdx`, `client/block-inbound-connections.mdx`), code hiện có của 001–005.

## R1. Tường lửa Windows cho cổng nhận

- **Decision**: Không tạo quy tắc, không làm `polym-helper.exe`, không UAC. Dựa vào quy tắc `Netbird` của NetBird client.
- **Rationale**: `/netbird-docs` ghi NetBird thêm quy tắc `Netbird`/`Netbird-v6` cho phép inbound tới IP NetBird của
  peer khi client kết nối. Máy dev (client 0.85.0, 2026-12-11): `Netbird` inbound, Protocol Any, LocalIP
  `100.89.0.35/32`, RemoteIP Any, Domain/Private/Public. `wt0` là mạng Public, vẫn nằm trong quy tắc. Chỉ gói đi qua
  đường hầm WireGuard mới tới IP đó, và bộ lọc ACL của NetBird vẫn áp dụng.
- **Hệ quả**:
  - Người dùng bật "Block Inbound Connections" trong NetBird, hoặc policy ACL chặn user → user ở TCP 47800, thì bên
    gửi không kết nối được. Bên gửi báo `P2P_UNREACHABLE` kèm "Gửi vào hộp thư".
  - Hiến chương II không đổi (helper vẫn chưa có lệnh nào trong repo).
- **Alternatives**: helper `firewall-p2p` với UAC lần đầu (Q1 ban đầu); helper chỉ khi thiếu quy tắc. Bỏ vì thêm
  binary đặc quyền và bộ cài phải đóng gói nó, trong khi quy tắc đã có sẵn.

## R2. Máy chủ nhận file trong launcher

- **Decision**: `hyper` 1 (features `server`, `http1`) + `hyper-util` (`tokio`), trong `polym-core::transfer`.
  `tokio::net::TcpListener` bind `<IP NetBird>:47800`. Kiểm IP nguồn ngay sau `accept`, trước khi đọc HTTP: ngoài
  dải thì đóng socket.
- **Dải**: `100.64.0.0/10` (dải CGNAT NetBird cấp IP). Không đọc prefix từ `netbird status`: `Snapshot` chỉ mang IP
  không có prefix, và người gửi còn phải khớp một peer trong danh bạ (R3), nên dải hẹp hơn không thêm bảo vệ.
- **Vòng đời**: listener chạy khi đồng thời (a) Windows, (b) cờ `send_file` bật, (c) "Nhận file" bật,
  (d) `Snapshot` là `Connected` và có IP NetBird. IP đổi thì bind lại. Điều kiện nào mất thì đóng listener; các
  lần truyền đang chạy vẫn chạy tiếp (edge case "tắt Nhận file khi đang nhận").
- **Lỗi bind**: `AddrInUse` → `P2P_PORT_BUSY`, "Nhận file" về tắt (FR-010a).
- **Rationale**: `reqwest` 0.12 đã kéo `hyper` 1, nên bật thêm phía server chỉ tốn ít. Dùng HTTP thì có sẵn
  `HEAD`/`Content-Range` cho resume đúng như design 3.9. Bên gửi dùng `reqwest` có sẵn (thêm feature `stream`).
- **Alternatives**: `axum` (nặng hơn cho 4 route); TCP tự đóng khung (tự viết resume, mã lỗi, phiên bản).

## R3. Danh tính người gửi

- **Decision**: máy nhận tra IP nguồn trong danh bạ `GET /peers` của gateway (cache ≤ 30 s, không thấy thì tải lại
  một lần). Vẫn không thấy thì trả 403 `UNKNOWN_SENDER`, không hiện popup (FR-013). Popup hiện `user_name`,
  `peer_name` lấy từ danh bạ; offer không có trường tên người gửi.
- **Lần truyền**: `transfer_id` là UUID v4. `PUT`/`HEAD`/`DELETE` chỉ nhận từ đúng IP của offer; "Gửi tiếp" sau
  khởi động lại so theo `peer_id` (IP có thể đổi).
- **Rationale**: hiến chương IV. Tên tự khai bị bỏ qua, nên khai giả không có tác dụng.

## R4. Giao thức

Chi tiết ở [contracts/p2p-protocol.md](./contracts/p2p-protocol.md). Tóm tắt:

- Prefix `/v1`. Bên gửi gặp 404 ở `/v1/offer` thì báo `P2P_OLD_VERSION`.
- `POST /v1/offer` là long-poll tới 60 s chờ người nhận bấm. Bên gửi đặt timeout đọc 75 s.
- Mỗi file truyền tuần tự trong một lần gửi; nhiều lần gửi chạy song song. `PUT` phải bắt đầu đúng ở số byte máy
  nhận đang có (`HEAD`), không khớp thì 409 kèm số đúng.
- Giới hạn: ≤ 1000 file một lần, tên ≤ 255 ký tự, body offer ≤ 1 MiB; tối đa 8 offer đang chờ cùng lúc, quá thì
  503 `BUSY`.

## R5. Mã băm và file thay đổi khi gửi

- **Decision**: `sha2` (mới). Bên gửi băm từng file trước khi gửi offer (UI "Đang chuẩn bị…"), ghi lại `size` +
  `modified`. Lúc đọc để gửi mà `size`/`modified` khác thì file đó lỗi `P2P_FILE_CHANGED`, các file khác đi tiếp
  (FR-025). Bên nhận băm dần khi ghi. Tiếp tục sau khởi động lại thì đọc lại phần đã có để dựng lại trạng thái băm.
- **Rationale**: spec yêu cầu băm khai trong offer. Đọc lại phần đã có tốn vài giây với file 2 GB, đơn giản hơn
  lưu trạng thái băm giữa chừng.
- **Alternatives**: gửi băm cuối luồng (trái spec, không phát hiện file đổi sớm).

## R6. Phần dở và lưu file

- **Decision**: phần dở ở `<thư mục nhận gốc>\.polym-incoming\<transfer_id>\<index>.part` (thư mục ẩn, thuộc tính
  Hidden trên Windows). Thư mục nhận gốc mặc định `Downloads\Polym`; file xong và khớp băm được `rename` sang
  `<gốc>\<người gửi>\<tên>`. Trùng tên thì `tên (1).ext`, `tên (2).ext`… tạo bằng `create_new` để không ghi đè
  (FR-016).
- **Rationale**: cùng ổ đĩa nên `rename` là nguyên tử, không phải chép lại 2 GB. Phần dở không nằm trong thư mục
  người gửi (US2 #4).
- **Dọn**: huỷ, từ chối "Gửi tiếp", lệch băm → xoá ngay; không hoạt động 24 giờ → xoá lúc khởi động và mỗi giờ
  (FR-024).
- **Tên file**: hàm thuần `safe_name`: lấy phần sau `/` hoặc `\` cuối, bỏ ký tự điều khiển, thay `<>:"/\|?*` bằng
  `_`, bỏ `.` và khoảng trắng cuối, tên dành riêng (`CON`, `PRN`, `AUX`, `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, kể
  cả có đuôi) thêm `_` phía trước, rỗng → `file`, cắt còn 200 ký tự giữ đuôi. Thư mục người gửi dùng cùng hàm trên
  `user_name` (rỗng thì phần trước `@` của email).
- **Dung lượng trống**: `GetDiskFreeSpaceExW` trên thư mục nhận, sau trait. Cần ≥ phần còn thiếu + 100 MB, không
  đủ thì 507 `NO_SPACE` (FR-015).

## R7. Lưu trạng thái lần truyền (Clarify Q5)

- **Decision**: mỗi lần truyền chưa xong có một file `%LOCALAPPDATA%\Polym\transfers\<transfer_id>.json` ở cả hai
  bên, ghi lúc tạo và khi đổi trạng thái (không ghi mỗi chunk). Số byte đã nhận lấy từ độ dài file `.part`, không
  lưu.
  - Bên gửi: đường dẫn, size, modified, sha256 từng file; `peer_id`, tên người nhận; thời điểm hoạt động cuối.
  - Bên nhận: `peer_id` và tên người gửi; danh sách file; thư mục nhận gốc lúc chấp nhận.
- **Khởi động lại**: bản ghi chưa quá 24 giờ hiện "gián đoạn"; bên gửi có "Gửi tiếp". "Gửi tiếp" gửi offer có
  `resume_of`. Máy nhận tìm bản ghi, kiểm `peer_id` của người gửi, hiện popup "An muốn gửi tiếp…", chấp nhận thì
  trả số byte đã có từng file. Không còn bản ghi thì xử lý như offer mới.
- **Tự nối lại trong 5 phút**: bên gửi thử lại sau 2, 4, 8, 16, 30, 30… s, mỗi lần `HEAD` lấy vị trí. Quá 5 phút từ
  lần lỗi đầu → `Interrupted` (FR-023). Bên nhận không nhận gì trong 5 phút → `Interrupted`.

## R8. Danh bạ, presence, danh sách user

- **Decision**:
  - `GET /peers`, `POST /presence` của gateway đã có (001 US6, TTL 90 s). Launcher báo presence mỗi 30 s khi
    listener chạy, gửi `receiving=false` một lần khi tắt.
  - Danh bạ chỉ tải khi mở mục "Gửi file" (30 s và nút "Làm mới") hoặc khi cần tra người gửi, không poll nền.
  - **Mới**: `GET /users` trên gateway private ([contracts/gateway-users.md](./contracts/gateway-users.md)): user
    không pending, không bị khoá, không phải service user, trừ người gọi. Dùng cùng `IdentityCache`.
  - `AccountInfo` của core thêm `user_id` (đã có trong `/me`).
- **Rationale**: tái dùng cache và route sẵn có. Không cần PAT ở launcher (hiến chương III).

## R9. Hộp thư (Clarify Q4)

- **Decision**: thư mục `<P:>\_inbox\<user_id>\<batch>\`, `batch` = `YYYYMMDDTHHMMSSZ-<8 hex>`. Mỗi lần gửi:
  1. Tạo thư mục batch (tạo luôn `_inbox\<user_id>` nếu chưa có).
  2. Chép từng file bằng đọc/ghi luồng, băm trong lúc chép. Không dùng `CopyFile`: nó giữ ngày sửa cũ, cron xoá
     theo `-mtime +30` sẽ xoá file cũ ngay đêm đó.
  3. Ghi `polym-meta.json` cuối cùng (ghi `.tmp` rồi rename). Chỉ batch có meta mới được tính là có.
- **Đọc**: khi ổ share `Connected` (lúc mở launcher và khi ổ nối lại) và mỗi 5 phút, quét
  `_inbox\<user_id>\*\polym-meta.json`; mọi thao tác ổ mạng chạy ngoài luồng async, timeout 10 s (bài học 004/005).
  "Lưu về máy": chép về thư mục nhận, kiểm băm, xoá file nguồn; xong hết thì xoá meta và thư mục batch. File nguồn
  đã mất (máy khác của cùng user đã lấy) thì bỏ qua không báo lỗi. Lệch băm thì giữ trong hộp thư, báo
  `INBOX_HASH_MISMATCH`.
- **Danh tính trong meta**: bên gửi tự ghi (`user_id`, tên, email). Ổ share dùng một tài khoản chung nên meta giả
  được. Đây là rủi ro đã chấp nhận (D10/D14, spec Assumptions); UI ghi "từ An (qua hộp thư)".
- **Hạn**: cron `_inbox` mặc định 30 ngày (001 FR-055). Spec đã sửa từ 7 thành 30 cho khớp.

## R10. Popup nhận file

- **Decision**: không mở cửa sổ thứ hai. Offer tới thì:
  - Dựng lại cửa sổ chính nếu đang chạy nền (cùng đường với "Mở Polym" trên khay).
  - Đặt `always_on_top` trong lúc còn offer chờ, `request_user_attention`.
  - Hiện hộp thoại `OfferDialog` (xếp chồng nếu nhiều offer, mỗi offer đếm ngược riêng).
  - Gửi thêm một toast.
- **Rationale**: `tauri-plugin-notification` trên Windows desktop không có nút hành động, nên toast không thay được
  popup. Cửa sổ thứ hai tốn thêm một WebView. Hết 60 s, core tự từ chối dù UI không hiện được (màn khoá).
- **Chưa xác minh**: cửa sổ dựng lại có nổi lên trên khi người dùng đang ở app khác (Windows chặn lấy focus). Có
  fallback: toast + nháy taskbar.

## R11. Chọn file, kéo-thả, thư mục nhận

- **Decision**: `tauri-plugin-dialog` 2 (mới) cho "Chọn file" (nhiều file) và chọn thư mục nhận. Kéo-thả dùng sự
  kiện `onDragDropEvent` của Tauri (có đường dẫn thật); HTML5 drop không có đường dẫn. Phần tử là thư mục thì báo
  "Hãy nén thư mục thành file .zip rồi gửi" (FR-020).
- **"Cài đặt"**: launcher không có màn Cài đặt riêng. Công tắc "Nhận file" và "Thư mục lưu file nhận" đặt ở đầu
  mục "Gửi file", và thêm công tắc "Nhận file" cạnh "Chạy nền khi đóng cửa sổ" ở Trang chủ.
- **settings.json**: thêm `receive_files` (mặc định `false`), `receive_dir` (rỗng = `Downloads\Polym`),
  `receive_invite_dismissed` (FR-012a).

## R12. Biểu tượng khay khi đang nhận (FR-012)

- **Decision**: khay đã có sẵn. Khi listener chạy, đổi tooltip thành "Polym — đang nhận file" và đổi icon sang bản có
  chấm xanh; khi tắt thì trả về như cũ.
- **Rationale**: không thêm icon khay thứ hai.

## R13. Tiến trình, lịch sử, log

- **Tiến trình**: core phát `TransfersView` tối đa 4 lần/giây. Tốc độ là trung bình 5 s gần nhất; thời gian còn lại
  = phần còn lại / tốc độ.
- **Lịch sử**: `%LOCALAPPDATA%\Polym\transfers\history.json`, ghi lại cả file khi thêm mục, tối đa 500 mục hoặc
  90 ngày (FR-040). "Mở thư mục" dùng `tauri-plugin-opener` (`reveal_item_in_dir`); file mất thì báo
  "File không còn ở vị trí cũ".
- **Log**: target `polym_core::transfer`: người kia, số file, tổng dung lượng, kết quả, mã lỗi. Không ghi tên file
  hay nội dung (FR-042).

## R14. Fedora (Clarify Q2)

- Không chạy listener, presence, quét hộp thư. `TransfersView.supported = false`, UI ẩn mục "Gửi file" và công tắc
  ở Trang chủ (hiến chương IX).

## R15. Kích thước và RAM

- Dependency mới: `hyper` features server/http1, `hyper-util`, `sha2`, `reqwest` feature `stream`,
  `tauri-plugin-dialog`. Ước tính bộ cài +0,3–0,6 MiB (hiện 4,19 MiB, ngưỡng 15 MB). Đo trong E2E.
- Bộ đệm 256 KiB mỗi luồng; tối đa 8 offer chờ. Lúc không gửi gì, RAM chỉ thêm listener + task presence.

## R16. Tốc độ (SC-002)

- Đo trong E2E: chép 1 file 2 GB qua `P:` rồi gửi cùng file P2P giữa hai máy kết nối trực tiếp (`netbird status -d`
  ghi `Connection type: P2P`). Đạt khi P2P ≥ 80% SMB. Không đạt thì thử bộ đệm 1 MiB trước khi đổi thiết kế.
