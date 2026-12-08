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
        drive: None,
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
        drive: None,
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
        drive: None,
        log_tail: String::new(),
    };
    let plain = bundle.render();
    assert!(!plain.contains("Ổ:"), "{plain}");
    assert!(plain.starts_with(
        "Mã lỗi: DRIVE_LETTER_TAKEN\nPolym launcher: 0.1.0\nHệ điều hành: test\nNetBird: không rõ\n---"
    ));

    bundle.drive = Some(drive_line('T', "polym-tool", Some("100.89.253.110"), Some(85)));
    let text = bundle.render();
    assert!(text.contains("\nỔ: T: (polym-tool) — Máy chủ: 100.89.253.110 — Mã Windows: 85\n---"), "{text}");

    let unknown = drive_line('P', "polym-share", None, None);
    assert_eq!(unknown, "Ổ: P: (polym-share) — Máy chủ: không rõ — Mã Windows: không có");
}
