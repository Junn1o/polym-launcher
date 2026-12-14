mod support;

use std::sync::{Arc, Mutex};

use polym_core::diag::{DiagnosticBundle, LOG_TAIL_LINES, drive_line, read_log_tail};
use polym_core::flow::supervisor::{ApproveOrigin, Deps, Handle};
use polym_core::invite::client::InviteClient;
use polym_core::onboard::OnboardClient;
use polym_core::site::Site;
use serde_json::json;
use support::{FakeCli, FakePrivate, FakeStore, Flag, secret};
use wiremock::matchers::{method, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

const PASSWORD: &str = "Bí-Mật 2026 Xyz";

#[derive(Clone)]
struct FileWriter(Arc<Mutex<std::fs::File>>);

impl std::io::Write for FileWriter {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.lock().unwrap().flush()
    }
}

#[tokio::test]
async fn logs_and_diagnostics_never_hold_the_password_or_full_token() {
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("launcher.log");
    let file = FileWriter(Arc::new(Mutex::new(std::fs::File::create(&log_path).unwrap())));
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || file.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/api/users/invites/nbi_[A-Za-z0-9]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"email":"an@cty.vn","name":"An","expires_at":"2099-01-01T00:00:00Z","valid":true,"invited_by":"Admin"}),
        ))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/api/users/invites/nbi_[A-Za-z0-9]+/accept$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success":true})))
        .up_to_n_times(1)
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/api/users/invites/nbi_[A-Za-z0-9]+/accept$"))
        .respond_with(ResponseTemplate::new(400).set_body_json(json!({"message":"password too weak"})))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path_regex("^/polym/onboard/pending$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"id":"u1","name":"A","email":"a@gmail.com","idp":"google","registered_at_estimate":"2026-12-06T06:30:54Z"}
        ])))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/polym/onboard/approve$"))
        .respond_with(
            ResponseTemplate::new(409).set_body_json(json!({"error":{"code":"NOT_PENDING","message":""}})),
        )
        .mount(&server)
        .await;

    let site = Site::with_bases(
        "vpn.junnio.online",
        &server.uri(),
        &format!("{}/polym/onboard", server.uri()),
        &server.uri(),
    );
    let deps = Deps {
        cli: FakeCli::new("idle") as _,
        onboard: Arc::new(OnboardClient::new(&site.onboard_base)),
        invites: Arc::new(InviteClient::new(&site.api_base)),
        features: Arc::new(Flag(true)),
        private: FakePrivate::new() as _,
        store: FakeStore::new() as _,
        site,
    };
    let handle = Handle::start(deps);
    let token = format!("nbi_{}", "Qw9".repeat(12));
    let link = format!("https://vpn.junnio.online/invite?token={token}");

    handle.invite_lookup(&link).await.unwrap();
    handle.invite_accept(&link, secret(PASSWORD), secret(PASSWORD)).await.unwrap();
    handle.invite_accept(&token, secret(PASSWORD), secret(PASSWORD)).await.unwrap_err();
    handle.pending_list().await.unwrap();
    handle.pending_approve("u1", ApproveOrigin::Menu).await.unwrap_err();
    let offline = InviteClient::new("http://127.0.0.1:9");
    let t = polym_core::invite::input::parse_invite_input(&token, "vpn.junnio.online").unwrap();
    use polym_core::invite::client::Invites;
    offline.accept(&t, &secret(PASSWORD)).await.unwrap_err();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("nbi_Qw"), "log phải có mã rút gọn để admin tra cứu:\n{log}");
    assert!(log.contains("đã tạo tài khoản"));
    assert!(!log.contains(PASSWORD), "log chứa mật khẩu:\n{log}");
    assert!(!log.contains(&token), "log chứa mã mời đầy đủ:\n{log}");

    let bundle = DiagnosticBundle {
        code: "WEAK_PASSWORD".into(),
        launcher_version: "0.1.0".into(),
        os: "test".into(),
        netbird_version: None,
        details: None,
        log_tail: format!("{}\nlookup {token}", read_log_tail(&log_path, LOG_TAIL_LINES)),
    };
    let text = bundle.render();
    assert!(!text.contains(PASSWORD));
    assert!(!text.contains(&token));
}

const RECOVERY_KEY: &str = "RkEy-Rat-De-Nhan-Ra-0123456789abcdefghijk";
const NEW_PASSWORD: &str = "Moi-Bi-Mat 2027 Qrs";

