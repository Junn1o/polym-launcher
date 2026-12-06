mod support;

use std::time::{Duration, Instant};

use axum::http::StatusCode;
use support::{TestEnv, call, get};

// SC-007: 50 concurrent clients, p95 under 1 s. Run by hand:
// cargo test -p polym-gateway --release --test perf_private -- --ignored --nocapture
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore]
async fn fifty_clients_me_and_peers_p95_under_1s() {
    const CLIENTS: usize = 50;
    const ROUNDS: usize = 20;
    let env = TestEnv::new().await;
    let router = env.private();
    let ips: [[u8; 4]; 4] = [[100, 89, 0, 2], [100, 89, 0, 3], [100, 89, 0, 4], [100, 89, 0, 6]];

    let mut tasks = Vec::new();
    for c in 0..CLIENTS {
        let router = router.clone();
        let ip = ips[c % ips.len()];
        tasks.push(tokio::spawn(async move {
            let mut samples = Vec::with_capacity(ROUNDS * 2);
            for _ in 0..ROUNDS {
                for uri in ["/me", "/peers"] {
                    let t = Instant::now();
                    let r = call(&router, ip, get(uri)).await;
                    assert_eq!(r.status, StatusCode::OK);
                    samples.push(t.elapsed());
                }
            }
            samples
        }));
    }
    let mut all: Vec<Duration> = Vec::new();
    for t in tasks {
        all.extend(t.await.unwrap());
    }
    all.sort();
    let p95 = all[all.len() * 95 / 100];
    println!(
        "requests={} p50={:?} p95={:?} max={:?}",
        all.len(),
        all[all.len() / 2],
        p95,
        all.last().unwrap()
    );
    assert!(p95 < Duration::from_secs(1), "p95 {p95:?}");
}
