mod support;

use std::io::Write;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use polym_gateway::admin::invite;
use polym_gateway::admin::smb_rotate::{self, SambaPassword};
use polym_gateway::netbird::NetbirdClient;
use polym_gateway::secrets::Redacted;
use serde_json::json;
use support::{SMB_PASSWORD, TestEnv, call, get, mock_netbird, post_json};
use tracing_subscriber::fmt::MakeWriter;

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<u8>>>);

impl Write for Capture {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buf);
        Ok(buf.len())
    }
    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl<'a> MakeWriter<'a> for Capture {
    type Writer = Capture;
    fn make_writer(&'a self) -> Self::Writer {
        self.clone()
    }
}

struct FailingSamba(Mutex<Option<String>>);

#[async_trait]
impl SambaPassword for FailingSamba {
    async fn set(&self, _user: &str, password: &Redacted) -> Result<(), String> {
        *self.0.lock().unwrap() = Some(password.expose().to_string());
        Err("smbpasswd: failed".into())
    }
}

const DEV: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";
const LAN: [u8; 4] = [172, 30, 0, 10];
const ALICE: [u8; 4] = [100, 89, 0, 2];
const NEW_PW: &str = "Bi-Mat-Moi-2026";
const NEW_PW_2: &str = "Bi-Mat-Lan-Hai-7";

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secrets_never_reach_the_logs() {
    let logs = Capture::default();
    tracing_subscriber::fmt().json().with_max_level(tracing::Level::TRACE).with_writer(logs.clone()).init();

    let env = TestEnv::new().await;
    mock_netbird::mount_invite_ok(&env.server).await;

    let r = call(&env.private(), ALICE, post_json("POST", "/recovery/enroll", &json!({ "device_id": DEV })))
        .await;
    let key = r.json()["recovery_key"].as_str().unwrap().to_string();

    let body = json!({ "email": "alice@example.test", "device_id": DEV, "recovery_key": key, "new_password": NEW_PW });
    let r = call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/password/reset", &body)).await;
    assert_eq!(r.json()["ok"], true);

    env.setter.fail.store(true, std::sync::atomic::Ordering::Relaxed);
    let r = call(
        &env.private(),
        ALICE,
        post_json("POST", "/password/reset", &json!({ "new_password": NEW_PW_2 })),
    )
    .await;
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");

    let r = call(&env.private(), ALICE, get("/smb-credential")).await;
    assert_eq!(r.json()["password"], SMB_PASSWORD);

    let nb = NetbirdClient::new(&env.server.uri(), env.dir.path().join("pat")).unwrap();
    let args =
        invite::InviteArgs {
            email: "new@example.test".into(), name: "Mới".into(), days: 3, groups: vec![]
        };
    invite::run(&nb, "vpn.example.test", args).await.unwrap();

    let smb_file = env.dir.path().join("smb-password");
    let samba = FailingSamba(Mutex::new(None));
    let _ = smb_rotate::run(&env.state.db, &smb_file, "polym", &samba).await;
    let rotated = samba.0.lock().unwrap().clone().unwrap();

    let text = String::from_utf8(logs.0.lock().unwrap().clone()).unwrap();
    assert!(text.contains("audit"), "capture is not receiving events");
    for (what, secret) in [
        ("new password", NEW_PW),
        ("second new password", NEW_PW_2),
        ("recovery key", key.as_str()),
        ("PAT", mock_netbird::TEST_PAT),
        ("samba password", SMB_PASSWORD),
        ("rotated samba password", rotated.as_str()),
    ] {
        assert!(!text.contains(secret), "{what} leaked into logs");
    }
}
