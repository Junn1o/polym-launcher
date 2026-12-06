mod support;

use std::net::IpAddr;

use polym_gateway::error::ErrorCode;
use support::{TestEnv, mock_netbird};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn ip(s: &str) -> IpAddr {
    s.parse().unwrap()
}

#[tokio::test]
async fn ip_of_user_peer_resolves() {
    let env = TestEnv::new().await;
    let c = env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
    assert_eq!(c.user.id, "u-alice");
    assert_eq!(c.peer.id, "p-alice");
}

#[tokio::test]
async fn setup_key_peer_and_server_peer_rejected() {
    let env = TestEnv::new().await;
    for addr in ["100.89.0.9", "100.89.253.110"] {
        let e = env.state.identity.resolve(ip(addr)).await.err().unwrap();
        assert_eq!(e.code, ErrorCode::UnknownPeer, "{addr}");
    }
}

#[tokio::test]
async fn unknown_ip_rejected() {
    let env = TestEnv::new().await;
    let e = env.state.identity.resolve(ip("100.89.99.99")).await.err().unwrap();
    assert_eq!(e.code, ErrorCode::UnknownPeer);
}

#[tokio::test]
async fn cache_hit_within_ttl_and_single_flight() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_netbird::users_fixture()))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/peers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_netbird::peers_fixture()))
        .expect(1)
        .mount(&server)
        .await;
    let env = TestEnv::with_server(server, Default::default()).await;
    let a = env.state.identity.resolve(ip("100.89.0.2"));
    let b = env.state.identity.resolve(ip("100.89.0.3"));
    let (a, b) = tokio::join!(a, b);
    assert!(a.is_ok() && b.is_ok());
    env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
}

#[tokio::test]
async fn invalidate_forces_refresh() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/users"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_netbird::users_fixture()))
        .expect(2)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/peers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(mock_netbird::peers_fixture()))
        .expect(2)
        .mount(&server)
        .await;
    let env = TestEnv::with_server(server, Default::default()).await;
    env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
    env.state.identity.invalidate().await;
    env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
}

#[tokio::test]
async fn netbird_down_uses_stale_snapshot() {
    let env = TestEnv::new().await;
    env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
    env.state.identity.invalidate().await;
    mock_netbird::mount_all_fail(&env.server).await;
    let c = env.state.identity.resolve(ip("100.89.0.2")).await.unwrap();
    assert_eq!(c.user.id, "u-alice");
}

#[tokio::test]
async fn netbird_down_without_cache_is_upstream_error() {
    let env = TestEnv::new().await;
    mock_netbird::mount_all_fail(&env.server).await;
    let e = env.state.identity.resolve(ip("100.89.0.2")).await.err().unwrap();
    assert_eq!(e.code, ErrorCode::UpstreamUnavailable);
    assert!(!env.state.netbird.upstream_ok());
}

#[tokio::test]
async fn wrong_pat_is_upstream_error() {
    let env = TestEnv::new().await;
    std::fs::write(env.state.config.pat_file.clone(), "wrong").unwrap();
    let e = env.state.identity.resolve(ip("100.89.0.2")).await.err().unwrap();
    assert_eq!(e.code, ErrorCode::UpstreamUnavailable);
}
