mod support;

use axum::http::StatusCode;
use serde_json::json;
use support::{TestEnv, call, get};
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

const LAN: [u8; 4] = [172, 30, 0, 10];

#[tokio::test]
async fn missing_pat_degrades_to_upstream_error() {
    let env = TestEnv::new().await;
    std::fs::remove_file(env.dir.path().join("pat")).unwrap();

    let r = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");
    assert!(!r.json()["error"]["message"].as_str().unwrap().contains("pat"));

    let r = call(&env.onboard(), LAN, get("/polym/onboard/health")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.json()["upstream"], "error");
}

#[tokio::test]
async fn wrong_pat_degrades_to_upstream_error() {
    let env = TestEnv::new().await;
    // NetBird answers 401 to an unknown token; the fixture mocks only match the right one.
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({ "message": "token invalid" })))
        .with_priority(10)
        .mount(&env.server)
        .await;
    std::fs::write(env.dir.path().join("pat"), "nbp_wrong_value").unwrap();

    let r = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    assert_eq!(r.status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");
    let r = call(&env.onboard(), LAN, get("/polym/onboard/health")).await;
    assert_eq!(r.json()["upstream"], "error");
}

#[cfg(unix)]
#[tokio::test]
async fn world_readable_pat_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let env = TestEnv::new().await;
    let pat = env.dir.path().join("pat");
    std::fs::set_permissions(&pat, std::fs::Permissions::from_mode(0o644)).unwrap();
    let r = call(&env.onboard(), LAN, get("/polym/onboard/pending")).await;
    assert_eq!(r.code(), "UPSTREAM_UNAVAILABLE");
}
