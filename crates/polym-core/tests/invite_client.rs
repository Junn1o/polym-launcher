use polym_core::error::LauncherError;
use polym_core::invite::client::{InviteClient, Invites};
use polym_core::invite::input::parse_invite_input;
use polym_core::secret::{InviteToken, Secret};
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

fn token() -> InviteToken {
    parse_invite_input(&format!("nbi_{}", "Zq7".repeat(12)), "vpn.junnio.online").unwrap()
}

fn url_path(suffix: &str) -> String {
    format!("/api/users/invites/{}{suffix}", token().expose())
}

fn no_auth(req: &Request) -> bool {
    !req.headers.contains_key("authorization")
}

async fn lookup_with(
    status: u16,
    body: serde_json::Value,
) -> Result<polym_core::invite::client::Invite, LauncherError> {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path(url_path("")))
        .and(no_auth)
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    InviteClient::new(&server.uri()).lookup(&token()).await
}

async fn accept_with(status: u16, body: serde_json::Value) -> Result<(), LauncherError> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(url_path("/accept")))
        .and(no_auth)
        .respond_with(ResponseTemplate::new(status).set_body_json(body))
        .mount(&server)
        .await;
    InviteClient::new(&server.uri()).accept(&token(), &Secret::new("Abcd 1xyz".into())).await
}

#[tokio::test]
async fn lookup_ok_without_authorization_header() {
    let inv = lookup_with(
        200,
        json!({"email":"an@cty.vn","name":"Nguyễn An","expires_at":"2099-01-25T10:00:00Z","valid":true,"invited_by":"Admin"}),
    )
    .await
    .unwrap();
    assert_eq!(inv.email, "an@cty.vn");
    assert_eq!(inv.name, "Nguyễn An");
    assert_eq!(inv.invited_by, "Admin");
    assert_eq!(inv.expires_at, "2099-01-25T10:00:00Z");
}

#[tokio::test]
async fn lookup_expired() {
    let e = lookup_with(
        200,
        json!({"email":"a@cty.vn","name":"A","expires_at":"2099-01-25T10:00:00Z","valid":false,"invited_by":"Admin"}),
    )
    .await
    .unwrap_err();
    assert_eq!(e, LauncherError::InviteExpired);
    let e = lookup_with(
        200,
        json!({"email":"a@cty.vn","name":"A","expires_at":"2020-01-25T10:00:00Z","valid":true,"invited_by":"Admin"}),
    )
    .await
    .unwrap_err();
    assert_eq!(e, LauncherError::InviteExpired);
}

#[tokio::test]
async fn lookup_errors_from_spike_s1_and_fallbacks() {
    let cases = [
        (422, "invalid invite token: checksum does not match", LauncherError::InviteInvalid),
        (404, "not found", LauncherError::InviteInvalid),
        (412, "invite has expired", LauncherError::InviteExpired),
        (500, "internal", LauncherError::ServerError),
        (418, "something new", LauncherError::ServerError),
    ];
    for (status, message, want) in cases {
        assert_eq!(
            lookup_with(status, json!({"message":message,"code":status})).await.unwrap_err(),
            want,
            "{message}"
        );
    }
}

#[tokio::test]
async fn accept_sends_password_once() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(url_path("/accept")))
        .and(body_json(json!({"password":"Abcd 1xyz"})))
        .and(no_auth)
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"success":true})))
        .expect(1)
        .mount(&server)
        .await;
    InviteClient::new(&server.uri()).accept(&token(), &Secret::new("Abcd 1xyz".into())).await.unwrap();
}

#[tokio::test]
async fn accept_errors() {
    let cases = [
        (422, "invalid invite token: already used", LauncherError::InviteInvalid),
        (400, "invite expired", LauncherError::InviteExpired),
        (409, "user already exists", LauncherError::EmailTaken),
        (412, "email already registered", LauncherError::EmailTaken),
        (400, "password must contain an uppercase letter", LauncherError::WeakPassword),
        (502, "bad gateway", LauncherError::ServerError),
    ];
    for (status, message, want) in cases {
        assert_eq!(accept_with(status, json!({"message":message})).await.unwrap_err(), want, "{message}");
    }
    assert_eq!(accept_with(200, json!({"success":false})).await.unwrap_err(), LauncherError::ServerError);
}

#[tokio::test]
async fn unreachable_is_no_network() {
    let c = InviteClient::new("http://127.0.0.1:9");
    assert_eq!(c.lookup(&token()).await.unwrap_err(), LauncherError::NoNetwork);
    assert_eq!(c.accept(&token(), &Secret::new("x".into())).await.unwrap_err(), LauncherError::NoNetwork);
}
