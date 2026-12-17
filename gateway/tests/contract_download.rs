mod support;

use axum::http::StatusCode;
use support::{TestEnv, call, get};

const ANYONE: [u8; 4] = [203, 0, 113, 7];
const MANIFEST: &str = r#"{"version":"0.2.4","min_supported":"0.2.2","notes":"x","platforms":{"windows-x86_64":
{"url":"http://100.89.253.110:7000/release/Polym_0.2.4_x64-setup.exe","signature":"s"}},
"fedora":{"url":"http://100.89.253.110:7000/release/polym-0.2.4.x86_64.rpm"}}"#;

fn setup(env: &TestEnv, manifest: &str) {
    let dir = env.dir.path().join("release");
    std::fs::write(dir.join("manifest.json"), manifest).unwrap();
    std::fs::write(dir.join("Polym_0.2.4_x64-setup.exe"), b"exe").unwrap();
    std::fs::write(dir.join("polym-0.2.4.x86_64.rpm"), b"rpm").unwrap();
}

#[tokio::test]
async fn page_lists_the_latest_release() {
    let env = TestEnv::new().await;
    let r = call(&env.onboard(), ANYONE, get("/polym/download/")).await;
    assert_eq!(r.status, StatusCode::OK);
    let html = String::from_utf8(r.body).unwrap();
    assert!(html.contains("Chưa có bản phát hành"));
    assert!(html.contains("pkgs.netbird.io/windows/msi/x64"));

    setup(&env, MANIFEST);
    let r = call(&env.onboard(), ANYONE, get("/polym/download/")).await;
    let html = String::from_utf8(r.body).unwrap();
    assert!(html.contains("Phiên bản 0.2.4"));
    assert!(html.contains("/polym/download/windows"));
    assert!(html.contains("/polym/download/fedora"));
    let r = call(&env.onboard(), ANYONE, get("/polym/download")).await;
    assert_eq!(r.status, StatusCode::OK);
}

#[tokio::test]
async fn packages_are_served_as_attachments() {
    let env = TestEnv::new().await;
    let r = call(&env.onboard(), ANYONE, get("/polym/download/windows")).await;
    assert_eq!(r.status, StatusCode::NOT_FOUND);

    setup(&env, MANIFEST);
    let r = call(&env.onboard(), ANYONE, get("/polym/download/windows")).await;
    assert_eq!(r.status, StatusCode::OK);
    assert_eq!(r.body, b"exe");
    assert_eq!(
        r.headers.get("content-disposition").unwrap(),
        "attachment; filename=\"Polym_0.2.4_x64-setup.exe\""
    );
    let r = call(&env.onboard(), ANYONE, get("/polym/download/fedora")).await;
    assert_eq!(r.body, b"rpm");
}

#[tokio::test]
async fn a_manifest_cannot_point_outside_the_release_dir() {
    let env = TestEnv::new().await;
    setup(
        &env,
        &MANIFEST.replace("Polym_0.2.4_x64-setup.exe", "..%2Fgateway.db").replace("polym-0.2.4", ".."),
    );
    for uri in ["/polym/download/windows", "/polym/download/fedora"] {
        let r = call(&env.onboard(), ANYONE, get(uri)).await;
        assert_eq!(r.status, StatusCode::NOT_FOUND, "{uri}");
    }
    let r = call(&env.onboard(), ANYONE, get("/polym/download/")).await;
    assert!(String::from_utf8(r.body).unwrap().contains("Chưa có bản phát hành"));
}
