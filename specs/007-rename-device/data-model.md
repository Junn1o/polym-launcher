# Data Model: Đổi tên máy

**Feature**: `007-rename-device` | **Date**: 2026-12-14

Không có bảng hay file trạng thái mới. Tên trong mạng nằm ở NetBird (qua gateway), tên máy nằm ở hệ điều hành.

## NameKind

| Giá trị | Quy tắc (`polym-names`) | Ghi chú |
|---|---|---|
| `Network` | 1–63, `a-z 0-9 -`, không `-` ở đầu/cuối | Gateway cũng kiểm lại (`normalize_name`) |
| `Windows` | 1–15, `A-Z a-z 0-9 -`, không toàn số, không `-` ở đầu/cuối | Helper kiểm lại (FR-013) |
| `Linux` | 1–63, `A-Z a-z 0-9 -`, không `-` ở đầu/cuối | |

## NameReport (kết quả `polym_names::check`)

| Trường | Kiểu | Ý nghĩa |
|---|---|---|
| `ok` | bool | Mọi điều kiện đạt; nút chính chỉ bật khi `ok` |
| `rules` | `[{ rule, met }]` | Danh sách điều kiện để UI hiện (giống `PolicyReport`) |
| `suggestion` | `Option<String>` | Có khi tên gõ vào chứa dấu, khoảng trắng, ký tự lạ; luôn hợp lệ theo cùng loại |

`rule` là một trong: `NotEmpty`, `MaxLen(n)`, `AllowedChars`, `NoEdgeDash`, `NotAllDigits` (chỉ `Windows`),
`Changed` (khác tên hiện tại, không phân biệt hoa thường).

## RenameView (gửi cho màn "Đổi tên")

| Trường | Kiểu | Nguồn |
|---|---|---|
| `network.current` | `Option<String>` | `AccountInfo.peer_name` (`GET /me`) |
| `network.blocked` | `Option<Blocked>` | `NotConnected` khi Snapshot không `Connected` (FR-007) |
| `network.unsynced` | `Option<String>` | Tên chưa đồng bộ được sau khi đổi tên máy (FR-015); xoá khi đổi tên trong mạng thành công |
| `host.platform` | `Windows` \| `Linux` | |
| `host.current` | String | Windows: `GetComputerNameExW(ComputerNamePhysicalDnsHostname)`; Fedora: `/proc/sys/kernel/hostname` |
| `host.pending` | `Option<String>` | Windows: `NV Hostname` khác `Hostname`. Fedora: luôn `None` |
| `host.blocked` | `Option<Blocked>` | `DomainJoined` (FR-018) |

`Blocked`: `NotConnected`, `DomainJoined`.

`network.unsynced` chỉ nằm trong bộ nhớ của launcher (mất khi thoát); sau khởi động lại launcher hiện tên thực tế.

## HostRenameOutcome

| Trường | Kiểu | Ý nghĩa |
|---|---|---|
| `name` | String | Tên máy mới |
| `needs_restart` | bool | `true` trên Windows, `false` trên Fedora |
| `network` | `Synced(String)` \| `Skipped` \| `Failed(LauncherError)` | Kết quả đồng bộ tên trong mạng (R8) |

Khi `HostOs::rename` lỗi, hàm trả `Err(LauncherError)` và không có bước đồng bộ.

## Thay đổi kiểu có sẵn

- `AccountInfo` + `peer_name: String` (`#[serde(default)]`). `WireMe` + `peer_name`.
- `LauncherError` + 6 mã (research R11); `ALL` tăng từ 57 lên 63.

## Trạng thái của thẻ "Tên máy Windows"

```text
Idle ──bấm "Đổi tên máy"──> Elevating (chờ UAC)
Elevating ──huỷ/không quyền──> Idle + lỗi RENAME_CANCELLED / RENAME_ELEVATION_BLOCKED (không đổi gì)
Elevating ──helper lỗi──> Idle + lỗi RENAME_FAILED / RENAME_DOMAIN_JOINED
Elevating ──helper ok──> Syncing (đổi tên trong mạng nếu Connected) ──> AskRestart
AskRestart ──"Để sau"──> Idle, host.pending = tên mới
AskRestart ──"Khởi động lại ngay"──> ConfirmRestart ──xác nhận──> shutdown /r
```

Fedora: `Elevating` → `Syncing` → `Idle` (không có `AskRestart`).
