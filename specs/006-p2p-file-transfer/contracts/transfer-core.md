# Contract: `polym-core::transfer`

Logic không phụ thuộc Tauri. Phần riêng Windows nằm sau trait, hiện thực ở `launcher/src-tauri/src/transfer_win.rs`.

## Trait

```rust
pub trait ReceiveOs: Send + Sync + 'static {
    fn free_space(&self, dir: &Path) -> io::Result<u64>;
    fn hide(&self, dir: &Path) -> io::Result<()>;          // đặt thuộc tính Hidden cho .polym-incoming
    fn downloads_dir(&self) -> Option<PathBuf>;
}

#[async_trait]
pub trait Directory: Send + Sync {                          // gateway private
    async fn peers(&self) -> Result<Vec<PeerEntry>, LauncherError>;
    async fn users(&self) -> Result<Vec<UserEntry>, LauncherError>;
    async fn presence(&self, receiving: bool) -> Result<(), LauncherError>;
}

pub trait InboxFs: Send + Sync + 'static {                  // gọi trong spawn_blocking, có timeout 10 s
    fn list(&self, root: &Path) -> io::Result<Vec<Batch>>;
    fn send(&self, root: &Path, to: &str, meta: &Meta, files: &[PathBuf], progress: &dyn Fn(u64)) -> Result<(), InboxError>;
    fn save(&self, batch: &Batch, file: usize, dest: &Path) -> Result<PathBuf, InboxError>;
    fn remove_batch(&self, batch: &Batch) -> io::Result<()>;
}
```

`PrivateClient` có sẵn hiện thực `Directory`. Test dùng `FakeDirectory`, `FakeReceiveOs`, thư mục tạm cho
`InboxFs` thật (`StdInboxFs`, chỉ dùng `std::fs`).

## Hàm thuần (test-first)

- `safe_name(&str) -> String` và `unique_path(dir, name, exists) -> PathBuf` (R6).
- `in_range(ip, cidr)`, `range_from_status(&NetbirdStatus) -> Cidr` (R2).
- `retry_delay(attempt) -> Duration`, `Progress::rate()/eta()` (R7, R13).
- `History::push/prune` (500 mục, 90 ngày).

## Handle

```rust
pub struct TransferDeps { os, directory, inbox, state_dir, settings: Arc<dyn ReceiveSettings>, notify: Arc<dyn Notify> }

pub fn spawn(deps, snapshot: watch::Receiver<Snapshot>, drives: watch::Receiver<DrivesSnapshot>,
             features: Arc<SharedFeatures>) -> TransferHandle;

impl TransferHandle {
    pub fn subscribe(&self) -> watch::Receiver<TransfersView>;
    pub async fn set_receiving(&self, on: bool) -> Result<(), LauncherError>;   // bind ngay, lỗi thì về tắt
    pub async fn directory(&self) -> Result<DirectoryView, LauncherError>;      // peers + users
    pub async fn send(&self, to: PeerId, files: Vec<PathBuf>) -> Result<TransferId, LauncherError>;
    pub async fn send_inbox(&self, to: UserId, files: Vec<PathBuf>) -> Result<TransferId, LauncherError>;
    pub async fn resume(&self, id: TransferId) -> Result<(), LauncherError>;
    pub async fn cancel(&self, id: TransferId);
    pub async fn answer(&self, offer: OfferId, accept: bool);
    pub async fn inbox_save(&self, batch: BatchId) -> Result<(), LauncherError>;
    pub async fn inbox_skip(&self);                                               // ẩn thông báo tới lần chạy sau
    pub async fn history(&self) -> Vec<HistoryEntry>;
    pub async fn dismiss(&self, id: TransferId);                                  // bỏ khỏi danh sách đang hiện
}
```

`Notify` (hiện thực ở `src-tauri`): `offer_arrived(&OfferView)` (dựng cửa sổ, always-on-top, toast),
`received(&str sender, usize n, &Path dir)` (toast "Đã nhận N file từ …", không có nút; "Mở thư mục" nằm trên thẻ
lần nhận), `inbox(&InboxView)`, `receiving(bool)`
(khay).

## Mã lỗi mới (`LauncherError`)

`P2P_UNREACHABLE`, `P2P_DECLINED`, `P2P_TIMEOUT`, `P2P_NOT_RECEIVING`, `P2P_NO_SPACE`, `P2P_HASH_MISMATCH`,
`P2P_INTERRUPTED`, `P2P_FILE_CHANGED`, `P2P_FILE_READ`, `P2P_PORT_BUSY`, `P2P_OLD_VERSION`, `P2P_BUSY`,
`INBOX_NOT_READY`, `INBOX_WRITE`, `INBOX_HASH_MISMATCH`. Câu tiếng Việt ở [ui-screens.md](./ui-screens.md).
