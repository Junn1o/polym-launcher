mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::{TestEnv, call, post_json};

const LAN: [u8; 4] = [172, 30, 0, 10];
const ALICE: [u8; 4] = [100, 89, 0, 2];
const BOB: [u8; 4] = [100, 89, 0, 3];
const ADMIN: [u8; 4] = [100, 89, 0, 4];
const ERIN: [u8; 4] = [100, 89, 0, 5];
const OWNER: [u8; 4] = [100, 89, 0, 6];
const STRANGER: [u8; 4] = [100, 89, 0, 99];
const DEV: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";

async fn enroll_from(env: &TestEnv, from: [u8; 4], device: &str) -> support::Resp {
    call(&env.private(), from, post_json("POST", "/recovery/enroll", &json!({ "device_id": device }))).await
}

async fn onboard_reset(env: &TestEnv, key: &str) -> String {
    let body = json!({ "email": "alice@example.test", "device_id": DEV, "recovery_key": key,
                       "new_password": "Moi-Matkhau-2026" });
    let r = call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/password/reset", &body)).await;
    if r.status == StatusCode::OK { "ok".into() } else { r.code() }
}

#[tokio::test]
async fn enroll_returns_key_once_and_stores_only_a_hash() {
    let env = TestEnv::new().await;
    let r = enroll_from(&env, ALICE, DEV).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.json());
    assert_eq!(r.headers.get("cache-control").unwrap(), "no-store");
    let key = r.json()["recovery_key"].as_str().unwrap().to_string();
    assert_eq!(key.len(), 43);
    assert!(polym_gateway::recovery::valid_key_format(&key));

    let rows: Vec<(String, String, String, String)> =
        sqlx::query_as("SELECT user_id, email, device_id, key_hash FROM recovery")
            .fetch_all(&env.state.db)
            .await
            .unwrap();
    assert_eq!(rows.len(), 1);
    let (user_id, email, device_id, hash) = &rows[0];
    assert_eq!(
        (user_id.as_str(), email.as_str(), device_id.as_str()),
        ("u-alice", "alice@example.test", DEV)
    );
    assert!(hash.starts_with("$argon2id$v=19$m=19456,t=2,p=1$"), "{hash}");
    assert!(!hash.contains(&key));

    assert_eq!(onboard_reset(&env, &key).await, "ok");
}

#[tokio::test]
async fn enroll_again_replaces_the_key_for_that_device() {
    let env = TestEnv::new().await;
    let first = enroll_from(&env, ALICE, DEV).await.json()["recovery_key"].as_str().unwrap().to_string();
    let second = enroll_from(&env, ALICE, &DEV.to_uppercase()).await.json()["recovery_key"]
        .as_str()
        .unwrap()
        .to_string();
    assert_ne!(first, second);
    let count: (i64,) =
        sqlx::query_as("SELECT count(*) FROM recovery").fetch_one(&env.state.db).await.unwrap();
    assert_eq!(count.0, 1);
    assert_eq!(onboard_reset(&env, &first).await, "INVALID_KEY");
    assert_eq!(onboard_reset(&env, &second).await, "ok");
}

#[tokio::test]
async fn enroll_refuses_accounts_that_cannot_reset() {
    let env = TestEnv::new().await;
    for (ip, code) in [
        (OWNER, "ADMIN_RESET_FORBIDDEN"),
        (ADMIN, "ADMIN_RESET_FORBIDDEN"),
        (BOB, "NOT_LOCAL_USER"),
        (ERIN, "NOT_LOCAL_USER"),
        (STRANGER, "UNKNOWN_PEER"),
    ] {
        let r = enroll_from(&env, ip, DEV).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN);
        assert_eq!(r.code(), code);
    }
    let count: (i64,) =
        sqlx::query_as("SELECT count(*) FROM recovery").fetch_one(&env.state.db).await.unwrap();
    assert_eq!(count.0, 0);
}

#[tokio::test]
async fn enroll_validates_device_id() {
    let env = TestEnv::new().await;
    for bad in ["", "abc", "6ba7b810-9dad-11d1-80b4-00c04fd430c8", "3f0c2a4e8b1d4c6f9a2e5d7b8c9e0f12"] {
        let r = enroll_from(&env, ALICE, bad).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{bad}");
        assert_eq!(r.code(), "BAD_REQUEST");
    }
    let r = call(&env.private(), ALICE, post_json("POST", "/recovery/enroll", &json!({}))).await;
    assert_eq!(r.code(), "BAD_REQUEST");
}

