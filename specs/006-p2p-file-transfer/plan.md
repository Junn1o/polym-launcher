# Implementation Plan: Gửi file trực tiếp giữa các máy

**Branch**: `006-p2p-file-transfer` | **Date**: 2026-12-11 | **Spec**: [spec.md](./spec.md)

**Input**: Feature specification from `specs/006-p2p-file-transfer/spec.md`

## Summary

Sửa launcher, `polym-core` và gateway (một route mới). Không sửa server.

- **Tường lửa**: không làm helper, không UAC. NetBird client tự tạo quy tắc `Netbird` cho IP NetBird (kiểm trên máy
  dev, `/netbird-docs`) (R1).
- **Nhận**: `polym-core::transfer` chạy máy chủ HTTP/1.1 (`hyper`) trên `<IP NetBird>:47800` khi "Nhận file" bật và
  đã kết nối. Kiểm IP nguồn theo dải của `netbird status`, tra người gửi qua `GET /peers` (R2, R3).
  - Popup 60 s dùng cửa sổ chính, luôn nằm trên trong lúc chờ, kèm toast (R10).
  - Phần dở ở `<gốc>\.polym-incoming\`, băm khớp mới `rename` vào thư mục người gửi (R6).
- **Gửi**: băm SHA-256 trước, `POST /v1/offer` long-poll, `PUT` từng file với `Content-Range`. Rớt mạng thì tự nối lại
  trong 5 phút. Trạng thái lưu ở `%LOCALAPPDATA%\Polym\transfers\` để "Gửi tiếp" sau khi launcher thoát (R4, R5, R7).
- **Hộp thư**: `P:\_inbox\<user_id>\<batch>\` + `polym-meta.json`. Chép bằng luồng để ngày sửa là ngày gửi (cron xoá
  theo mtime). Gateway thêm `GET /users` (R8, R9).
- **Giao diện**: mục "Gửi file" (danh bạ, vùng gửi, đang gửi/nhận, lịch sử), hộp thoại offer, thẻ hộp thư và công
  tắc "Nhận file" ở Trang chủ, khay đổi icon khi nhận (R11–R13).
- **Fedora**: ẩn toàn bộ (Clarify Q2).

Chi tiết quyết định ở [research.md](./research.md).

## Technical Context

**Language/Version**: Rust stable (edition 2024). TypeScript 5 + Svelte 5.

**Primary Dependencies**:
- Có sẵn: `tokio`, `reqwest` 0.12, `serde`, `uuid`, `time`, `tauri` 2, `tauri-plugin-notification`,
  `tauri-plugin-opener`, `windows-sys` 0.61, `PrivateClient`, `SharedFeatures`, `ErrorPanel`, `lib/search.ts`.
- Mới: `hyper` 1 (`server`, `http1`), `hyper-util` (`tokio`), `http-body-util`, `sha2`, `reqwest` feature `stream`,
  `tauri-plugin-dialog` 2. Gateway không thêm dependency.

**Storage**: `%LOCALAPPDATA%\Polym\transfers\<id>.json`, `history.json`; `settings.json` thêm 3 khoá;
`<thư mục nhận>\.polym-incoming\`; `P:\_inbox\<user_id>\` trên server.

**Testing**: `cargo test`. Test viết trước (hiến chương X): giao thức P2P trên loopback (mọi dòng của
[p2p-protocol.md](./contracts/p2p-protocol.md)), `safe_name`/`unique_path`, `in_range`, resume sau ngắt và sau khởi
động lại, dọn 24 giờ, hộp thư với thư mục tạm, lịch sử, gateway `GET /users`. Fake: `FakeDirectory`,
`FakeReceiveOs`, `FakeNotify`. `vitest`: câu thông báo, chữ cái đầu, tìm bỏ dấu trong danh bạ. E2E thủ công theo
[quickstart.md](./quickstart.md).

**Target Platform**: Windows 10 22H2 / 11 x64. Fedora 41+: ẩn tính năng.

**Project Type**: desktop-app (Tauri) + thư viện Rust dùng chung + web service (gateway).

**Performance Goals**: P2P trực tiếp ≥ 80% tốc độ SMB cùng đường (SC-002); thông báo hộp thư ≤ 10 s sau khi kết nối
(SC-007); chấm xanh mất ≤ 90 s sau khi đóng launcher (TTL gateway có sẵn).

**Constraints**:
- Bộ cài ≤ 15 MB (hiện 4,19 MiB); RAM `polym-launcher.exe` idle ≤ 80 MB (hiện 8,6 MB). Bộ đệm 256 KiB/luồng.
- Listener chỉ bind IP NetBird; kiểm IP nguồn trước khi đọc HTTP; người gửi xác định qua gateway, không tin tên tự
  khai.
- Không đường nào ghi ra ngoài thư mục nhận; file chỉ hiện sau khi băm khớp.
- Thao tác trên `P:` chạy trong `spawn_blocking` có timeout 10 s.
- Log không có tên file, nội dung file.

**Scale/Scope**: 15–50 user; 1 route gateway mới; 4 route P2P; 1 màn mới + hộp thoại offer + 2 khối Trang chủ;
15 mã lỗi; 16 lệnh IPC + 1 sự kiện.

## Constitution Check

*GATE: Must pass before Phase 0 research. Re-check after Phase 1 design.*

| Nguyên tắc | Đánh giá | Kết quả |
|---|---|---|
| I. Nhẹ | 5 dependency nhỏ, ước tính +0,3–0,6 MiB bộ cài; không poll danh bạ khi không mở mục; đo ở E2E | PASS |
| II. Đặc quyền tối thiểu | Không UAC, không helper (R1). Hộp thư ghi qua `P:` ở user context | PASS |
| III. PAT chỉ trên server | `GET /users` qua gateway, launcher không cần PAT | PASS |
| IV. Danh tính = NetBird | Người gửi = IP nguồn → peer → user qua gateway (R3); hộp thư theo `user_id` NetBird | PASS |
| V. Chỉ qua VPN | Listener chỉ trên IP NetBird, chỉ nhận dải NetBird; hộp thư qua Samba trên `wt0` | PASS |
| VI. Nguồn tin cậy | Không tải/cài gì | PASS (N/A) |
| VII. Tra `/netbird-docs` | Đã tra quy tắc tường lửa Windows và Block Inbound; dải lấy từ `netbird status` đã có parser. Chưa xác minh: cửa sổ nổi lên khi offer tới (R10), có fallback toast | PASS |
| VIII. Người không rành | 15 câu lỗi tiếng Việt, mỗi màn một hành động chính (Gửi / Chấp nhận / Lưu về máy) | PASS |
| IX. Windows trước | Logic trong `polym-core` sau `ReceiveOs`/`Directory`/`InboxFs`; Win32 ở `src-tauri`; Fedora ẩn có chủ đích | PASS |
| X. Test-first | Giao thức P2P test trước trên loopback; gateway `/users` test trước | PASS |
| Spike chặn feature | Không có spike mở gắn với 006 | PASS |
| Log không chứa secret | Không có secret mới; không ghi tên/nội dung file | PASS |
| Thay đổi server thật | Chỉ cập nhật binary gateway (route mới), không đổi cấu hình hệ thống | PASS |

Không có vi phạm. Complexity Tracking để trống.

**Re-check sau Phase 1**: contracts chỉ thêm 4 route P2P nội bộ VPN, 1 route gateway chỉ đọc, IPC trong launcher.
Không tiến trình nào chạy elevated. Kết quả giữ nguyên.

## Project Structure

### Documentation (this feature)

```text
specs/006-p2p-file-transfer/
├── plan.md
├── research.md
├── data-model.md
├── quickstart.md
├── contracts/
│   ├── p2p-protocol.md      # 4 route HTTP giữa hai máy
│   ├── gateway-users.md     # GET /users
│   ├── transfer-core.md     # trait, hàm thuần, TransferHandle, mã lỗi
│   ├── tauri-ipc.md         # transfers-changed, 16 lệnh
│   └── ui-screens.md        # màn Gửi file, offer, Trang chủ, câu thông báo
└── tasks.md                 # /speckit-tasks
```

### Source Code (repository root)

```text
gateway/
├── src/private/peers.rs       # + users()
├── src/private/mod.rs         # + route GET /users
└── tests/private_users.rs     # test-first
crates/polym-core/
├── Cargo.toml                 # + hyper, hyper-util, http-body-util, sha2; reqwest stream
├── src/
│   ├── error.rs               # + 15 mã P2P_*/INBOX_*
│   ├── private.rs             # + peers(), users(), presence(); impl Directory
│   ├── recovery.rs            # AccountInfo + user_id
│   ├── diag.rs                # + transfer_line
│   └── transfer/              # mới
│       ├── mod.rs             # TransfersView, trait ReceiveOs/Directory/InboxFs/Notify, TransferHandle
│       ├── names.rs           # safe_name, unique_path
│       ├── net.rs             # Cidr, in_range, range_from_status
│       ├── server.rs          # listener hyper, route /v1/*
│       ├── client.rs          # offer, HEAD/PUT, thử lại
│       ├── store.rs           # file trạng thái, dọn 24 giờ, history.json
│       ├── inbox.rs           # StdInboxFs, meta, quét, lưu về
│       └── worker.rs          # task: listener theo Snapshot/cài đặt, presence, hộp thư
└── tests/
    ├── transfer_protocol.rs   # test-first, loopback
    ├── transfer_names.rs      # test-first
    ├── transfer_resume.rs     # test-first: ngắt, 5 phút, khởi động lại
    ├── transfer_inbox.rs      # test-first, thư mục tạm
    └── support/               # + FakeDirectory, FakeReceiveOs, FakeNotify
