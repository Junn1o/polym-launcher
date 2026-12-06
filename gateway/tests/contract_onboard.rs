mod support;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use axum::http::StatusCode;
use serde_json::{Value, json};
use support::{PROXY_IP, TestEnv, call, get, mock_netbird, post_json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

const LAN: [u8; 4] = [172, 30, 0, 10];

#[tokio::test]
async fn health_reports_version_upstream_and_vpn_ip() {
    let env = TestEnv::new().await;
    let r = call(&env.onboard(), LAN, get("/polym/onboard/health")).await;
    assert_eq!(r.status, StatusCode::OK);
    let j = r.json();
    assert_eq!(j["ok"], true);
    assert_eq!(j["version"], env!("CARGO_PKG_VERSION"));
    assert!(j["upstream"] == "ok" || j["upstream"] == "error");
    assert_eq!(j["vpn_ip"], "ok");

    env.state.vpn_ip_mismatch.store(true, Ordering::Relaxed);
    let r = call(&env.onboard(), LAN, get("/polym/onboard/health")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["vpn_ip"], "mismatch");
    assert_eq!(r.json()["ok"], true);
}

#[tokio::test]
async fn health_shows_upstream_error_when_netbird_down() {
    let env = TestEnv::new().await;
    mock_netbird::mount_all_fail(&env.server).await;
    let _ = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    let r = call(&env.onboard(), LAN, get("/polym/onboard/health")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["upstream"], "error");
}

#[tokio::test]
async fn pending_lists_only_pending_humans_newest_first() {
    let env = TestEnv::new().await;
    let r = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    assert_eq!(r.status, StatusCode::OK);
    let list = r.json();
    let list = list.as_array().unwrap();
    let ids: Vec<_> = list.iter().map(|u| u["id"].as_str().unwrap()).collect();
    assert_eq!(ids.len(), 2, "{list:?}");
    assert!(ids.contains(&"u-carol") && ids.contains(&"u-dave"));

    let carol = list.iter().find(|u| u["id"] == "u-carol").unwrap();
    assert_eq!(carol["idp"], "google");
    assert_eq!(carol["email"], "carol@gmail.test");
    assert_eq!(carol["name"], "Carol");
    assert_eq!(carol["registered_at_estimate"], "2026-12-06T06:30:54Z");
    assert!(carol.get("created_at").is_none());

    let dave = list.iter().find(|u| u["id"] == "u-dave").unwrap();
    assert_eq!(dave["idp"], "local");
    let dave_ts = dave["registered_at_estimate"].as_str().unwrap().to_string();
    assert!(!dave_ts.starts_with("0001"), "zero last_login must fall back to first-seen");

    let ts: Vec<_> = list.iter().map(|u| u["registered_at_estimate"].as_str().unwrap().to_string()).collect();
    let mut sorted = ts.clone();
    sorted.sort_by(|a, b| b.cmp(a));
    assert_eq!(ts, sorted, "newest first");

    let again = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await.json();
    let dave2 = again.as_array().unwrap().iter().find(|u| u["id"] == "u-dave").unwrap().clone();
    assert_eq!(dave2["registered_at_estimate"], dave_ts.as_str(), "first-seen is stable");
}

#[tokio::test]
async fn pending_seen_rows_cleaned_when_user_no_longer_pending() {
    let env = TestEnv::new().await;
    call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pending_seen").fetch_one(&env.state.db).await.unwrap();
    assert_eq!(n, 1);

    env.server.reset().await;
    let mut users = mock_netbird::users_fixture();
    mock_netbird::with_pending(&mut users, "u-dave", false);
    mock_netbird::mount_users(&env.server, users).await;
    mock_netbird::mount_peers(&env.server, mock_netbird::peers_fixture()).await;
    env.state.identity.invalidate().await;

    call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    let n: i64 =
        sqlx::query_scalar("SELECT count(*) FROM pending_seen").fetch_one(&env.state.db).await.unwrap();
    assert_eq!(n, 0);
}

#[tokio::test]
async fn approve_pending_user_and_audit_with_forwarded_ip() {
    let env = TestEnv::new().await;
    mock_netbird::mount_approve_ok(&env.server).await;
    let mut req = post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-carol"}));
    req.headers_mut().insert("x-forwarded-for", "6.6.6.6, 1.2.3.4".parse().unwrap());
    let r = call(&env.onboard(), PROXY_IP, req).await;
    assert_eq!(r.status, StatusCode::OK, "{:?}", r.json());
    assert_eq!(r.json(), json!({"ok": true}));

    let rows = env.audit_rows().await;
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, "approve");
    assert_eq!(rows[0].1.as_deref(), Some("u-carol"));
    assert_eq!(rows[0].2.as_deref(), Some("1.2.3.4"));
    assert_eq!(rows[0].3, "ok");
}

#[tokio::test]
async fn forwarded_header_from_untrusted_peer_ignored() {
    let env = TestEnv::new().await;
    mock_netbird::mount_approve_ok(&env.server).await;
    let mut req = post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-carol"}));
    req.headers_mut().insert("x-forwarded-for", "1.2.3.4".parse().unwrap());
    let r = call(&env.onboard(), [172, 30, 0, 99], req).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(env.audit_rows().await[0].2.as_deref(), Some("172.30.0.99"));
}

