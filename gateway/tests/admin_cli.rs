mod support;

use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use support::mock_netbird;
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const DEV_A: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";
const DEV_B: &str = "7a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";

const TOOLS: &str = r#"schema = 1

[[category]]
id = "util"
name = "Tiện ích"

[[tool]]
id = "cleanup"
name = "Dọn file tạm"
category = "util"
icon = "lucide:trash-2"
kind = "bat"
entry = "cleanup/run.bat"
"#;

struct Fixture {
    dir: TempDir,
    server: MockServer,
    config: PathBuf,
}

fn write_private(path: &Path, value: &str) {
    std::fs::write(path, value).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o640)).unwrap();
    }
}

impl Fixture {
    async fn new() -> Self {
        let server = mock_netbird::start().await;
        let dir = tempfile::tempdir().unwrap();
        let p = |n: &str| dir.path().join(n).display().to_string();
        write_private(&dir.path().join("pat"), mock_netbird::TEST_PAT);
        write_private(&dir.path().join("smb-password"), "Old-Smb-Pass-1");
        std::fs::write(dir.path().join("launcher.toml"), TOOLS).unwrap();
        let config = dir.path().join("gateway.toml");
        std::fs::write(
            &config,
            format!(
                r#"domain = "vpn.example.test"
netbird_api = "{api}"
pat_file = '{pat}'
smb_password_file = '{smb}'
smb_user = "polym"
onboard_listen = "127.0.0.1:0"
trusted_proxy = "172.30.0.10"
private_listen = "127.0.0.1:0"
server_wt0_ip = "100.89.253.110"
netbird_container = "netbird-server"
release_dir = '{release}'
tool_config = '{tools}'
db_path = '{db}'
netbird_range = "100.64.0.0/10"
"#,
                api = server.uri(),
                pat = p("pat"),
                smb = p("smb-password"),
                release = p("release"),
                tools = p("launcher.toml"),
                db = p("gateway.db"),
            ),
        )
        .unwrap();
        Self { dir, server, config }
    }

    async fn run(&self, args: &[&str]) -> (i32, String, String) {
        let out = tokio::process::Command::new(env!("CARGO_BIN_EXE_polym-admin"))
            .arg("--config")
            .arg(&self.config)
            .args(args)
            .output()
            .await
            .unwrap();
        (
            out.status.code().unwrap_or(-1),
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    }

    fn db_path(&self) -> PathBuf {
        self.dir.path().join("gateway.db")
    }
}

#[tokio::test]
async fn invite_sends_contract_body_and_prints_link() {
    let f = Fixture::new().await;
    mock_netbird::mount_invite_ok(&f.server).await;

    let (code, out, err) = f
        .run(&["invite", "new@example.test", "Người Mới", "--days", "5", "--group", "g1", "--group", "g2"])
        .await;
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("Link: https://vpn.example.test/invite?token=nbi_Xk5Lz9mP2vQwRtYu1aN3bC4dE5fGh0ABC123"),
        "{out}"
    );
    assert!(out.contains("Hết hạn: 2026-12-09T00:00:00Z"), "{out}");

    let (code, out, _) = f.run(&["--json", "invite", "b@example.test", "B"]).await;
    assert_eq!(code, 0);
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["expires_at"], "2026-12-09T00:00:00Z");

    let bodies: Vec<Value> = f
        .server
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.method.as_str() == "POST")
        .map(|r| serde_json::from_slice(&r.body).unwrap())
        .collect();
    assert_eq!(
        bodies,
        vec![
            json!({ "email": "new@example.test", "name": "Người Mới", "role": "user",
                    "auto_groups": ["g1", "g2"], "expires_in": 5 * 86400 }),
            json!({ "email": "b@example.test", "name": "B", "role": "user",
                    "auto_groups": [], "expires_in": 3 * 86400 }),
        ]
    );
}

#[tokio::test]
async fn invite_exit_codes() {
    let f = Fixture::new().await;
    assert_eq!(f.run(&["invite", "khong-phai-email", "X"]).await.0, 2);
    assert_eq!(f.run(&["invite", "a@example.test", "X", "--days", "0"]).await.0, 2);

    Mock::given(method("POST"))
        .and(path("/api/users/invites"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({ "message": "user exists" })))
        .mount(&f.server)
        .await;
    assert_eq!(f.run(&["invite", "a@example.test", "X"]).await.0, 1);

    mock_netbird::mount_all_fail(&f.server).await;
    let (code, out, _) = f.run(&["--json", "invite", "a@example.test", "X"]).await;
    assert_eq!(code, 3);
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["ok"], false);
    assert_eq!(v["exit"], 3);
}

#[tokio::test]
async fn list_pending_matches_onboard() {
    let f = Fixture::new().await;
    let (code, out, err) = f.run(&["--json", "list-pending"]).await;
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(out.trim()).unwrap();
    let mut ids: Vec<&str> = v.as_array().unwrap().iter().map(|u| u["id"].as_str().unwrap()).collect();
    ids.sort();
    assert_eq!(ids, vec!["u-carol", "u-dave"]);
    assert_eq!(v[0].as_object().unwrap().len(), 5);

    let (code, out, _) = f.run(&["list-pending"]).await;
    assert_eq!(code, 0);
    assert!(out.contains("carol@gmail.test") && out.contains("dave@example.test"), "{out}");
}

#[tokio::test]
async fn revoke_recovery_reports_count() {
    let f = Fixture::new().await;
    {
        let pool = polym_gateway::db::open(&f.db_path()).await.unwrap();
        let rec = polym_gateway::recovery::Recovery::default();
        for dev in [DEV_A, DEV_B] {
            let key = polym_gateway::recovery::generate_key();
            rec.enroll(&pool, "u-alice", "alice@example.test", dev, key.expose()).await.unwrap();
        }
        pool.close().await;
    }
    let (code, out, err) = f.run(&["revoke-recovery", "ALICE@Example.test"]).await;
    assert_eq!(code, 0, "{err}");
    assert_eq!(out.trim(), "Đã thu hồi 2 khoá");
    let (code, out, _) = f.run(&["revoke-recovery", "alice@example.test"]).await;
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "Đã thu hồi 0 khoá");

    let pool = polym_gateway::db::open(&f.db_path()).await.unwrap();
    let n: (i64,) = sqlx::query_as("SELECT count(*) FROM audit WHERE action = 'recovery_revoke'")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n.0, 2);
    assert_eq!(f.run(&["revoke-recovery", "sai"]).await.0, 2);
}

#[tokio::test]
async fn validate_tools_reports_lines() {
    let f = Fixture::new().await;
    let (code, out, _) = f.run(&["validate-tools"]).await;
    assert_eq!(code, 0);
    assert_eq!(out.trim(), "Hợp lệ: 1 công cụ, 1 nhóm");

    let bad = f.dir.path().join("bad.toml");
    std::fs::write(
        &bad,
        TOOLS.replace("schema = 1", "schema = 2").replace("kind = \"bat\"", "kind = \"sh\""),
    )
    .unwrap();
    let (code, _, err) = f.run(&["validate-tools", bad.to_str().unwrap()]).await;
    assert_eq!(code, 1);
    assert!(err.lines().count() >= 2, "{err}");
    assert!(err.lines().all(|l| l.starts_with("dòng ")), "{err}");
}

#[tokio::test]
async fn usage_errors_exit_2() {
    let f = Fixture::new().await;
    assert_eq!(f.run(&["khong-co-lenh"]).await.0, 2);
    assert_eq!(f.run(&["invite"]).await.0, 2);
    assert_eq!(f.run(&["revoke-recovery"]).await.0, 2);
}
