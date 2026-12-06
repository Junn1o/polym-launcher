use serde_json::Value;
use wiremock::matchers::{header, method, path, path_regex};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub const TEST_PAT: &str = "nbp_test_secret_pat_value";

pub fn users_fixture() -> Value {
    serde_json::from_str(include_str!("../fixtures/users.json")).unwrap()
}

pub fn peers_fixture() -> Value {
    serde_json::from_str(include_str!("../fixtures/peers.json")).unwrap()
}

pub async fn start() -> MockServer {
    let server = MockServer::start().await;
    mount_users(&server, users_fixture()).await;
    mount_peers(&server, peers_fixture()).await;
    server
}

pub async fn mount_users(server: &MockServer, users: Value) {
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .and(header("authorization", format!("Token {TEST_PAT}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(users))
        .with_priority(5)
        .mount(server)
        .await;
}

pub async fn mount_peers(server: &MockServer, peers: Value) {
    Mock::given(method("GET"))
        .and(path("/api/peers"))
        .and(header("authorization", format!("Token {TEST_PAT}").as_str()))
        .respond_with(ResponseTemplate::new(200).set_body_json(peers.clone()))
        .with_priority(5)
        .mount(server)
        .await;
    if let Value::Array(list) = peers {
        for p in list {
            let id = p["id"].as_str().unwrap().to_string();
            Mock::given(method("GET"))
                .and(path(format!("/api/peers/{id}")))
                .respond_with(ResponseTemplate::new(200).set_body_json(p))
                .with_priority(5)
                .mount(server)
                .await;
        }
    }
}

pub async fn mount_approve_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path_regex(r"^/api/users/[^/]+/approve$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(server)
        .await;
}

pub async fn mount_peer_update_ok(server: &MockServer) {
    Mock::given(method("PUT"))
        .and(path_regex(r"^/api/peers/[^/]+$"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({})))
        .mount(server)
        .await;
}

pub async fn mount_invite_ok(server: &MockServer) {
    Mock::given(method("POST"))
        .and(path("/api/users/invites"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "id": "inv-1",
            "email": "new@example.test",
            "invite_token": "nbi_Xk5Lz9mP2vQwRtYu1aN3bC4dE5fGh0ABC123",
            "invite_expires_at": "2026-12-09T00:00:00Z"
        })))
        .mount(server)
        .await;
}

pub async fn mount_all_fail(server: &MockServer) {
    server.reset().await;
    Mock::given(path_regex(".*"))
        .respond_with(ResponseTemplate::new(502))
        .mount(server)
        .await;
}

pub fn with_pending(users: &mut Value, id: &str, pending: bool) {
    for u in users.as_array_mut().unwrap() {
        if u["id"] == id {
            u["pending_approval"] = Value::Bool(pending);
            u["is_blocked"] = Value::Bool(pending);
        }
    }
}
