# Tasks: Gửi file trực tiếp giữa các máy

**Input**: Design documents from `specs/006-p2p-file-transfer/`

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/, quickstart.md

**Tests**: Bắt buộc. Hiến chương X yêu cầu test viết và fail trước cho giao thức P2P; plan mở rộng test-first cho
tên file, dải IP, resume, hộp thư, lịch sử và gateway `GET /users`. Test UI bằng vitest cho hàm thuần.

**Organization**: Theo user story của spec. US1 và US2 cùng P1; US1 là MVP (gửi trực tiếp một lần trọn vẹn).

## Format: `[ID] [P?] [Story] Description`

- **[P]**: chạy song song được (file khác, không phụ thuộc task chưa xong)
- **[Story]**: US1–US5 theo spec.md

## Path Conventions

- Core: `crates/polym-core/src/transfer/`, test ở `crates/polym-core/tests/`
- Gateway: `gateway/src/private/`, test ở `gateway/tests/`
- Tauri: `launcher/src-tauri/src/`
- UI: `launcher/src/`, test ở `launcher/tests/`

---

## Phase 1: Setup

**Purpose**: dependency và khung module

- [ ] T001 Thêm `hyper = { version = "1", features = ["server", "http1"] }`, `hyper-util = { version = "0.1", features = ["tokio"] }`, `http-body-util = "0.1"`, `sha2 = "0.10"` và feature `stream` cho `reqwest` vào `crates/polym-core/Cargo.toml`; ghi kích thước bộ cài trước khi thêm (4,19 MiB) để so ở T067
- [ ] T002 [P] Thêm `tauri-plugin-dialog = "2"` vào `launcher/src-tauri/Cargo.toml`, đăng ký plugin trong `launcher/src-tauri/src/main.rs`, thêm `dialog:allow-open` vào `launcher/src-tauri/capabilities/main.json.in`; kiểm `dragDropEnabled` của cửa sổ `main` trong `launcher/src-tauri/tauri.conf.json` không bị tắt
- [ ] T003 [P] Tạo khung `crates/polym-core/src/transfer/{mod.rs,names.rs,net.rs,server.rs,client.rs,store.rs,inbox.rs,worker.rs}` (module rỗng) và `pub mod transfer;` trong `crates/polym-core/src/lib.rs`

---

## Phase 2: Foundational (chặn mọi user story)

**Purpose**: kiểu chung, mã lỗi, danh bạ, tên file, dải IP, cài đặt nhận, vòng đời listener và presence

**⚠️ CRITICAL**: xong phase này mới làm user story