#[tokio::test]
async fn reset_logs_never_hold_the_recovery_key_or_new_password() {
    use polym_core::private::PrivateClient;
    use polym_core::recovery::MachineStore;

    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("launcher.log");
    let file = FileWriter(Arc::new(Mutex::new(std::fs::File::create(&log_path).unwrap())));
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || file.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/me$"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"email":"an@cty.vn","name":"An","role":"user","idp":"local"})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/recovery/enroll$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"recovery_key": RECOVERY_KEY})))
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/password/reset$"))
        .respond_with(
            ResponseTemplate::new(403).set_body_json(json!({"error":{"code":"UNKNOWN_PEER","message":""}})),
        )
        .mount(&server)
        .await;
    Mock::given(method("POST"))
        .and(path_regex("^/polym/onboard/password/reset$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({})))
        .mount(&server)
        .await;

    let site = Site::with_bases(
        "vpn.junnio.online",
        &server.uri(),
        &format!("{}/polym/onboard", server.uri()),
        &server.uri(),
    );
    let store = FakeStore::new();
    let deps = Deps {
        cli: FakeCli::new("connected") as _,
        onboard: Arc::new(OnboardClient::new(&site.onboard_base)),
        invites: Arc::new(InviteClient::new(&site.api_base)),
        features: Arc::new(Flag(true)),
        private: Arc::new(PrivateClient::new(&site.private_base)),
        store: Arc::clone(&store) as _,
        site,
    };
    let handle = Handle::start(deps);
    for _ in 0..100 {
        if store.entries().map(|e| !e.is_empty()).unwrap_or(false) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    assert_eq!(store.key("an@cty.vn").as_deref(), Some(RECOVERY_KEY), "khoá phải được đăng ký");

    // Connected: the private gateway refuses the peer, so the key path runs as well.
    handle.password_reset(None, secret(NEW_PASSWORD), secret(NEW_PASSWORD)).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;

    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("đã đặt lại mật khẩu"), "{log}");
    assert!(!log.contains(RECOVERY_KEY), "log chứa khoá khôi phục:\n{log}");
    assert!(!log.contains(NEW_PASSWORD), "log chứa mật khẩu mới:\n{log}");
    assert!(!format!("{:?}", store.entries().unwrap()).contains(RECOVERY_KEY), "Debug in ra khoá");

    let bundle = DiagnosticBundle {
        code: "INVALID_KEY".into(),
        launcher_version: "0.1.0".into(),
        os: "test".into(),
        netbird_version: None,
        details: None,
        log_tail: read_log_tail(&log_path, LOG_TAIL_LINES),
    };
    let text = bundle.render();
    assert!(!text.contains(RECOVERY_KEY));
    assert!(!text.contains(NEW_PASSWORD));
}

// specs/004-network-drives/contracts/tauri-ipc.md: drive line in the admin bundle.
#[test]
fn bundle_shows_the_failing_drive_only_when_there_is_one() {
    let mut bundle = DiagnosticBundle {
        code: "DRIVE_LETTER_TAKEN".into(),
        launcher_version: "0.1.0".into(),
        os: "test".into(),
        netbird_version: None,
        details: None,
        log_tail: String::new(),
    };
    let plain = bundle.render();
    assert!(!plain.contains("Ổ:"), "{plain}");
    assert!(plain.starts_with(
        "Mã lỗi: DRIVE_LETTER_TAKEN\nPolym launcher: 0.1.0\nHệ điều hành: test\nNetBird: không rõ\n---"
    ));

    bundle.details = Some(drive_line('T', "polym-tool", Some("100.89.253.110"), Some(85)));
    let text = bundle.render();
    assert!(text.contains("\nỔ: T: (polym-tool) — Máy chủ: 100.89.253.110 — Mã Windows: 85\n---"), "{text}");

    let unknown = drive_line('P', "polym-share", None, None);
    assert_eq!(unknown, "Ổ: P: (polym-share) — Máy chủ: không rõ — Mã Windows: không có");
}

const SAMBA_PASSWORD: &str = "Samba-Rat-De-Nhan-Ra 4242";

// SC-006: the shared Samba password never reaches the log, the drives snapshot or the admin bundle.
#[tokio::test]
async fn samba_password_stays_out_of_logs_and_diagnostics() {
    use std::time::Duration;

    use polym_core::drives::worker::{DrivesDeps, DrivesHandle};
    use polym_core::drives::{DriveKind, DriveState};
    use polym_core::flow::state::{AppState, ConnectedInfo, Snapshot};
    use polym_core::private::{Private, PrivateClient};
    use support::{FakeConfig, FakeDriveOs, SERVER_IP};

    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("launcher.log");
    let file = FileWriter(Arc::new(Mutex::new(std::fs::File::create(&log_path).unwrap())));
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || file.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path_regex("^/smb-credential$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(
            json!({"host":"polym-server.netbird.selfhosted","ip":"100.89.253.110","user":"polym","password":SAMBA_PASSWORD}),
        ))
        .mount(&server)
        .await;
    let private = Arc::new(PrivateClient::new(&server.uri()));
    let cred = private.smb_credential().await.unwrap();
    assert!(!format!("{cred:?}").contains(SAMBA_PASSWORD), "Debug in ra mật khẩu");

    let os = FakeDriveOs::new();
    os.fail_map('P', &[1326]);
    os.fail_map('R', &[53, 53, 53, 53, 53]);
    let info = ConnectedInfo { ip: "100.89.10.5".into(), name: "may-an".into(), peers_online: 1 };
    let (_net, rx) = tokio::sync::watch::channel(Snapshot::new(&AppState::Connected(info), false, None));
    let deps = DrivesDeps {
        os: os.clone(),
        config: FakeConfig::new(),
        private,
        retry_delays: vec![Duration::from_millis(1); 4],
        offline_grace: None,
    };
    let drives = DrivesHandle::start(deps, rx);
    let mut watch = drives.subscribe();
    tokio::time::timeout(
        Duration::from_secs(5),
        watch.wait_for(|s| {
            !s.busy
                && s.drives
                    .iter()
                    .all(|d| d.state != DriveState::Connecting && d.state != DriveState::Waiting)
        }),
    )
    .await
    .expect("ổ mạng không xong")
    .unwrap();
    assert_eq!(os.creds.lock().unwrap().get(&SERVER_IP).map(String::as_str), Some(SAMBA_PASSWORD));

    let snap = serde_json::to_string(&drives.snapshot()).unwrap();
    assert!(!snap.contains(SAMBA_PASSWORD), "{snap}");
    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("ổ mạng"), "{log}");
    assert!(log.contains("1326"), "log phải có mã lỗi gốc:\n{log}");
    assert!(!log.contains(SAMBA_PASSWORD), "log chứa mật khẩu Samba:\n{log}");

    let bundle = DiagnosticBundle {
        code: "SMB_UNREACHABLE".into(),
        launcher_version: "0.1.0".into(),
        os: "test".into(),
        netbird_version: None,
        details: Some(drive_line('R', DriveKind::Release.share(), Some("100.89.253.110"), Some(53))),
        log_tail: read_log_tail(&log_path, LOG_TAIL_LINES),
    };
    assert!(!bundle.render().contains(SAMBA_PASSWORD));
}

