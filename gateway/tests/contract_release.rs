mod support;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use support::{TestEnv, call, get};

const ALICE: [u8; 4] = [100, 89, 0, 2];
const MANIFEST: &str = r#"{"version":"0.2.0","min_supported":"0.1.0","notes":"Bản thử"}"#;

fn setup(env: &TestEnv) -> Vec<u8> {
    let dir = env.dir.path().join("release");
    std::fs::write(dir.join("manifest.json"), MANIFEST).unwrap();
    let blob: Vec<u8> = (0..1000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(dir.join("polym-launcher_0.2.0_x64-setup.exe"), &blob).unwrap();
    blob
}

#[tokio::test]
async fn manifest_is_served_verbatim() {
    let env = TestEnv::new().await;
    let r = call(&env.private(), ALICE, get("/release")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.code(), "NOT_FOUND");

    setup(&env);
    let r = call(&env.private(), ALICE, get("/release")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.headers.get("content-type").unwrap(), "application/json");
    assert_eq!(r.body, MANIFEST.as_bytes());
}

#[tokio::test]
async fn file_supports_range_and_head() {
    let env = TestEnv::new().await;
    let blob = setup(&env);
    let uri = "/release/polym-launcher_0.2.0_x64-setup.exe";

    let r = call(&env.private(), ALICE, get(uri)).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, blob);

    let req = Request::builder().uri(uri).header("range", "bytes=0-99").body(Body::empty()).unwrap();
    let r = call(&env.private(), ALICE, req).await;
    assert_eq!(r.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(r.body, &blob[..100]);
    assert_eq!(r.headers.get("content-range").unwrap(), "bytes 0-99/1000");

    let req = Request::builder().method("HEAD").uri(uri).body(Body::empty()).unwrap();
    let r = call(&env.private(), ALICE, req).await;
    assert_eq!(r.status, StatusCode::OK);
    assert!(r.body.is_empty());
    assert_eq!(r.headers.get("content-length").unwrap(), "1000");
}

#[tokio::test]
async fn unsafe_names_are_400_and_missing_files_404() {
    let env = TestEnv::new().await;
    setup(&env);
    for uri in
        ["/release/%2e%2e", "/release/..", "/release/a%2Fb", "/release/a%5Cb", "/release/%2Fetc%2Fpasswd"]
    {
        let r = call(&env.private(), ALICE, get(uri)).await;
        assert_eq!(r.status, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(r.code(), "BAD_REQUEST", "{uri}");
    }
    let r = call(&env.private(), ALICE, get("/release/khong-co.exe")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);
    assert_eq!(r.code(), "NOT_FOUND");
}