- [ ] T004 [P] Thêm 15 mã `P2P_*`/`INBOX_*` (contracts/transfer-core.md "Mã lỗi mới") và `FILE_GONE` vào `LauncherError` trong `crates/polym-core/src/error.rs`, theo cách khai báo mã `TOOL_*` của 005 (gồm `code()` và serde)
- [ ] T005 [P] Thêm `user_id` vào `AccountInfo` trong `crates/polym-core/src/recovery.rs` (đọc từ `/me`, đã có sẵn ở gateway); sửa test và fixture có `AccountInfo`, và `last_account` trong `launcher/src-tauri/src/settings.rs` (file cũ thiếu `user_id` vẫn đọc được)
- [ ] T006 Viết test fail trước (wiremock) trong `crates/polym-core/tests/private_directory.rs`: `PrivateClient::peers()` parse đúng data-model.md `PeerEntry.peer_id`, `PeerEntry.peer_name`, `PeerEntry.user_name`, `PeerEntry.email`, `PeerEntry.ip`, `PeerEntry.receiving`; `presence(true|false)` gửi đúng body `{"receiving": …}`; lỗi mạng ra mã như các lời gọi private khác
- [ ] T007 Cài `peers()`, `presence()` trong `crates/polym-core/src/private.rs` cho T006 qua (bỏ URL khỏi lỗi bằng `without_url()`)
- [ ] T008 Định nghĩa kiểu và trait trong `crates/polym-core/src/transfer/mod.rs` theo contracts/transfer-core.md: `ReceiveOs`, `Directory` (impl cho `PrivateClient`), `InboxFs`, `Notify`, `TransferId`, `OfferId`, `PeerEntry`, `UserEntry`, `DirectoryView`, `TransfersView`, `TransferView`, `OfferView`; serde theo contracts/tauri-ipc.md; trạng thái theo data-model.md `Transfer.state` và trạng thái file `Pending/Transferring/Done/Failed`; các trường data-model.md `Transfer.direction`, `Transfer.via`, `Transfer.error`
- [ ] T009 [P] Thêm `FakeDirectory` (danh sách peer/user đặt được, đếm số lần gọi, ghi lại presence), `FakeReceiveOs` (dung lượng trống đặt được, ghi lại thư mục đã ẩn), `FakeNotify` (ghi lại sự kiện offer/received/inbox/receiving, trả lời offer theo kịch bản) vào `crates/polym-core/tests/support/`
- [ ] T010 [P] Viết test fail trước `crates/polym-core/tests/transfer_names.rs`: `safe_name` với `..\x`, `C:\x`, `/etc/x`, `a/b\c`, ký tự `<>:"|?*`, ký tự điều khiển, `.`/khoảng trắng cuối, `CON`, `con.txt`, `COM1.log`, `LPT9`, rỗng → `file`, tên 300 ký tự giữ đuôi; `unique_path` cho `x.xlsx` → `x (1).xlsx`, `x (2).xlsx`, file không đuôi, file bắt đầu bằng `.` (research R6, data-model.md "Tên file và thư mục")
- [ ] T011 Cài `safe_name`, `unique_path` trong `crates/polym-core/src/transfer/names.rs` cho T010 qua
- [ ] T012 [P] Viết test fail trước `crates/polym-core/tests/transfer_net.rs`: `range_from_status` từ `netbird_ip` `100.89.0.35/16` → `100.89.0.0/16`, thiếu hoặc lỗi → `100.64.0.0/10`; `in_range` cho IP trong/ngoài dải, IPv6 → ngoài dải (research R2)
- [ ] T013 Cài `Cidr`, `in_range`, `range_from_status` trong `crates/polym-core/src/transfer/net.rs` cho T012 qua
- [ ] T014 Thêm khoá data-model.md `receive_files`, `receive_dir`, `receive_invite_dismissed` (bảng "Cài đặt nhận") vào `Stored` trong `launcher/src-tauri/src/settings.rs`, kèm getter/setter và test round-trip; file cũ thiếu khoá dùng mặc định
- [ ] T015 Viết test fail trước `crates/polym-core/tests/transfer_worker.rs` (fake T009, bind `127.0.0.1` với dải `127.0.0.0/8` qua tham số test): listener chỉ chạy khi `receive_files` bật + cờ `send_file` bật + `Connected` có IP; mất một điều kiện thì đóng (cổng không còn nghe); IP đổi thì bind lại; presence `true` mỗi 30 s khi chạy (tokio time pause chỉ cho phần presence), `false` một lần khi tắt; cổng bận → `set_receiving` lỗi `P2P_PORT_BUSY` và `TransfersView.receiving = false`; listener chạy với dải `100.64.0.0/10`, kết nối từ `127.0.0.1` → socket bị đóng trước khi đọc HTTP, `FakeNotify` không nhận offer, `FakeDirectory` không bị gọi (research R2, R8, SC-005, US4 #3)
- [ ] T016 Cài task trong `crates/polym-core/src/transfer/worker.rs` và `TransferHandle::{spawn, subscribe, set_receiving}` cho T015 qua; listener tạm trả 404 cho mọi route (route thật ở US1); kiểm IP nguồn bằng `in_range` ngay sau `accept`
- [ ] T017 [P] Cài `WinReceiveOs` trong `launcher/src-tauri/src/transfer_win.rs` (`cfg(windows)`): `free_space` bằng `GetDiskFreeSpaceExW`, `hide` bằng `SetFileAttributesW(FILE_ATTRIBUTE_HIDDEN)`, `downloads_dir` từ `app.path().download_dir()`
- [ ] T018 Khởi động task gửi file trong `launcher/src-tauri/src/main.rs` chỉ trên Windows (nhận `watch::Receiver<Snapshot>`, `DrivesHandle::subscribe()`, `SharedFeatures`, `PrivateClient`, thư mục trạng thái `%LOCALAPPDATA%\Polym\transfers`); thêm `transfers: Option<TransferHandle>` vào `Ctx`, lệnh `transfers_get`, `receive_set`, forward `transfers-changed` (tối đa 4 lần/giây) và gửi kèm trong `app_ready` trong `launcher/src-tauri/src/commands.rs`; Fedora trả `TransfersView { supported: false }`
- [ ] T019 [P] Thêm kiểu `TransfersView`, `TransferView`, `OfferView`, `DirectoryView`, lệnh `transfersGet`, `receiveSet`, sự kiện `transfers-changed` vào `launcher/src/lib/ipc.ts`; tạo store `launcher/src/lib/transfers.svelte.ts` giữ `TransfersView` mới nhất

**Checkpoint**: bật "Nhận file" qua IPC thì cổng 47800 mở trên IP NetBird và gateway thấy `receiving = true`.

---

## Phase 3: User Story 1 - Gửi file cho người đang online (Priority: P1) 🎯 MVP

**Goal**: chọn người đang nhận, gửi nhiều file, người nhận chấp nhận trong 60 s, file tới đủ, đúng băm, đúng thư mục.

**Independent Test**: quickstart.md mục 3, dòng 2–6.

### Tests (viết trước, phải fail)

- [ ] T020 [P] [US1] Viết test fail trước `crates/polym-core/tests/transfer_protocol.rs` (server thật trên loopback, `FakeDirectory`, `FakeReceiveOs`, `FakeNotify`, thư mục tạm), phần offer theo contracts/p2p-protocol.md `POST /v1/offer`: `BAD_OFFER` (0 file, 1001 file, tên 256 ký tự, sha256 sai, body > 1 MiB), `UNKNOWN_SENDER` (tải lại danh bạ đúng một lần), `BUSY` khi có 8 offer chờ, `NO_SPACE` (phần còn thiếu + 100 MB), `DECLINED`, `TIMEOUT` sau 60 s, chấp nhận → `transfer_id` và `received` toàn 0; popup nhận đúng tên từ danh bạ, bỏ qua mọi tên tự khai (data-model.md `Offer.from`, `Offer.files`, `Offer.deadline`)
- [ ] T021 [P] [US1] Thêm vào `crates/polym-core/tests/transfer_protocol.rs` phần upload theo contracts/p2p-protocol.md `HEAD`/`PUT`: id lạ hoặc IP khác → 404; `start` sai → 409 `OFFSET` kèm `Polym-Received`; `size` khác offer → 400 `BAD_RANGE`; đủ byte khớp băm → 200 `saved_as`, file nằm ở `<gốc>\<safe_name(người gửi)>\`, không còn `.part`; lệch băm → 422 `HASH_MISMATCH`, không có file trong thư mục người gửi; file 0 byte (`bytes */0`); trùng tên → `x (1).ext`; `.polym-incoming` được `hide`; `FakeNotify.received` gọi một lần khi mọi file xong; `TransferView` bên nhận có tiến trình từng file và tổng, `rate`, `eta` khi đang nhận (FR-022) (data-model.md `Transfer.files`, `Transfer.root`, `TransferView`)
- [ ] T022 [P] [US1] Viết test fail trước `crates/polym-core/tests/transfer_send.rs`: hai `TransferHandle` trên loopback, A `send` 3 file cho B (FakeNotify của B tự chấp nhận) → B có 3 file đúng nội dung; `TransferView` của A đi qua `Preparing → WaitingAccept → Sending → Done`; tiến trình từng file và tổng tăng dần, `rate`/`eta` có giá trị khi đang gửi; B từ chối → A `Declined`; B không trả lời → A `TimedOut`; 404 ở `/v1/offer` → `P2P_OLD_VERSION`; kết nối bị từ chối → `P2P_UNREACHABLE`; một file không đọc được → file đó `Failed(P2P_FILE_READ)`, hai file kia vẫn `Done` (data-model.md `Transfer.state`, `TransfersView`, research R13)

### Implementation

- [ ] T023 [US1] Cài route `POST /v1/offer` trong `crates/polym-core/src/transfer/server.rs` cho T020 qua: kiểm offer, tra người gửi qua `Directory` (cache 30 s), kiểm dung lượng qua `ReceiveOs`, giữ tối đa 8 offer, gọi `Notify::offer_arrived`, chờ `answer` hoặc hết hạn; giữ data-model.md `Offer.from` (từ danh bạ, không từ body), `Offer.files`, `Offer.deadline` (60 s, rút gọn được qua tham số cho test)
- [ ] T024 [US1] Cài route `HEAD`/`PUT /v1/transfer/{id}/{index}` trong `crates/polym-core/src/transfer/server.rs` cho T021 qua: ghi `.part` dưới `<gốc>\.polym-incoming\<id>\`, băm dần bằng `sha2`, đủ byte thì so băm rồi `rename` sang `unique_path`; buffer 256 KiB; cập nhật data-model.md `Transfer.files` (`state`, `done_bytes`, `saved_as`) và tiến trình, `rate`, `eta` của `TransferView` bên nhận như bên gửi
- [ ] T025 [US1] Cài `crates/polym-core/src/transfer/client.rs`: băm trước (trạng thái `Preparing`), gửi offer (timeout đọc 75 s, kết nối 5 s), `PUT` tuần tự từng file bằng `reqwest` body stream; đo tiến trình, `rate` trung bình 5 s, `eta`
- [ ] T026 [US1] Nối `TransferHandle::{directory, send, answer, dismiss}` trong `crates/polym-core/src/transfer/worker.rs` cho T022 qua; `directory()` trả data-model.md `DirectoryView.peers` (tạm để `others` rỗng, US3 điền)
- [ ] T027 [US1] Cài `Notify` trong `launcher/src-tauri/src/transfer_win.rs`: `offer_arrived` dựng lại cửa sổ chính nếu đang chạy nền (cùng đường với "Mở Polym"), `set_always_on_top(true)` khi còn offer chờ và tắt khi hết, `request_user_attention`, gửi toast; `received` gửi toast "Đã nhận N file từ …" (research R10)
- [ ] T028 [US1] Thêm lệnh `transfer_directory`, `transfer_send`, `offer_answer`, `transfer_dismiss`, `paths_inspect` (tách thư mục, lấy dung lượng) vào `launcher/src-tauri/src/commands.rs` theo contracts/tauri-ipc.md
- [ ] T029 [P] [US1] Thêm câu thông báo của contracts/ui-screens.md (chờ, chuẩn bị, xong, `P2P_DECLINED`, `P2P_TIMEOUT`, `P2P_UNREACHABLE`, `P2P_NOT_RECEIVING`, `P2P_NO_SPACE`, `P2P_HASH_MISMATCH`, `P2P_FILE_READ`, `P2P_OLD_VERSION`, `P2P_BUSY`, câu thư mục) vào `launcher/src/lib/messages.ts`, và hàm `initials(name, email)` vào `launcher/src/lib/transfers.svelte.ts`; viết test trong `launcher/tests/transfers.test.ts` (chữ cái đầu tiếng Việt, email khi tên rỗng, định dạng dung lượng/tốc độ)
- [ ] T030 [P] [US1] Tạo `launcher/src/components/PeerList.svelte`: ô tìm bỏ dấu (`lib/search.ts`), chữ cái đầu, tên máy, tên người, chấm xanh, nút "Làm mới", làm mới 30 s khi đang hiện (data-model.md `PeerEntry.receiving`)
- [ ] T031 [P] [US1] Tạo `launcher/src/components/TransferCard.svelte`: người kia, chiều, thanh tổng + từng file, tốc độ, còn lại, câu trạng thái, nút "Mở thư mục"/"Đóng"; lỗi qua `ErrorPanel` (data-model.md `TransferView`)
- [ ] T032 [US1] Tạo `launcher/src/screens/Transfer.svelte`: danh bạ, vùng gửi (kéo-thả bằng `getCurrentWebview().onDragDropEvent`, nút "Chọn file" bằng dialog nhiều file, `paths_inspect`, thư mục → câu nén .zip), danh sách file kèm tổng, nút "Gửi" khi người nhận đang nhận, danh sách `TransferCard` (contracts/ui-screens.md "Màn Gửi file" mục 3–5)
- [ ] T033 [US1] Tạo `launcher/src/components/OfferDialog.svelte` (tên người gửi + tên máy, số file, tổng, danh sách cuộn, "Chấp nhận"/"Từ chối", đếm ngược theo `OfferView.deadline`, xếp chồng nhiều offer) và hiện nó ở mọi màn trong `launcher/src/App.svelte`
- [ ] T034 [US1] Thêm mục "Gửi file" (icon `send`) vào thanh điều hướng trong `launcher/src/screens/Home.svelte`, chỉ khi `TransfersView.supported` và `features.send_file`

**Checkpoint**: quickstart dòng 2–6 đạt trên hai máy (hoặc máy dev + profile `test`).

---

## Phase 4: User Story 2 - Truyền tiếp sau khi bị ngắt (Priority: P1)

**Goal**: tự nối lại trong 5 phút, "Gửi tiếp" sau 5 phút hoặc sau khi launcher thoát, không bao giờ để lộ file dở hay hỏng.

**Independent Test**: quickstart.md mục 3, dòng 7–10.

### Tests (viết trước, phải fail)

- [ ] T035 [P] [US2] Viết test fail trước `crates/polym-core/tests/transfer_resume.rs`: proxy TCP trên loopback cắt kết nối ở ~50% rồi cho nối lại sau 3 s → A `Reconnecting` rồi tiếp từ số byte của `HEAD`, không gửi lại từ 0, băm khớp; cắt quá 5 phút (thời gian thật rút gọn qua tham số `reconnect_window`) → cả hai `Interrupted`; `retry_delay` cho 2, 4, 8, 16, 30, 30 s (research R7, FR-023)
- [ ] T036 [P] [US2] Thêm vào `crates/polym-core/tests/transfer_resume.rs`: dừng hẳn `TransferHandle` của B giữa chừng rồi dựng lại từ cùng thư mục trạng thái → B có bản ghi `Interrupted`; A `resume` → offer có `resume_of` → B hiện popup "gửi tiếp", chấp nhận → `received` đúng độ dài `.part`, truyền tiếp, băm khớp (dựng lại trạng thái băm từ phần đã có); `resume_of` từ `peer_id` khác hoặc danh sách file khác → offer mới; dựng lại A cũng giữ được "Gửi tiếp" (data-model.md `Transfer.id`, `Transfer.peer`, `Transfer.files`, `Transfer.updated_at`, FR-023a)
- [ ] T037 [P] [US2] Thêm vào `crates/polym-core/tests/transfer_resume.rs`: A `cancel` → `DELETE` → B xoá `.polym-incoming\<id>`, `FakeNotify` của B nhận "đã huỷ", `PUT` sau đó → 410 `GONE`; bản ghi `Interrupted` có `updated_at` quá 24 giờ → bị xoá cùng phần dở khi dọn; file bên gửi đổi `size`/`modified` sau khi băm → file đó `Failed(P2P_FILE_CHANGED)`, file khác vẫn đi; B từ chối offer "gửi tiếp" (hoặc để hết hạn) → B xoá bản ghi và `.polym-incoming\<id>`; lệch băm → A có hành động "Gửi lại file này" gửi lại đúng file đó (data-model.md `Transfer.updated_at`, FR-024, FR-025)

### Implementation

- [ ] T038 [US2] Cài `crates/polym-core/src/transfer/store.rs`: ghi/đọc `<state_dir>\<id>.json` (ghi tạm rồi rename) khi tạo và khi đổi trạng thái, không ghi mỗi chunk; nạp lúc khởi động thành `Interrupted`; dọn bản ghi + phần dở quá 24 giờ lúc khởi động và mỗi giờ; bản ghi chứa data-model.md `Transfer.id`, `Transfer.direction`, `Transfer.via`, `Transfer.peer`, `Transfer.files` (không lưu `done_bytes` bên nhận), `Transfer.root`, `Transfer.state`, `Transfer.error`, `Transfer.updated_at`
- [ ] T039 [US2] Thêm thử lại vào `crates/polym-core/src/transfer/client.rs`: `Reconnecting` với `retry_delay`, `HEAD` trước mỗi lần `PUT` lại, quá `reconnect_window` (mặc định 5 phút) → `Interrupted`; kiểm `size`/`modified` trước khi đọc mỗi file; `cancel` gửi `DELETE`
- [ ] T040 [US2] Thêm vào `crates/polym-core/src/transfer/server.rs`: `resume_of` (khớp data-model.md `Transfer.id`, kiểm `peer_id` theo `Transfer.peer`, danh sách file theo `Transfer.files`; từ chối hoặc hết hạn thì xoá bản ghi và phần dở, trả số byte đã có, dựng lại băm từ `.part`), `DELETE /v1/transfer/{id}`, 410 `GONE`, bên nhận không có dữ liệu 5 phút → `Interrupted`
- [ ] T041 [US2] Nối `TransferHandle::{resume, cancel}` và "gửi lại một file" trong `crates/polym-core/src/transfer/worker.rs` cho T035–T037 qua
- [ ] T042 [US2] Thêm lệnh `transfer_resume`, `transfer_cancel` vào `launcher/src-tauri/src/commands.rs`; thêm câu `P2P_INTERRUPTED`, `P2P_FILE_CHANGED`, "đã huỷ" vào `launcher/src/lib/messages.ts`; nút "Huỷ", "Gửi tiếp", "Gửi lại file này" trong `launcher/src/components/TransferCard.svelte`; hộp thoại offer hiện câu "muốn gửi tiếp … (còn X MB)" trong `launcher/src/components/OfferDialog.svelte`

**Checkpoint**: quickstart dòng 7–10 đạt.

---

## Phase 5: User Story 3 - Gửi vào hộp thư khi người nhận offline (Priority: P2)

**Goal**: gửi cho người offline qua `P:\_inbox\<user_id>\`, người nhận thấy và lưu về khi mở launcher.

**Independent Test**: quickstart.md mục 3, dòng 12–13.

### Tests (viết trước, phải fail)

- [ ] T043 [P] [US3] Viết test fail trước `gateway/tests/private_users.rs` theo contracts/gateway-users.md: user pending, bị khoá, service user, chính người gọi không có trong kết quả; sắp theo tên không phân biệt hoa thường; trong TTL không gọi NetBird lần hai; IP lạ → `UNKNOWN_PEER` (data-model.md `UserEntry.user_id`, `UserEntry.name`, `UserEntry.email`)
- [ ] T044 [P] [US3] Viết test fail trước `crates/polym-core/tests/transfer_inbox.rs` (`StdInboxFs` trên thư mục tạm): `send` tạo `_inbox\<user_id>\<batch>\`, tên batch dạng `YYYYMMDDTHHMMSSZ-<8 hex>`, file nguồn có mtime cũ → file đích có mtime mới, `polym-meta.json` ghi sau cùng và đúng data-model.md `Meta.from`, `Meta.sent_at`, `Meta.files`; `list` bỏ qua batch thiếu meta; `save` chép về `<gốc>\<người gửi>\` (tên trùng → `(1)`), kiểm băm, xoá file nguồn; file nguồn đã mất → bỏ qua không lỗi; lệch băm → giữ trong hộp thư, lỗi `INBOX_HASH_MISMATCH`; batch hết file → xoá meta và thư mục batch, giữ `_inbox\<user_id>` (research R9)
- [ ] T045 [P] [US3] Thêm vào `crates/polym-core/tests/transfer_worker.rs`: ổ share chuyển `Connected` → quét hộp thư một lần, `TransfersView.inbox` gộp theo người gửi (data-model.md `InboxView.by_sender`), `Notify::inbox` gọi một lần; quét lại mỗi 5 phút; ổ share không sẵn sàng → `send_inbox` lỗi `INBOX_NOT_READY`, `DirectoryView.share_ready = false`; "Bỏ qua" đặt `InboxView.hidden` tới lần chạy sau; thao tác hộp thư quá 10 s → lỗi, không treo task

### Implementation

- [ ] T046 [US3] Cài `users()` trong `gateway/src/private/peers.rs` và route `GET /users` trong `gateway/src/private/mod.rs` cho T043 qua, trả data-model.md `UserEntry.user_id`, `UserEntry.name`, `UserEntry.email`
- [ ] T047 [US3] Thêm `users()` (parse data-model.md `UserEntry.user_id`, `UserEntry.name`, `UserEntry.email`) vào `PrivateClient` và `Directory` trong `crates/polym-core/src/private.rs` (thêm ca wiremock vào `crates/polym-core/tests/private_directory.rs`)
- [ ] T048 [US3] Cài `StdInboxFs` và kiểu `Meta`, `Batch` trong `crates/polym-core/src/transfer/inbox.rs` cho T044 qua: chép bằng đọc/ghi luồng có băm, meta ghi `.tmp` rồi rename; meta theo data-model.md `Meta.from`, `Meta.sent_at`, `Meta.files` và `version: 1` (meta khác version thì bỏ qua batch)
- [ ] T049 [US3] Nối hộp thư vào `crates/polym-core/src/transfer/worker.rs` cho T045 qua: quét khi ổ share `Connected` và mỗi 5 phút trong `spawn_blocking` + timeout 10 s; `send_inbox`, `inbox_save`, `inbox_skip`; gộp batch thành data-model.md `InboxView.by_sender`, đặt `InboxView.hidden` khi "Bỏ qua"; `directory()` điền data-model.md `DirectoryView.others` (user không có peer online) và `DirectoryView.share_ready`; lấy `user_id` của mình từ `AccountInfo.user_id`
- [ ] T050 [US3] Thêm `Notify::inbox` (toast "Bạn có N file") vào `launcher/src-tauri/src/transfer_win.rs`; lệnh `transfer_send_inbox`, `inbox_save`, `inbox_skip` vào `launcher/src-tauri/src/commands.rs`
- [ ] T051 [US3] UI: nhóm "Người dùng khác" trong `launcher/src/components/PeerList.svelte`; nút "Gửi vào hộp thư" kèm lời nhắc 30 ngày, nút mờ khi ổ chung chưa sẵn sàng, và gợi ý "Gửi vào hộp thư" sau `P2P_UNREACHABLE`/`P2P_NOT_RECEIVING` trong `launcher/src/screens/Transfer.svelte`; thẻ "Bạn có N file từ …" với "Lưu về máy"/"Bỏ qua" trong `launcher/src/screens/Home.svelte`; câu `INBOX_*` trong `launcher/src/lib/messages.ts`

- [ ] T052 [US3] Cập nhật gateway trên server thật trước E2E hộp thư: build `polym-gateway` bản release, ghi vào `docs/spikes.md` lệnh backup binary cũ và lệnh rollback, rồi nhờ người dùng chạy chép binary và `sudo systemctl restart polym-gateway` (sudo bị chế độ auto chặn); kiểm `GET /users` qua VPN trả danh sách đúng contracts/gateway-users.md

**Checkpoint**: quickstart dòng 12–13 đạt.

---

## Phase 6: User Story 4 - Bật/tắt nhận file (Priority: P2)

**Goal**: mặc định tắt, mời bật một lần, bật không cần UAC, khay báo trạng thái, đổi thư mục nhận.

**Independent Test**: quickstart.md mục 3, dòng 1, 11, 16.

### Tests (viết trước, phải fail)

- [ ] T053 [P] [US4] Thêm vào `crates/polym-core/tests/transfer_worker.rs`: `TransfersView.invite` đúng khi `receive_files = false` và `receive_invite_dismissed = false`; đổi `receive_dir` → offer chấp nhận sau đó lưu vào `<thư mục mới>\<người gửi>\`, lần truyền đang chạy giữ `Transfer.root` cũ; tắt nhận khi đang nhận → lần truyền đang chạy vẫn xong, offer mới không tới được; `Notify::receiving` gọi khi đổi (data-model.md `receive_files`, `receive_dir`, `receive_invite_dismissed`, `Transfer.root`)

### Implementation

- [ ] T054 [US4] Cài phần cài đặt nhận trong `crates/polym-core/src/transfer/worker.rs` cho T053 qua (đọc qua trait `ReceiveSettings` hiện thực bằng `Settings` của `launcher/src-tauri/src/settings.rs`)
- [ ] T055 [US4] Lệnh `receive_dir_set`, `receive_invite_dismiss` trong `launcher/src-tauri/src/commands.rs`; `Notify::receiving` đổi tooltip khay thành "Polym — đang nhận file" và icon khay có chấm xanh trong `launcher/src-tauri/src/main.rs` (icon mới `launcher/src-tauri/icons/tray-receiving.png`)
- [ ] T056 [US4] UI: thẻ mời bật (FR-012a) và dòng "Nhận file" + "Lưu vào: … Đổi…" (dialog chọn thư mục) ở đầu `launcher/src/screens/Transfer.svelte`; công tắc "Nhận file" dưới "Chạy nền khi đóng cửa sổ" trong `launcher/src/screens/Home.svelte`; câu `P2P_PORT_BUSY` trong `launcher/src/lib/messages.ts`

**Checkpoint**: quickstart dòng 1, 11, 16 đạt.

---

## Phase 7: User Story 5 - Lịch sử gửi và nhận (Priority: P3)

**Goal**: tab Lịch sử đúng trạng thái, "Mở thư mục".

**Independent Test**: quickstart.md mục 3, dòng 14.

- [ ] T057 [P] [US5] Viết test fail trước `crates/polym-core/tests/transfer_history.rs`: `History::push` mới nhất trước; quá 500 mục bỏ mục cũ nhất; mục quá 90 ngày bị bỏ; mỗi kết quả (`Done`, `Declined`, `TimedOut`, `Interrupted`, `Failed`, `Cancelled`, `Inbox`) của lần gửi/nhận ghi đúng một mục; file `history.json` hỏng → bắt đầu rỗng, không crash (data-model.md `HistoryEntry.status`, `HistoryEntry.files`, `HistoryEntry.at`, `HistoryEntry.folder`)
- [ ] T058 [US5] Cài `History` trong `crates/polym-core/src/transfer/store.rs` và ghi lịch sử ở mọi kết thúc trong `crates/polym-core/src/transfer/worker.rs` cho T057 qua; `TransferHandle::history`; mục theo data-model.md `HistoryEntry.status`, `HistoryEntry.files`, `HistoryEntry.at`, `HistoryEntry.folder`
- [ ] T059 [US5] Lệnh `transfer_history`, `reveal_path` (dùng `tauri-plugin-opener` `reveal_item_in_dir`, file không còn → `FILE_GONE`) trong `launcher/src-tauri/src/commands.rs`
- [ ] T060 [US5] Tab "Đang gửi/nhận" | "Lịch sử" trong `launcher/src/screens/Transfer.svelte` (chiều, người kia, số file và tên, tổng, thời điểm dùng `lib/time.ts`, trạng thái, "Mở thư mục"); câu `FILE_GONE` trong `launcher/src/lib/messages.ts`

**Checkpoint**: quickstart dòng 14 đạt.

---

## Phase 8: Polish & Cross-Cutting Concerns

- [ ] T061 [P] Thêm `transfer_line` vào `crates/polym-core/src/diag.rs` (người kia, số file, dung lượng, mã lỗi; không tên file) kèm test, và tham số `transfer` cho `diagnostics_copy` trong `launcher/src-tauri/src/commands.rs` (FR-041)
- [ ] T062 [P] Ghi log target `polym_core::transfer` cho mỗi lần gửi/nhận/hộp thư (người kia, số file, dung lượng, kết quả, mã lỗi) trong `crates/polym-core/src/transfer/worker.rs`; thêm test trong `crates/polym-core/tests/redaction.rs` rằng log không có tên file (FR-042)
- [ ] T063 [P] Thêm chấm đỏ trên mục "Gửi file" khi hộp thư có file hoặc có lần truyền lỗi chưa xem trong `launcher/src/screens/Home.svelte`
- [ ] T064 [P] Sửa `docs/design.md` 3.3 và 3.9: bỏ việc helper tạo quy tắc tường lửa P2P (research R1), hộp thư theo `user_id`, `/v1`, `GET /users`, hạn 30 ngày
- [ ] T065 Chạy `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `npm --prefix launcher run check`, `npm --prefix launcher test`; sửa đến khi xanh
- [ ] T066 Build bộ cài (`npm --prefix launcher run tauri build -- --bundles nsis -- --profile release-launcher`), cài lên máy dev và máy thứ hai (hoặc profile `test`)
- [ ] T067 E2E theo `specs/006-p2p-file-transfer/quickstart.md` mục 3 và 4: 16 kịch bản, SC-002 (P2P so với SMB), kích thước bộ cài, RAM `polym-launcher.exe` idle và WebView2; xác minh cửa sổ nổi lên khi offer tới (research R10)
- [ ] T068 Ghi kết quả vào `docs/spikes.md` mục "E2E của 006", cập nhật `docs/handoff.md`, đánh dấu các task đã xong; hỏi người dùng trước khi mở PR `006-p2p-file-transfer` → `master`

---

## Dependencies & Execution Order

### Phase Dependencies

- Setup (T001–T003) → Foundational (T004–T019) → các user story.
- US1 (Phase 3) là nền cho US2 (Phase 4): US2 mở rộng `server.rs`, `client.rs`, `worker.rs` của US1.
- US3 (Phase 5) chỉ cần Foundational, độc lập với US1/US2 ở core (gateway T043/T046 làm được ngay sau Setup).
  Phần UI của US3 dùng `Transfer.svelte` và `PeerList.svelte` của US1.
- US4 (Phase 6) cần Foundational; phần UI dùng `Transfer.svelte` của US1.
- US5 (Phase 7) cần US1 (có lần truyền để ghi lịch sử).
- Polish sau khi xong các story cần ship.

### Within Each User Story

- Test viết trước và phải fail, rồi mới cài.
- Core trước, rồi IPC trong `commands.rs`, rồi UI.
- Các task cùng sửa `server.rs`, `client.rs`, `worker.rs`, `commands.rs`, `Transfer.svelte` chạy tuần tự.

### Parallel Opportunities

- Setup: T002, T003 song song với T001.
- Foundational: T004, T005, T009, T010, T012, T017 song song; T006→T007, T010→T011, T012→T013, T015→T016 theo cặp.
- US1: T020, T021, T022 (test) song song; T029, T030, T031 (UI) song song sau T028.
- US2: T035, T036, T037 song song.
- US3: T043, T044, T045 song song; T046 (gateway) song song với T048 (core).
- Polish: T061–T064 song song.

---

## Parallel Example: User Story 1

```text
# Test viết trước, cùng lúc:
T020 offer trong crates/polym-core/tests/transfer_protocol.rs
T022 gửi hai đầu trong crates/polym-core/tests/transfer_send.rs
# (T021 cùng file với T020: làm ngay sau T020)

# UI sau khi có lệnh IPC (T028):
T029 messages.ts + transfers.test.ts
T030 PeerList.svelte
T031 TransferCard.svelte
```

## Parallel Example: User Story 3

```text
T043 gateway/tests/private_users.rs  →  T046 gateway/src/private/peers.rs
T044 crates/polym-core/tests/transfer_inbox.rs  →  T048 crates/polym-core/src/transfer/inbox.rs
```

---

## Implementation Strategy

### MVP First (User Story 1)

1. Phase 1 + Phase 2.
2. Phase 3 (US1). Dừng lại kiểm quickstart dòng 2–6 trên máy thật.
3. Commit sau mỗi task hoặc nhóm task nhỏ.

### Incremental Delivery

1. US1 → gửi trực tiếp chạy được.
2. US2 → file lớn an toàn khi mạng chập chờn (cùng P1, nên làm trước khi coi là dùng được).
3. US4 → mời bật, khay, thư mục nhận.
4. US3 → hộp thư (cần gateway mới trên server: cập nhật binary gateway trước E2E dòng 12–13).
5. US5 → lịch sử.
6. Polish + E2E + PR.

### Ghi chú

- Cập nhật gateway trên server thật cần người dùng chạy (sudo bị chế độ auto chặn): build `polym-gateway`, chép
  binary, restart service; ghi lệnh rollback trước (hiến chương, "Thay đổi trên server thật").
- Không `sleep` dài trong test: dùng tham số rút gọn (`reconnect_window`, thời gian chờ offer) thay cho thời gian
  thật; `tokio::time::pause` chỉ cho phần không dùng `spawn_blocking` (bài học 005).
