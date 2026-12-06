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
