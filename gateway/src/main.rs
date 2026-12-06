use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Context;
use clap::Parser;
use polym_gateway::config::{self, Config};
use polym_gateway::password::SudoWrapper;
use polym_gateway::recovery::Recovery;
use polym_gateway::state::AppState;
use polym_gateway::{app, db, net};
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "polym-gateway", version)]
struct Args {
    #[arg(long, default_value = config::DEFAULT_PATH)]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .init();

    let args = Args::parse();
    let config = Config::load(&args.config)?;
    let pool = db::open(&config.db_path).await.context("không mở được DB")?;
    let state = AppState::new(config, pool, Arc::new(SudoWrapper::default()), Recovery::default())?;

    if let Err(e) = polym_gateway::secrets::read_secret(&state.config.pat_file) {
        tracing::error!(error = %e, "PAT chưa sẵn sàng; các chức năng cần NetBird sẽ trả UPSTREAM_UNAVAILABLE");
    }
    {
        let s = state.clone();
        tokio::spawn(async move {
            if let Err(e) = s.identity.snapshot().await {
                tracing::warn!(error = ?e, "lần gọi NetBird đầu tiên thất bại");
            }
        });
    }
    tokio::task::spawn_blocking(polym_gateway::recovery::warm_up);
    net::spawn_vpn_ip_monitor(state.config.server_wt0_ip, state.vpn_ip_mismatch.clone());

    let onboard = net::bind(state.config.onboard_listen).context("bind onboard")?;
    let private = net::bind(state.config.private_listen).context("bind private")?;
    tracing::info!(
        onboard = %state.config.onboard_listen,
        private = %state.config.private_listen,
        version = env!("CARGO_PKG_VERSION"),
        "polym-gateway started"
    );

    let onboard_app = app::onboard_router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();
    let private_app = app::private_router(state.clone()).into_make_service_with_connect_info::<SocketAddr>();

    tokio::try_join!(
        async { axum::serve(onboard, onboard_app).with_graceful_shutdown(shutdown()).await },
        async { axum::serve(private, private_app).with_graceful_shutdown(shutdown()).await },
    )?;
    Ok(())
}

async fn shutdown() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};
        let mut term = signal(SignalKind::terminate()).expect("SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}