#[tokio::test]
async fn enroll_is_audited() {
    let env = TestEnv::new().await;
    enroll_from(&env, ALICE, DEV).await;
    enroll_from(&env, BOB, DEV).await;
    let rows = env.audit_rows().await;
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0],
        ("recovery_enroll".into(), Some("u-alice".into()), Some("100.89.0.2".into()), "ok".into())
    );
    assert_eq!(rows[1].3, "NOT_LOCAL_USER");
}

#[tokio::test]
async fn password_reset_contract() {
    let env = TestEnv::new().await;
    let r = call(
        &env.private(),
        ALICE,
        post_json("POST", "/password/reset", &json!({ "new_password": "Abcdef1!" })),
    )
    .await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json(), json!({ "ok": true }));

    let r = call(&env.private(), ALICE, post_json("POST", "/password/reset", &json!({}))).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.code(), "BAD_REQUEST");
}

fn put_name(name: &str) -> axum::http::Request<axum::body::Body> {
    post_json("PUT", "/peer-name", &json!({ "name": name }))
}

#[tokio::test]
async fn every_private_endpoint_rejects_unknown_peers() {
    let env = TestEnv::new().await;
    let reqs = vec![
        support::get("/me"),
        support::get("/smb-credential"),
        support::get("/peers"),
        support::get("/release"),
        support::get("/release/setup.exe"),
        post_json("POST", "/presence", &json!({ "receiving": true })),
        post_json("POST", "/recovery/enroll", &json!({ "device_id": DEV })),
        post_json("POST", "/password/reset", &json!({ "new_password": "Abcdef1!" })),
        put_name("may-la"),
    ];
    for req in reqs {
        let uri = req.uri().to_string();
        let r = call(&env.private(), STRANGER, req).await;
        assert_eq!(r.status, StatusCode::FORBIDDEN, "{uri}");
        assert_eq!(r.code(), "UNKNOWN_PEER", "{uri}");
    }
}

#[tokio::test]
async fn me_describes_the_calling_user_and_peer() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, support::get("/me")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.json(),
        json!({ "user_id": "u-alice", "email": "alice@example.test", "name": "Alice", "role": "user",
                "idp": "local", "peer_id": "p-alice", "peer_name": "may-alice", "ip": "100.89.0.2" })
    );
    let r = call(&env.private(), BOB, support::get("/me")).await;
    assert_eq!(r.json()["idp"], "google");
    let r = call(&env.private(), ERIN, support::get("/me")).await;
    assert_eq!(r.json()["idp"], "other");
}

#[tokio::test]
async fn smb_credential_reads_the_file_on_every_request() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, support::get("/smb-credential")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.headers.get("cache-control").unwrap(), "no-store");
    assert_eq!(
        r.json(),
        json!({
            "host": "polym-server.netbird.selfhosted",
            "ip": "100.89.253.110",
            "user": "polym",
            "password": support::SMB_PASSWORD,
        })
    );

    std::fs::write(env.dir.path().join("smb-password"), "Rotated-Pass-456\n").unwrap();
    let r = call(&env.private(), ALICE, support::get("/smb-credential")).await;
    assert_eq!(r.json()["password"], "Rotated-Pass-456");
}

fn peer_ids(v: &serde_json::Value) -> Vec<String> {
    let mut ids: Vec<String> =
        v.as_array().unwrap().iter().map(|p| p["peer_id"].as_str().unwrap().into()).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn peers_lists_online_user_peers_except_the_caller() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, support::get("/peers")).await;
    assert_eq!(r.status, StatusCode::OK);
    let list = r.json();
    assert_eq!(peer_ids(&list), vec!["p-admin", "p-bob", "p-owner"]);
    let bob = list.as_array().unwrap().iter().find(|p| p["peer_id"] == "p-bob").unwrap();
    assert_eq!(
        bob,
        &json!({ "peer_id": "p-bob", "peer_name": "May-Bob", "user_id": "u-bob", "user_name": "Bob", "email": "bob@gmail.test",
                 "ip": "100.89.0.3", "receiving": false })
    );
}

