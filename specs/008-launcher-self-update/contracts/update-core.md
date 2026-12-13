# Contract: `polym-core::update`

## Hàm thuần

```rust
pub fn parse(bytes: &[u8]) -> Result<Manifest, ManifestError>;
pub fn build(version: &str, min_supported: &str, notes: &str, windows: Option<(Url, String)>, fedora: Option<Url>)
    -> Result<String, ManifestError>;               // JSON đẹp, parse lại được
pub fn decide(current: &Version, m: &Manifest, target: Target) -> Decision;
pub fn verify(pubkey_b64: &str, signature_b64: &str, bytes: &[u8]) -> Result<(), SignatureError>;
pub const UPDATE_PUBKEY: &str;                       // trùng plugins.updater.pubkey trong tauri.conf.json
```

Bảng ca `decide` (test-first, `tests/update_decide.rs`), `current` / `version` / `min_supported`:

| current | version | min | Kết quả |
|---|---|---|---|
| 1.2.0 | 1.3.0 | 1.1.0 | Optional 1.3.0 |
| 1.0.0 | 1.3.0 | 1.1.0 | Required 1.3.0 |
| 1.3.0 | 1.3.0 | 1.1.0 | UpToDate |
| 1.4.0 | 1.3.0 | 1.1.0 | UpToDate (không hạ) |
| 1.0.0 | 0.9.0 | 1.1.0 | UpToDate (không hạ, log cảnh báo) |
| 1.2.0 | 1.3.0 | 1.5.0 | Required 1.3.0 (admin đặt sai, log cảnh báo) |
| 1.3.0-rc.1 | 1.3.0 | 1.0.0 | Optional 1.3.0 |
| 1.2.0 | 1.3.0 | 1.1.0, không có gói target | NoPackage |
| 1.0.0 | 1.3.0 | 1.1.0, không có gói target | NoPackage (không khoá) |

Bảng ca `verify` (test-first, `tests/update_verify.rs`, fixture `tests/fixtures/update/`): đúng → Ok; sửa 1 byte →
lỗi; chữ ký của khoá khác → lỗi; chữ ký rỗng / base64 hỏng / khoá hỏng → lỗi, không panic. Một test đọc
`launcher/src-tauri/tauri.conf.json` và so `plugins.updater.pubkey` với `UPDATE_PUBKEY`.

## Trait

```rust
pub trait UpdateSource: Send + Sync {        // gateway: GET /release, HEAD/GET /release/{file} có Range
    async fn manifest(&self) -> Result<Vec<u8>, LauncherError>;
    async fn size(&self, url: &Url) -> Result<u64, LauncherError>;
    async fn fetch(&self, url: &Url, from: u64, sink: &mut (dyn AsyncWrite + Unpin + Send),
                   progress: &dyn Fn(u64)) -> Result<FetchEnd, LauncherError>;   // Partial | Full (200)
}
pub trait UpdateOs: Send + Sync {
    fn free_space(&self, dir: &Path) -> std::io::Result<u64>;
}
pub trait Installer: Send + Sync {          // src-tauri: plugin updater; test: fake ghi lại lời gọi
    async fn install(&self, version: &Version, package: &Path) -> Result<(), LauncherError>;
}
```

`PrivateClient` cài `UpdateSource` (reqwest, `without_url()` khi log lỗi).

## Task và handle

```rust
pub struct UpdateConfig { pub dir: PathBuf, pub current: Version, pub target: Target,
                          pub period: Duration /* 6 h */, pub retry: Duration /* 15 phút */ }
pub fn spawn(cfg: UpdateConfig, deps: UpdateDeps, snapshot: watch::Receiver<Snapshot>) -> UpdateHandle;

impl UpdateHandle {
    pub fn view(&self) -> watch::Receiver<UpdateView>;
    pub async fn check_now(&self) -> Result<UpdateView, LauncherError>;   // nút "Kiểm tra cập nhật"
    pub async fn install(&self) -> Result<(), LauncherError>;            // chờ tải xong nếu cần, rồi Installer
    pub fn required(&self) -> bool;                                       // dùng cho chặn lệnh (R8)
}
```

Test task (`tests/update_worker.rs`, fake `UpdateSource`/`UpdateOs`/`Installer`, thời gian thật ngắn):
- Chưa `Connected` → không gọi `manifest`. `Connected` lần đầu → gọi đúng một lần.
- Hết `period` khi đang `Connected` → kiểm lại; lỗi mạng → thử lại sau `retry`.
- `Optional`/`Required` → tải nền tới `ready`; ngắt giữa chừng rồi kiểm lại → tải tiếp từ byte đã có (fake ghi `from`).
- Nguồn trả 200 khi xin Range → ghi lại từ đầu.
- Chữ ký sai → xoá thư mục, `UPDATE_SIGNATURE`, không tải lại cùng phiên bản trong phiên.
- Thiếu chỗ trống → `UPDATE_DISK_FULL`, không tạo `.part`.
- Thư mục phiên bản cũ bị xoá khi bắt đầu tải bản mới.
- Fedora: `available` có `fedora_url`, không tải.
- `install` khi chưa `ready` → chờ tải xong; `Installer` nhận đúng đường dẫn và phiên bản.
- Manifest hỏng → `phase` không thành `error` ở lần tự động, `check_now` trả lỗi rõ.
