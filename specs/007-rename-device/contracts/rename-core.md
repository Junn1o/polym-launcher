# Contract: `polym-names` và `polym-core::rename`

## `crates/polym-names` (thuần, không dependency)

```rust
pub enum NameKind { Network, Windows, Linux }
pub enum Rule { NotEmpty, MaxLen(usize), AllowedChars, NoEdgeDash, NotAllDigits, Changed }
pub struct RuleResult { pub rule: Rule, pub met: bool }
pub struct NameReport { pub ok: bool, pub rules: Vec<RuleResult>, pub suggestion: Option<String> }

pub fn check(kind: NameKind, name: &str, current: Option<&str>) -> NameReport;
pub fn suggest(kind: NameKind, raw: &str) -> String;   // có thể rỗng nếu không còn ký tự hợp lệ
pub fn sync_name(host: &str) -> String;                // chữ thường; hợp lệ theo Network nếu host hợp lệ theo Windows/Linux
```

- `current = None` bỏ điều kiện `Changed` (helper dùng).
- `suggestion` chỉ có khi `raw` chứa ký tự cần đổi và `suggest(raw)` khác rỗng, khác `raw`.
- `check` không cắt khoảng trắng hai đầu ngầm: khoảng trắng là ký tự không hợp lệ, gợi ý sẽ bỏ nó.

### Bảng test (viết trước, SC-002)

| Loại | Tên | `ok` | Điều kiện sai / gợi ý |
|---|---|---|---|
| Network | `may-ke-toan-an` | ✓ | |
| Network | `""` | ✗ | `NotEmpty` |
| Network | 63 × `a` / 64 × `a` | ✓ / ✗ | `MaxLen(63)` |
| Network | `-a`, `a-` | ✗ | `NoEdgeDash` |
| Network | `Máy của An` | ✗ | `AllowedChars`; gợi ý `may-cua-an` |
| Network | `Đặng_Văn  Tú!` | ✗ | gợi ý `dang-van-tu` |
| Network | `MAY-AN` với current `may-an` | ✗ | `AllowedChars`, `Changed` |
| Network | `may-an` với current `May-An` | ✗ | `Changed` |
| Windows | `KETOAN-AN` | ✓ | |
| Windows | 15 / 16 ký tự | ✓ / ✗ | `MaxLen(15)`, không cắt ngầm |
| Windows | `12345` | ✗ | `NotAllDigits` |
| Windows | `PC 01` | ✗ | gợi ý `pc-01` |
| Linux | `fedora-chu` | ✓ | |
| — | `sync_name("KETOAN-AN")` | | `ketoan-an` |

Mọi `suggestion` trong bảng phải tự qua `check` cùng loại (test thuộc tính trên danh sách chuỗi mẫu).

## `crates/polym-core/src/rename/`

```rust
pub enum Platform { Windows, Linux }

// async fn trong trait như `Private`, `Directory`; dùng qua generic, không qua `dyn`.
pub trait HostOs: Send + Sync {
    fn platform(&self) -> Platform;
    fn current(&self) -> Result<String, LauncherError>;
    fn pending(&self) -> Option<String>;              // Linux: None
    fn domain_joined(&self) -> bool;                  // Linux: false
    async fn rename(&self, name: &str) -> Result<(), LauncherError>;   // một UAC / một pkexec
    async fn restart(&self) -> Result<(), LauncherError>;              // Linux: không gọi
}

pub async fn rename_network(p: &impl Private, current: Option<&str>, name: &str)
    -> Result<String, LauncherError>;      // kiểm check(Network) trước; trả tên gateway xác nhận

pub async fn rename_host(os: &impl HostOs, p: &impl Private, connected: bool, name: &str)
    -> Result<HostRenameOutcome, LauncherError>;
```

`Private` thêm `async fn rename_peer(&self, name: &str) -> Result<String, LauncherError>`: `PUT /peer-name`,
409 `NAME_TAKEN` → `LauncherError::NameTaken`, 400 → `RENAME_FAILED`, lỗi mạng như các route private khác
(`without_url()` trước khi log).

### Bảng test (fake `HostOs`, fake `Private`, viết trước)

| Tình huống | Kỳ vọng |
|---|---|
| `rename_network` tên sai quy tắc | `Err`, không gọi gateway |
| gateway 409 | `Err(NameTaken)` |
| gateway 200 `{name}` | `Ok(name)` |
| gateway 503 / timeout | `Err(UpstreamUnavailable / NoNetwork)` |
| `rename_host` tên sai quy tắc | `Err`, không gọi `HostOs::rename` |
| `HostOs::rename` → `RenameCancelled` | `Err(RenameCancelled)`, không gọi gateway (FR-017) |
| rename ok, `connected = false` | `network = Skipped` |
| rename ok, gateway ok | `network = Synced(sync_name(name))`, gateway nhận chữ thường |
| rename ok, gateway 409 | `Ok`, `network = Failed(NameTaken)` |
| `domain_joined = true` | `Err(RenameDomainJoined)`, không gọi `rename` |
| Windows | `needs_restart = true`; Linux: `false` |

Client `rename_peer` có test wiremock trong `tests/private_rename.rs` (200, 409, 400, 503).