#[tokio::test]
async fn transfer_logs_and_diagnostics_never_name_the_files() {
    use polym_core::diag::transfer_line;
    use polym_core::transfer::State;
    use support::transfer::{NodeOpts, node, peer, test_config, until};

    const SECRET_NAME: &str = "hop-dong-mat-2026.pdf";
    let dir = tempfile::tempdir().unwrap();
    let log_path = dir.path().join("launcher.log");
    let file = FileWriter(Arc::new(Mutex::new(std::fs::File::create(&log_path).unwrap())));
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_ansi(false)
        .with_writer(move || file.clone())
        .finish();
    let _guard = tracing::subscriber::set_default(subscriber);

    let mut b = node(NodeOpts::default());
    *b.directory.peers.lock().unwrap() = vec![peer("pa", "An", "127.0.0.1")];
    until(&mut b.view, "receiving", |v| v.receiving).await;
    let mut cfg = test_config();
    cfg.peer_port = b.handle.local_addr().unwrap().port();
    let mut a = node(NodeOpts { config: cfg, receive: false, ..Default::default() });
    *a.directory.peers.lock().unwrap() = vec![peer("pb", "Bình", "127.0.0.1")];
    let src = a.tmp.path().join(SECRET_NAME);
    std::fs::write(&src, "nội dung").unwrap();
    {
        let h = b.handle.clone();
        let mut v = b.view.clone();
        tokio::spawn(async move {
            let o = until(&mut v, "offer", |v| !v.offers.is_empty()).await;
            h.answer(o.offers[0].id, true);
        });
    }
    let id = a.handle.send("pb", vec![src]).await.unwrap();
    until(&mut a.view, "done", |v| v.active.iter().any(|t| t.id == id && t.state == State::Done)).await;

    let log = std::fs::read_to_string(&log_path).unwrap();
    assert!(log.contains("polym_core::transfer"), "{log}");
    assert!(!log.contains(SECRET_NAME), "{log}");
    assert!(!log.contains("nội dung"), "{log}");
    let line = transfer_line(true, "Bình", 1, 9, Some("P2P_HASH_MISMATCH"));
    assert_eq!(line, "Gửi file cho: Bình — 1 file, 9 byte — Mã lỗi: P2P_HASH_MISMATCH");
}

#[test]
fn update_line_names_both_versions_and_the_code() {
    use polym_core::diag::update_line;
    assert_eq!(
        update_line("0.2.0", Some("0.3.0"), Some("UPDATE_SIGNATURE")),
        "Cập nhật: 0.2.0 → 0.3.0 — Mã: UPDATE_SIGNATURE"
    );
    assert_eq!(update_line("0.2.0", None, None), "Cập nhật: 0.2.0 → không rõ — Mã: không có");
}

#[test]
fn rename_line_names_the_kind_the_code_and_the_windows_error() {
    use polym_core::diag::rename_line;
    assert_eq!(
        rename_line(true, "KETOAN-AN", Some("RENAME_FAILED"), Some(5)),
        "Đổi tên máy: KETOAN-AN — Mã: RENAME_FAILED — Mã Windows: 5"
    );
    assert_eq!(
        rename_line(false, "may-an", Some("NAME_TAKEN"), None),
        "Đổi tên trong mạng: may-an — Mã: NAME_TAKEN — Mã Windows: không có"
    );
}
