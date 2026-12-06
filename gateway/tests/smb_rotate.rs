use std::sync::Mutex;

use async_trait::async_trait;
use polym_gateway::admin::smb_rotate::{self, SambaPassword};
use polym_gateway::secrets::Redacted;

#[derive(Default)]
struct Stub {
    fail: bool,
    seen: Mutex<Vec<(String, String)>>,
}

#[async_trait]
impl SambaPassword for Stub {
    async fn set(&self, user: &str, password: &Redacted) -> Result<(), String> {
        self.seen.lock().unwrap().push((user.into(), password.expose().into()));
        if self.fail { Err("smbpasswd: failed".into()) } else { Ok(()) }
    }
}

fn setup() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("smb-password");
    std::fs::write(&file, "Old-Smb-Pass-1\n").unwrap();
    (dir, file)
}

#[tokio::test]
async fn failure_keeps_old_password_and_removes_new_file() {
    let (dir, file) = setup();
    let db = polym_gateway::db::open_memory().await.unwrap();
    let stub = Stub { fail: true, ..Default::default() };
    let err = smb_rotate::run(&db, &file, "polym", &stub).await.unwrap_err();
    assert_eq!(err.exit_code(), 3);
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "Old-Smb-Pass-1\n");
    assert!(!dir.path().join("smb-password.new").exists());
    let tried = stub.seen.lock().unwrap()[0].1.clone();
    assert!(!err.to_string().contains(&tried));

    let row: (String, String) =
        sqlx::query_as("SELECT action, result FROM audit").fetch_one(&db).await.unwrap();
    assert_eq!(row, ("smb_rotate".into(), "UPSTREAM_UNAVAILABLE".into()));
}

#[tokio::test]
async fn success_replaces_file_atomically_without_printing_password() {
    let (dir, file) = setup();
    let db = polym_gateway::db::open_memory().await.unwrap();
    let stub = Stub::default();
    let report = smb_rotate::run(&db, &file, "polym", &stub).await.unwrap();

    let (user, pw) = stub.seen.lock().unwrap()[0].clone();
    assert_eq!(user, "polym");
    assert_eq!(pw.len(), 24);
    assert!(pw.bytes().all(|b| b.is_ascii_alphanumeric()));
    assert_eq!(std::fs::read_to_string(&file).unwrap(), format!("{pw}\n"));
    assert!(!dir.path().join("smb-password.new").exists());
    assert_eq!(report.text, "Đã đổi mật khẩu Samba.");
    assert!(!report.text.contains(&pw) && !report.json.to_string().contains(&pw));

    let row: (String, String) =
        sqlx::query_as("SELECT action, result FROM audit").fetch_one(&db).await.unwrap();
    assert_eq!(row, ("smb_rotate".into(), "ok".into()));
}

#[tokio::test]
async fn leftover_new_file_from_a_crash_is_replaced() {
    let (dir, file) = setup();
    std::fs::write(dir.path().join("smb-password.new"), "stale").unwrap();
    let db = polym_gateway::db::open_memory().await.unwrap();
    smb_rotate::run(&db, &file, "polym", &Stub::default()).await.unwrap();
    assert!(!dir.path().join("smb-password.new").exists());
    assert_ne!(std::fs::read_to_string(&file).unwrap(), "Old-Smb-Pass-1\n");
}

#[test]
fn random_passwords_differ() {
    let a = smb_rotate::random_password();
    let b = smb_rotate::random_password();
    assert_ne!(a.expose(), b.expose());
}
