use polym_core::error::LauncherError;
use polym_core::private::{Private, PrivateClient};
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn error(status: u16, code: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({"error":{"code":code,"message":"x"}}))
}

async fn server(reply: ResponseTemplate) -> MockServer {
    let server = MockServer::start().await;
    Mock::given(method("PUT"))
        .and(path("/peer-name"))
        .and(body_json(json!({"name":"may-an"})))
        .respond_with(reply)
        .mount(&server)
        .await;
    server
}

#[tokio::test]
async fn rename_returns_the_name_the_gateway_kept() {
    let s = server(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"name":"may-an"}))).await;
    assert_eq!(PrivateClient::new(&s.uri()).rename_peer("may-an").await.unwrap(), "may-an");
}

#[tokio::test]
async fn rename_maps_gateway_errors() {
    let cases = [
        (error(409, "NAME_TAKEN"), LauncherError::NameTaken),
        (error(400, "BAD_REQUEST"), LauncherError::RenameFailed),
        (error(500, "INTERNAL"), LauncherError::RenameFailed),
        (error(503, "UPSTREAM_UNAVAILABLE"), LauncherError::UpstreamUnavailable),
        (error(403, "UNKNOWN_PEER"), LauncherError::UnknownPeer),
    ];
    for (reply, want) in cases {
        let s = server(reply).await;
        assert_eq!(PrivateClient::new(&s.uri()).rename_peer("may-an").await.unwrap_err(), want);
    }
}

#[tokio::test]
async fn rename_without_gateway_is_no_network() {
    assert_eq!(
        PrivateClient::new("http://127.0.0.1:9").rename_peer("may-an").await.unwrap_err(),
        LauncherError::NoNetwork
    );
}
