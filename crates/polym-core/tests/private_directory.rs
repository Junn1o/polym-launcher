use polym_core::error::LauncherError;
use polym_core::private::PrivateClient;
use polym_core::transfer::{Directory, PeerEntry, UserEntry};
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn peers_parse_every_field() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/peers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"peer_id":"p1","peer_name":"may-binh","user_id":"u1","user_name":"Bình","email":"binh@cty.vn","ip":"100.89.0.7","receiving":true},
            {"peer_id":"p2","peer_name":"may-chi","user_name":"","email":"chi@cty.vn","ip":"100.89.0.8","receiving":false}
        ])))
        .mount(&server)
        .await;
    let peers = PrivateClient::new(&server.uri()).peers().await.unwrap();
    assert_eq!(
        peers[0],
        PeerEntry {
            peer_id: "p1".into(),
            peer_name: "may-binh".into(),
            user_id: "u1".into(),
            user_name: "Bình".into(),
            email: "binh@cty.vn".into(),
            ip: "100.89.0.7".into(),
            receiving: true,
        }
    );
    assert!(!peers[1].receiving);
    assert_eq!(peers[1].display_name(), "chi");
}

#[tokio::test]
async fn users_parse_every_field() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"user_id":"u1","name":"Bình","email":"binh@cty.vn"}
        ])))
        .mount(&server)
        .await;
    let users = PrivateClient::new(&server.uri()).users().await.unwrap();
    assert_eq!(
        users,
        vec![UserEntry { user_id: "u1".into(), name: "Bình".into(), email: "binh@cty.vn".into() }]
    );
}

#[tokio::test]
async fn presence_sends_the_flag() {
    let server = MockServer::start().await;
    for on in [true, false] {
        Mock::given(method("POST"))
            .and(path("/presence"))
            .and(body_json(json!({ "receiving": on })))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true})))
            .expect(1)
            .mount(&server)
            .await;
    }
    let c = PrivateClient::new(&server.uri());
    c.presence(true).await.unwrap();
    c.presence(false).await.unwrap();
}

#[tokio::test]
async fn errors_map_like_other_private_calls() {
    let c = PrivateClient::new("http://127.0.0.1:9");
    assert_eq!(c.peers().await.unwrap_err(), LauncherError::NoNetwork);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/peers"))
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;
    assert_eq!(PrivateClient::new(&server.uri()).peers().await.unwrap_err(), LauncherError::ServerError);
}
