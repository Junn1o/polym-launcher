use polym_core::error::LauncherError;
use polym_core::onboard::{Idp, Onboard, OnboardClient};
use polym_core::secret::Secret;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn client(server: &MockServer) -> OnboardClient {
    OnboardClient::new(&format!("{}/polym/onboard", server.uri()))
}

#[tokio::test]
async fn pending_keeps_server_order_and_maps_idp() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/polym/onboard/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"id":"u2","name":"Nguyá»…n An","email":"an@gmail.com","idp":"google","registered_at_estimate":"2026-12-06T06:30:54Z"},
            {"id":"u1","name":"","email":"binh@cty.vn","idp":"local","registered_at_estimate":"2026-12-06T05:00:00Z"},
            {"id":"u0","name":"C","email":"c@cty.vn","idp":"okta","registered_at_estimate":"2026-12-05T05:00:00Z"}
        ])))
        .mount(&server)
        .await;
    let list = client(&server).await.pending().await.unwrap();
    let ids: Vec<_> = list.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["u2", "u1", "u0"]);
    assert_eq!(list[0].idp, Idp::Google);
    assert_eq!(list[1].idp, Idp::Local);
    assert_eq!(list[2].idp, Idp::Other);
    assert_eq!(list[0].name, "Nguyá»…n An");
    assert_eq!(list[0].registered_at_estimate, "2026-12-06T06:30:54Z");
}

#[tokio::test]
async fn pending_empty() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/polym/onboard/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .mount(&server)
        .await;
    assert!(client(&server).await.pending().await.unwrap().is_empty());
}

#[tokio::test]
async fn pending_skips_rows_with_missing_fields() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/polym/onboard/pending"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([
            {"id":"u1","email":"a@cty.vn"},
            {"id":"u2","name":"B","email":"b@cty.vn","idp":"local","registered_at_estimate":"2026-12-06T05:00:00Z"}
        ])))
        .mount(&server)
        .await;
    let list = client(&server).await.pending().await.unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].id, "u2");
}

#[tokio::test]
async fn pending_errors() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/polym/onboard/pending"))
        .respond_with(
            ResponseTemplate::new(503)
                .set_body_json(json!({"error":{"code":"UPSTREAM_UNAVAILABLE","message":"x"}})),
        )
        .mount(&server)
        .await;
    assert_eq!(client(&server).await.pending().await.unwrap_err(), LauncherError::UpstreamUnavailable);

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/polym/onboard/pending"))
        .respond_with(
            ResponseTemplate::new(500).set_body_json(json!({"error":{"code":"INTERNAL","message":""}})),
        )
        .mount(&server)
        .await;
    assert_eq!(client(&server).await.pending().await.unwrap_err(), LauncherError::ServerError);

    let gone = OnboardClient::new("http://127.0.0.1:9/polym/onboard");
    assert_eq!(gone.pending().await.unwrap_err(), LauncherError::NoNetwork);
}

#[tokio::test]
async fn approve_sends_user_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/polym/onboard/approve"))
        .and(body_json(json!({"user_id":"u2"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true})))
        .expect(1)
        .mount(&server)
        .await;
    client(&server).await.approve("u2").await.unwrap();
}

#[tokio::test]
async fn approve_errors() {
    for (status, code, want) in [
        (409, "NOT_PENDING", LauncherError::ApproveNotPending),
        (404, "NOT_FOUND", LauncherError::ApproveNotFound),
        (503, "UPSTREAM_UNAVAILABLE", LauncherError::UpstreamUnavailable),
        (400, "BAD_REQUEST", LauncherError::ServerError),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/polym/onboard/approve"))
            .respond_with(
                ResponseTemplate::new(status).set_body_json(json!({"error":{"code":code,"message":""}})),
            )
            .mount(&server)
            .await;
        assert_eq!(client(&server).await.approve("u1").await.unwrap_err(), want, "{code}");
    }
    let gone = OnboardClient::new("http://127.0.0.1:9/polym/onboard");
    assert_eq!(gone.approve("u1").await.unwrap_err(), LauncherError::NoNetwork);
}

const DEV: &str = "3f0c2a4e-8b1d-4c6f-9a2e-5d7b8c9e0f12";

fn secret(s: &str) -> Secret {
    Secret::new(s.to_string())
}

async fn reset(c: &OnboardClient) -> Result<(), LauncherError> {
    c.password_reset("an@cty.vn", DEV, &secret("K".repeat(43).as_str()), &secret("Moi-Mat-Khau 1")).await
}

#[tokio::test]
async fn password_reset_sends_key_and_device() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/polym/onboard/password/reset"))
        .and(body_json(json!({
            "email": "an@cty.vn", "device_id": DEV, "recovery_key": "K".repeat(43), "new_password": "Moi-Mat-Khau 1"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true})))
        .expect(1)
        .mount(&server)
        .await;
    reset(&client(&server).await).await.unwrap();
}

#[tokio::test]
async fn password_reset_errors() {
    for (status, code, want) in [
        (401, "INVALID_KEY", LauncherError::InvalidKey),
        (403, "ADMIN_RESET_FORBIDDEN", LauncherError::AdminResetForbidden),
        (403, "NOT_LOCAL_USER", LauncherError::NotLocalUser),
        (400, "WEAK_PASSWORD", LauncherError::WeakPassword),
        (503, "UPSTREAM_UNAVAILABLE", LauncherError::UpstreamUnavailable),
        (400, "BAD_REQUEST", LauncherError::ServerError),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/polym/onboard/password/reset"))
            .respond_with(
                ResponseTemplate::new(status).set_body_json(json!({"error":{"code":code,"message":""}})),
            )
            .mount(&server)
            .await;
        assert_eq!(reset(&client(&server).await).await.unwrap_err(), want, "{code}");
    }
    let gone = OnboardClient::new("http://127.0.0.1:9/polym/onboard");
    assert_eq!(reset(&gone).await.unwrap_err(), LauncherError::NoNetwork);
}