fn receiving(list: &serde_json::Value, peer: &str) -> bool {
    list.as_array().unwrap().iter().find(|p| p["peer_id"] == peer).unwrap()["receiving"].as_bool().unwrap()
}

#[tokio::test]
async fn presence_sets_receiving_and_expires_after_90s() {
    let env = TestEnv::new().await;
    let presence = |on: bool| post_json("POST", "/presence", &json!({ "receiving": on }));
    let r = call(&env.private(), BOB, presence(true)).await;
    assert_eq!(r.json(), json!({ "ok": true }));
    call(&env.private(), ADMIN, presence(true)).await;
    let list = call(&env.private(), ALICE, support::get("/peers")).await.json();
    assert!(receiving(&list, "p-bob"));
    assert!(receiving(&list, "p-admin"));

    call(&env.private(), ADMIN, presence(false)).await;
    let list = call(&env.private(), ALICE, support::get("/peers")).await.json();
    assert!(!receiving(&list, "p-admin"));

    tokio::time::pause();
    tokio::time::advance(std::time::Duration::from_secs(91)).await;
    let list = call(&env.private(), ALICE, support::get("/peers")).await.json();
    assert!(!receiving(&list, "p-bob"));

    let r = call(&env.private(), BOB, post_json("POST", "/presence", &json!({ "receiving": "yes" }))).await;
    assert_eq!(r.code(), "BAD_REQUEST");
}

#[tokio::test]
async fn peer_name_keeps_flags_and_rejects_duplicates() {
    let env = TestEnv::new().await;
    support::mock_netbird::mount_peer_update_ok(&env.server).await;

    let r = call(&env.private(), ALICE, put_name("May-Ke-Toan")).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.json());
    assert_eq!(r.json(), json!({ "ok": true, "name": "may-ke-toan" }));

    let puts: Vec<_> = env
        .server
        .received_requests()
        .await
        .unwrap()
        .into_iter()
        .filter(|r| r.method.as_str() == "PUT")
        .collect();
    assert_eq!(puts.len(), 1);
    assert_eq!(puts[0].url.path(), "/api/peers/p-alice");
    let sent: serde_json::Value = serde_json::from_slice(&puts[0].body).unwrap();
    let fixture = support::mock_netbird::peers_fixture();
    let orig = fixture.as_array().unwrap().iter().find(|p| p["id"] == "p-alice").unwrap();
    assert_eq!(sent["name"], "may-ke-toan");
    for flag in ["ssh_enabled", "login_expiration_enabled", "inactivity_expiration_enabled"] {
        assert_eq!(sent[flag], orig.get(flag).cloned().unwrap_or(json!(false)), "{flag}");
    }
    assert_eq!(sent.get("approval_required"), orig.get("approval_required"));

    let r = call(&env.private(), ALICE, put_name("MAY-BOB")).await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.code(), "NAME_TAKEN");

    let r = call(&env.private(), ALICE, put_name("may-alice")).await;
    assert_eq!(r.status, StatusCode::OK);

    for bad in ["", "-x", "x-", "máy-an", "a b", &"a".repeat(64)] {
        let r = call(&env.private(), ALICE, put_name(bad)).await;
        assert_eq!(r.code(), "BAD_REQUEST", "{bad}");
    }

    let rows = env.audit_rows().await;
    let results: Vec<_> = rows.iter().filter(|r| r.0 == "peer_rename").map(|r| r.3.as_str()).collect();
    assert_eq!(results, vec!["ok", "NAME_TAKEN", "ok"]);
}

#[tokio::test]
async fn peer_name_upstream_failure_is_503() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, put_name("may-moi")).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");
}

// specs/006-p2p-file-transfer/contracts/gateway-users.md
#[tokio::test]
async fn users_lists_approved_people_for_the_mailbox() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, support::get("/users")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(
        r.json(),
        json!([
            { "user_id": "u-admin", "name": "Admin", "email": "admin@example.test" },
            { "user_id": "u-bob", "name": "Bob", "email": "bob@gmail.test" },
            { "user_id": "u-erin", "name": "Erin", "email": "erin@example.test" },
            { "user_id": "u-owner", "name": "Owner", "email": "owner@example.test" },
        ])
    );
    let r = call(&env.private(), STRANGER, support::get("/users")).await;
    assert_eq!((r.status, r.code()), (StatusCode::FORBIDDEN, "UNKNOWN_PEER".to_string()));
}