#[tokio::test]
async fn approve_active_user_is_not_pending() {
    let env = TestEnv::new().await;
    mock_netbird::mount_approve_ok(&env.server).await;
    let r = call(
        &env.onboard(),
        LAN,
        post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-alice"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.code(), "NOT_PENDING");
}

#[tokio::test]
async fn approve_unknown_user_is_not_found() {
    let env = TestEnv::new().await;
    let r = call(
        &env.onboard(),
        LAN,
        post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-nobody"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.code(), "NOT_FOUND");
}

#[tokio::test]
async fn approve_when_netbird_down_is_503() {
    let env = TestEnv::new().await;
    mock_netbird::mount_all_fail(&env.server).await;
    let r = call(
        &env.onboard(),
        LAN,
        post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-carol"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");
}

#[tokio::test]
async fn approve_rejects_bad_and_oversized_bodies() {
    let env = TestEnv::new().await;
    let r = call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/approve", &json!({"user": 1}))).await;
    assert_eq!(r.status, StatusCode::BAD_REQUEST);
    assert_eq!(r.code(), "BAD_REQUEST");

    let r =
        call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/approve", &json!({"user_id": ""}))).await;
    assert_eq!(r.code(), "BAD_REQUEST");

    let big = json!({"user_id": "x".repeat(17 * 1024)});
    let r = call(&env.onboard(), LAN, post_json("POST", "/polym/onboard/approve", &big)).await;
    assert_eq!(r.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(r.code(), "PAYLOAD_TOO_LARGE");
}

struct UsersResponder {
    approved: Arc<AtomicBool>,
}

impl Respond for UsersResponder {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        let mut users = mock_netbird::users_fixture();
        if self.approved.load(Ordering::SeqCst) {
            mock_netbird::with_pending(&mut users, "u-carol", false);
        }
        ResponseTemplate::new(200).set_body_json(users)
    }
}

struct ApproveResponder {
    approved: Arc<AtomicBool>,
    calls: Arc<AtomicUsize>,
}

impl Respond for ApproveResponder {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        self.calls.fetch_add(1, Ordering::SeqCst);
        if self.approved.swap(true, Ordering::SeqCst) {
            ResponseTemplate::new(422).set_body_json(json!({"message": "user is not pending approval"}))
        } else {
            ResponseTemplate::new(200).set_body_json(json!({}))
        }
    }
}

#[tokio::test]
async fn concurrent_approve_gives_one_ok_one_not_pending() {
    let server = MockServer::start().await;
    let approved = Arc::new(AtomicBool::new(false));
    let calls = Arc::new(AtomicUsize::new(0));
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .respond_with(UsersResponder { approved: approved.clone() })
        .mount(&server)
        .await;
    mock_netbird::mount_peers(&server, mock_netbird::peers_fixture()).await;
    Mock::given(method("POST"))
        .and(path("/api/users/u-carol/approve"))
        .respond_with(ApproveResponder { approved: approved.clone(), calls: calls.clone() })
        .mount(&server)
        .await;
    let env = TestEnv::with_server(server, Default::default()).await;

    let body = json!({"user_id": "u-carol"});
    let router = env.onboard();
    let (a, b) = tokio::join!(
        call(&router, LAN, post_json("POST", "/polym/onboard/approve", &body)),
        call(&router, LAN, post_json("POST", "/polym/onboard/approve", &body)),
    );
    let mut statuses = vec![a.status, b.status];
    statuses.sort();
    assert_eq!(statuses, vec![StatusCode::OK, StatusCode::CONFLICT]);
    assert!(calls.load(Ordering::SeqCst) <= 2);
}

#[tokio::test]
async fn approve_netbird_4xx_for_already_active_maps_to_not_pending() {
    let server = MockServer::start().await;
    let approved = Arc::new(AtomicBool::new(false));
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .respond_with(UsersResponder { approved: approved.clone() })
        .mount(&server)
        .await;
    mock_netbird::mount_peers(&server, mock_netbird::peers_fixture()).await;
    let flag = approved.clone();
    Mock::given(method("POST"))
        .and(path("/api/users/u-carol/approve"))
        .respond_with(move |_: &Request| {
            flag.store(true, Ordering::SeqCst);
            ResponseTemplate::new(422).set_body_json(json!({"message": "already approved"}))
        })
        .mount(&server)
        .await;
    let env = TestEnv::with_server(server, Default::default()).await;
    let r = call(
        &env.onboard(),
        LAN,
        post_json("POST", "/polym/onboard/approve", &json!({"user_id": "u-carol"})),
    )
    .await;
    assert_eq!(r.status, StatusCode::CONFLICT);
    assert_eq!(r.code(), "NOT_PENDING");
}

#[tokio::test]
async fn onboard_has_no_invite_endpoints() {
    let env = TestEnv::new().await;
    for uri in
        ["/polym/onboard/invite", "/polym/onboard/invites/nbi_abc", "/polym/onboard/invites/nbi_abc/accept"]
    {
        let r = call(&env.onboard(), LAN, get(uri)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
        let r = call(&env.onboard(), LAN, post_json("POST", uri, &Value::Null)).await;
        assert!(r.status == StatusCode::NOT_FOUND || r.status == StatusCode::METHOD_NOT_ALLOWED, "{uri}");
    }
}