launcher/
├── src-tauri/
│   ├── Cargo.toml             # + tauri-plugin-dialog
│   ├── capabilities/main.json.in  # + dialog:allow-open
│   └── src/
│       ├── transfer_win.rs    # mới: WinReceiveOs (GetDiskFreeSpaceExW, Hidden, Downloads), Notify (cửa sổ, toast, khay)
│       ├── settings.rs        # + receive_files, receive_dir, receive_invite_dismissed
│       ├── commands.rs        # + 16 lệnh, forward transfers-changed, diagnostics_copy(transfer)
│       └── main.rs            # spawn task gửi file trên Windows; icon khay khi nhận
├── src/
│   ├── screens/Home.svelte    # + mục Gửi file, thẻ hộp thư, công tắc Nhận file
│   ├── screens/Transfer.svelte    # mới
│   ├── components/OfferDialog.svelte, TransferCard.svelte, PeerList.svelte   # mới
│   ├── App.svelte             # hộp thoại offer ở mọi màn
│   └── lib/ipc.ts, messages.ts, transfers.svelte.ts (mới)
└── tests/transfers.test.ts
```

**Structure Decision**: Giữ cấu trúc 004/005. Giao thức, trạng thái, hộp thư và lịch sử nằm trong `polym-core` để
test trên mọi nền tảng bằng loopback và thư mục tạm. Chỉ dung lượng đĩa, thuộc tính Hidden, thư mục Downloads, cửa sổ,
toast và khay nằm ở `src-tauri`. Task gửi file tách khỏi supervisor, chỉ đọc `watch::Receiver<Snapshot>` (IP,
kết nối), `watch::Receiver<DrivesSnapshot>` (ổ share cho hộp thư) và `SharedFeatures`.

## Complexity Tracking

Không có vi phạm constitution.
