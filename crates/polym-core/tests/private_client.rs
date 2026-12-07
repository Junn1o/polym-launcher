use polym_core::error::LauncherError;
use polym_core::onboard::Idp;
use polym_core::private::{Private, PrivateClient};
use polym_core::secret::Secret;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const DEV: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";

fn pw(s: &str) -> Secret {
    Secret::new(s.to_string())
}

fn error(status: u16, code: &str) -> ResponseTemplate {
    ResponseTemplate::new(status).set_body_json(json!({"error":{"code":code,"message":"x"}}))
}

#[tokio::test]
async fn me_parses_account() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/me"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "user_id":"u1","email":"an@cty.vn","name":"An","role":"user","idp":"local",
            "peer_id":"p1","peer_name":"may-an","ip":"100.89.10.5"
        })))
        .mount(&server)
        .await;
    let me = PrivateClient::new(&server.uri()).me().await.unwrap();
    assert_eq!(me.email, "an@cty.vn");
    assert_eq!(me.name, "An");
    assert_eq!(me.idp, Idp::Local);
    assert_eq!(me.role, "user");
    assert!(me.can_reset);
}

#[tokio::test]
async fn me_google_admin_and_missing_fields() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/me"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "email":"a@gmail.com","name":"A","role":"admin","idp":"google"
        })))
        .mount(&server)
        .await;
    let me = PrivateClient::new(&server.uri()).me().await.unwrap();
    assert_eq!(me.idp, Idp::Google);
    assert!(!me.can_reset);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/me"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"email":"a@cty.vn"})))
        .mount(&server)
        .await;
    assert_eq!(PrivateClient::new(&server.uri()).me().await.unwrap_err(), LauncherError::ServerError);
}

#[tokio::test]
async fn enroll_sends_device_id_and_returns_key() {
    let server = MockServer::start().await;
    let key = "A".repeat(43);
    Mock::given(method("POST"))
        .and(path("/recovery/enroll"))
        .and(body_json(json!({"device_id": DEV})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"recovery_key": key})))
        .expect(1)
        .mount(&server)
        .await;
    let got = PrivateClient::new(&server.uri()).enroll(DEV).await.unwrap();
    assert_eq!(got.expose(), key);
}

#[tokio::test]
async fn password_reset_sends_only_new_password() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/password/reset"))
        .and(body_json(json!({"new_password": "Moi-Mat-Khau 1"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .expect(1)
        .mount(&server)
        .await;
    PrivateClient::new(&server.uri()).password_reset(&pw("Moi-Mat-Khau 1")).await.unwrap();
}

#[tokio::test]
async fn errors_are_translated() {
    for (status, code, want) in [
        (400, "WEAK_PASSWORD", LauncherError::WeakPassword),
        (403, "ADMIN_RESET_FORBIDDEN", LauncherError::AdminResetForbidden),
        (403, "NOT_LOCAL_USER", LauncherError::NotLocalUser),
        (403, "UNKNOWN_PEER", LauncherError::UnknownPeer),
        (503, "UPSTREAM_UNAVAILABLE", LauncherError::UpstreamUnavailable),
        (400, "BAD_REQUEST", LauncherError::ServerError),
        (500, "INTERNAL", LauncherError::ServerError),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST")).respond_with(error(status, code)).mount(&server).await;
        let c = PrivateClient::new(&server.uri());
        assert_eq!(c.password_reset(&pw("x")).await.unwrap_err(), want, "reset {code}");
        assert_eq!(c.enroll(DEV).await.unwrap_err(), want, "enroll {code}");
    }

    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>"))
        .mount(&server)
        .await;
    assert_eq!(
        PrivateClient::new(&server.uri()).password_reset(&pw("x")).await.unwrap_err(),
        LauncherError::ServerError
    );

    let gone = PrivateClient::new("http://127.0.0.1:9");
    assert_eq!(gone.me().await.unwrap_err(), LauncherError::NoNetwork);
    assert_eq!(gone.password_reset(&pw("x")).await.unwrap_err(), LauncherError::NoNetwork);
}

#[test]
fn unknown_peer_is_never_shown_to_users() {
    assert!(!LauncherError::ALL.contains(&LauncherError::UnknownPeer));
}
