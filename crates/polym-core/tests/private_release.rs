use polym_core::error::LauncherError;
use polym_core::private::PrivateClient;
use polym_core::update::{Body, FetchStart, UpdateSource};
use url::Url;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn drain(mut body: Box<dyn Body>) -> Vec<u8> {
    let mut out = Vec::new();
    while let Some(c) = body.chunk().await.unwrap() {
        out.extend_from_slice(&c);
    }
    out
}

fn blob() -> Vec<u8> {
    (0..1000u32).map(|i| (i % 251) as u8).collect()
}

#[tokio::test]
async fn reads_the_manifest() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/release"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"version":"1.3.0"}"#))
        .mount(&server)
        .await;
    let c = PrivateClient::new(&server.uri());
    assert_eq!(c.manifest().await.unwrap(), br#"{"version":"1.3.0"}"#);
}

#[tokio::test]
async fn missing_manifest_is_an_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/release"))
        .respond_with(
            ResponseTemplate::new(404)
                .set_body_json(serde_json::json!({"error":{"code":"NOT_FOUND","message":"Chưa có bản phát hành"}})),
        )
        .mount(&server)
        .await;
    assert!(PrivateClient::new(&server.uri()).manifest().await.is_err());
}

#[tokio::test]
async fn size_comes_from_head() {
    let server = MockServer::start().await;
    Mock::given(method("HEAD"))
        .and(path("/release/a.exe"))
        .respond_with(ResponseTemplate::new(200).insert_header("content-length", "1000"))
        .mount(&server)
        .await;
    let url = Url::parse(&format!("{}/release/a.exe", server.uri())).unwrap();
    assert_eq!(PrivateClient::new(&server.uri()).size(&url).await.unwrap(), 1000);
}

#[tokio::test]
async fn fetch_follows_the_range_answer() {
    let server = MockServer::start().await;
    let data = blob();
    Mock::given(method("GET"))
        .and(path("/release/a.exe"))
        .and(header("range", "bytes=400-"))
        .respond_with(ResponseTemplate::new(206).set_body_bytes(data[400..].to_vec()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/release/b.exe"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(data.clone()))
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/release/c.exe"))
        .respond_with(ResponseTemplate::new(416))
        .mount(&server)
        .await;
    let c = PrivateClient::new(&server.uri());
    let url = |n: &str| Url::parse(&format!("{}/release/{n}", server.uri())).unwrap();

    let (start, body) = c.fetch(&url("a.exe"), 400).await.unwrap();
    assert_eq!(start, FetchStart::Partial);
    assert_eq!(drain(body).await, data[400..]);

    let (start, body) = c.fetch(&url("b.exe"), 400).await.unwrap();
    assert_eq!(start, FetchStart::Full);
    assert_eq!(drain(body).await, data);

    let (start, _) = c.fetch(&url("c.exe"), 1000).await.unwrap();
    assert_eq!(start, FetchStart::Complete);
}

#[tokio::test]
async fn fetch_errors_do_not_leak_the_url() {
    let c = PrivateClient::new("http://127.0.0.1:9");
    let url = Url::parse("http://127.0.0.1:9/release/a.exe").unwrap();
    let err = c.fetch(&url, 0).await.err().unwrap();
    assert_eq!(err, LauncherError::NoNetwork);
}
