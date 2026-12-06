mod support;

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use polym_gateway::recovery::Recovery;
use serde_json::{Value, json};
use support::{Resp, TestEnv, call, fast_recovery, post_json};

const LAN: [u8; 4] = [172, 30, 0, 10];
const DEV: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";
const OTHER_DEV: &str = "7a1b2c3d-4e5f-4a6b-8c7d-9e0f1a2b3c4d";
const GOOD_PW: &str = "Moi-Matkhau-2026";

const ALICE: [u8; 4] = [100, 89, 0, 2];
const BOB: [u8; 4] = [100, 89, 0, 3];
const ADMIN: [u8; 4] = [100, 89, 0, 4];
const ERIN: [u8; 4] = [100, 89, 0, 5];
const OWNER: [u8; 4] = [100, 89, 0, 6];
const STRANGER: [u8; 4] = [100, 89, 0, 99];

struct Who {
    id: &'static str,
    email: &'static str,
    ip: [u8; 4],
    expect: &'static str,
}

const MATRIX: &[Who] = &[
    Who { id: "u-owner", email: "owner@example.test", ip: OWNER, expect: "ADMIN_RESET_FORBIDDEN" },
    Who { id: "u-admin", email: "admin@example.test", ip: ADMIN, expect: "ADMIN_RESET_FORBIDDEN" },
    Who { id: "u-alice", email: "alice@example.test", ip: ALICE, expect: "" },
    Who { id: "u-bob", email: "bob@gmail.test", ip: BOB, expect: "NOT_LOCAL_USER" },
    Who { id: "u-erin", email: "erin@example.test", ip: ERIN, expect: "NOT_LOCAL_USER" },
];

async fn enroll(env: &TestEnv, user_id: &str, email: &str, device: &str) -> String {
    let key = polym_gateway::recovery::generate_key();
    env.state.recovery.enroll(&env.state.db, user_id, email, device, key.expose()).await.unwrap();
    key.expose().to_string()
}

fn wrong_key() -> String {
    polym_gateway::recovery::generate_key().expose().to_string()
}

async fn onboard_reset(env: &TestEnv, email: &str, device: &str, key: &str, pw: &str) -> Resp {
    let body = json!({ "email": email, "device_id": device, "recovery_key": key, "new_password": pw });
    call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/password/reset", &body)).await
}

async fn private_reset(env: &TestEnv, from: [u8; 4], pw: &str) -> Resp {
    call(&env.private(), from, post_json("POST", "/password/reset", &json!({ "new_password": pw }))).await
}

fn assert_code(r: &Resp, code: &str) {
    if code.is_empty() {
        assert_eq!(r.status, StatusCode::OK, "{:?}", r.json());
        assert_eq!(r.json(), json!({ "ok": true }));
    } else {
        assert_eq!(r.code(), code, "status {} body {:?}", r.status, r.json());
    }
}

#[tokio::test]
async fn onboard_matrix_role_idp_key() {
    let env = TestEnv::new().await;
    for who in MATRIX {
        let key = enroll(&env, who.id, who.email, DEV).await;

        let r = onboard_reset(&env, who.email, DEV, &wrong_key(), GOOD_PW).await;
        assert_code(&r, "INVALID_KEY");
        assert_eq!(r.status, StatusCode::UNAUTHORIZED);

        let r = onboard_reset(&env, who.email, OTHER_DEV, &key, GOOD_PW).await;
        assert_code(&r, "INVALID_KEY");

        let r = onboard_reset(&env, who.email, DEV, &key, "weak").await;
        assert_code(&r, "WEAK_PASSWORD");

        let r = onboard_reset(&env, who.email, DEV, &key, GOOD_PW).await;
        assert_code(&r, who.expect);
    }
    let calls = env.setter.calls.lock().unwrap().clone();
    assert_eq!(calls, vec![("alice@example.test".to_string(), GOOD_PW.to_string())]);
}

#[tokio::test]
async fn onboard_unknown_email_is_invalid_key() {
    let env = TestEnv::new().await;
    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    let r = onboard_reset(&env, "nobody@example.test", DEV, &key, GOOD_PW).await;
    assert_code(&r, "INVALID_KEY");
    assert!(env.setter.calls.lock().unwrap().is_empty());
}

#[tokio::test]
async fn onboard_email_is_case_insensitive_and_key_survives_use() {
    let env = TestEnv::new().await;
    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    assert_code(&onboard_reset(&env, "ALICE@Example.test", DEV, &key, GOOD_PW).await, "");
    assert_code(&onboard_reset(&env, "alice@example.test", DEV, &key, "Lan-Thu-Hai-2").await, "");
    assert_eq!(env.setter.calls.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn onboard_format_errors_are_400() {
    let env = TestEnv::new().await;
    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    let v1_uuid = "6ba7b810-9dad-11d1-80b4-00c04fd430c8";
    let cases: Vec<Value> = vec![
        json!({ "email": "khong-phai-email", "device_id": DEV, "recovery_key": key, "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": "abc", "recovery_key": key, "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": v1_uuid, "recovery_key": key, "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": DEV, "recovery_key": "ngan", "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": DEV, "recovery_key": format!("{}=", &key[..42]), "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": DEV, "new_password": GOOD_PW }),
        json!({ "email": "alice@example.test", "device_id": DEV, "recovery_key": key }),
    ];
    for body in cases {
        let r = call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/password/reset", &body)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{body}");
        assert_eq!(r.code(), "BAD_REQUEST", "{body}");
    }
}

#[tokio::test]
async fn password_policy() {
    let env = TestEnv::new().await;
    let long = format!("Aa1!{}", "x".repeat(125));
    for weak in ["Ab1!xyz", "khongcohoa1!", "KhongCoSo!!", "KhongCoKyTu12", long.as_str(), "Co\nXuongDong1"] {
        let r = private_reset(&env, ALICE, weak).await;
        assert_code(&r, "WEAK_PASSWORD");
        assert_eq!(r.status, StatusCode::BAD_REQUEST);
    }
    for ok in ["Abcdef1!", "Mat Khau 2026", "Mật-khẩu-Mới-9"] {
        assert_code(&private_reset(&env, ALICE, ok).await, "");
    }
    let exactly_128 = format!("Aa1!{}", "x".repeat(124));
    assert_code(&private_reset(&env, ALICE, &exactly_128).await, "");
}

#[tokio::test]
async fn private_matrix_role_idp() {
    let env = TestEnv::new().await;
    for who in MATRIX {
        assert_code(&private_reset(&env, who.ip, "weak").await, "WEAK_PASSWORD");
        assert_code(&private_reset(&env, who.ip, GOOD_PW).await, who.expect);
    }
    let r = private_reset(&env, STRANGER, GOOD_PW).await;
    assert_code(&r, "UNKNOWN_PEER");
    assert_eq!(r.status, StatusCode::FORBIDDEN);
    let calls = env.setter.calls.lock().unwrap().clone();
    assert_eq!(calls, vec![("alice@example.test".to_string(), GOOD_PW.to_string())]);
}

#[tokio::test]
async fn wrapper_failure_is_503() {
    let env = TestEnv::new().await;
    env.setter.fail.store(true, std::sync::atomic::Ordering::Relaxed);
    let r = private_reset(&env, ALICE, GOOD_PW).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_code(&r, "UPSTREAM_UNAVAILABLE");

    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    let r = onboard_reset(&env, "alice@example.test", DEV, &key, GOOD_PW).await;
    assert_code(&r, "UPSTREAM_UNAVAILABLE");
}

#[tokio::test]
async fn resets_are_audited() {
    let env = TestEnv::new().await;
    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    onboard_reset(&env, "alice@example.test", DEV, &key, GOOD_PW).await;
    onboard_reset(&env, "nobody@example.test", DEV, &key, GOOD_PW).await;
    private_reset(&env, ADMIN, GOOD_PW).await;
    private_reset(&env, ALICE, GOOD_PW).await;

    let rows = env.audit_rows().await;
    let pick = |r: &(String, Option<String>, Option<String>, String)| {
        (r.0.clone(), r.1.clone(), r.2.clone(), r.3.clone())
    };
    let rows: Vec<_> = rows.iter().map(pick).collect();
    assert_eq!(
        rows,
        vec![
            (
                "password_reset_onboard".into(),
                Some("u-alice".into()),
                Some("172.30.0.10".into()),
                "ok".into()
            ),
            ("password_reset_onboard".into(), None, Some("172.30.0.10".into()), "INVALID_KEY".into()),
            (
                "password_reset_private".into(),
                Some("u-admin".into()),
                Some("100.89.0.4".into()),
                "ADMIN_RESET_FORBIDDEN".into()
            ),
            ("password_reset_private".into(), Some("u-alice".into()), Some("100.89.0.2".into()), "ok".into()),
        ]
    );
}

#[tokio::test]
async fn invalid_key_timing_does_not_reveal_email() {
    let env = TestEnv::new().await;
    enroll(&env, "u-alice", "alice@example.test", DEV).await;
    // Warm up the dummy hash and the identity cache so neither skews the first sample.
    onboard_reset(&env, "nobody@example.test", DEV, &wrong_key(), GOOD_PW).await;
    onboard_reset(&env, "alice@example.test", DEV, &wrong_key(), GOOD_PW).await;

    const N: u32 = 6;
    let mut unknown = Duration::ZERO;
    let mut wrong = Duration::ZERO;
    for _ in 0..N {
        let t = Instant::now();
        assert_code(
            &onboard_reset(&env, "nobody@example.test", DEV, &wrong_key(), GOOD_PW).await,
            "INVALID_KEY",
        );
        unknown += t.elapsed();
        let t = Instant::now();
        assert_code(
            &onboard_reset(&env, "alice@example.test", DEV, &wrong_key(), GOOD_PW).await,
            "INVALID_KEY",
        );
        wrong += t.elapsed();
    }
    let (u, w) = (unknown / N, wrong / N);
    let diff = u.abs_diff(w);
    assert!(diff < Duration::from_millis(50), "unknown email {u:?} vs wrong key {w:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn at_most_four_verifications_run_at_once() {
    let env = TestEnv::with_recovery(Recovery::new(4, Duration::from_secs(10))).await;
    enroll(&env, "u-alice", "alice@example.test", DEV).await;
    let router = env.onboard();
    let mut tasks = Vec::new();
    for _ in 0..6 {
        let router = router.clone();
        tasks.push(tokio::spawn(async move {
            let body = json!({ "email": "alice@example.test", "device_id": DEV,
                               "recovery_key": wrong_key(), "new_password": GOOD_PW });
            call(&router, LAN, post_json("POST", "/polym/onboard/password/reset", &body)).await.code()
        }));
    }
    for t in tasks {
        assert_eq!(t.await.unwrap(), "INVALID_KEY");
    }
    let peak = env.state.recovery.peak_concurrency();
    assert!((1..=4).contains(&peak), "peak {peak}");
}

#[tokio::test]
async fn waiting_too_long_for_a_permit_is_503() {
    let env = TestEnv::with_recovery(fast_recovery(1, 100)).await;
    let key = enroll(&env, "u-alice", "alice@example.test", DEV).await;
    let _held = env.state.recovery.acquire().await.unwrap();

    let r = onboard_reset(&env, "alice@example.test", DEV, &key, GOOD_PW).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_code(&r, "UPSTREAM_UNAVAILABLE");

    let r = call(&env.private(), ALICE, post_json("POST", "/recovery/enroll", &json!({ "device_id": DEV })))
        .await;
    assert_code(&r, "UPSTREAM_UNAVAILABLE");
    assert!(env.setter.calls.lock().unwrap().is_empty());
}
