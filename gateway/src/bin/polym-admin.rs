use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use polym_gateway::admin::{
    self, AdminError, AdminResult, invite, list_pending, revoke, smb_rotate, validate_tools,
};
use polym_gateway::config::Config;
use polym_gateway::db;
use polym_gateway::netbird::NetbirdClient;
use serde_json::json;
use tracing_subscriber::EnvFilter;

#[derive(Parser)]
#[command(name = "polym-admin", version, about = "Công cụ quản trị Polym trên server")]
struct Cli {
    #[arg(long, global = true, default_value = "/etc/polym/gateway.toml")]
    config: PathBuf,
    /// In kết quả dạng JSON một dòng
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Tạo link mời cho email
    Invite {
        email: String,
        name: String,
        #[arg(long, default_value_t = 3)]
        days: u32,
        #[arg(long = "group")]
        groups: Vec<String>,
    },
    /// Liệt kê tài khoản chờ duyệt
    ListPending,
    /// Thu hồi mọi recovery key của một email
    RevokeRecovery { email: String },
    /// Đổi mật khẩu Samba của user polym
    SmbRotate,
    /// Kiểm tra file cấu hình công cụ
    ValidateTools { path: Option<PathBuf> },
}

async fn with_db<F, Fut>(config: &Config, f: F) -> AdminResult
where
    F: FnOnce(sqlx::SqlitePool) -> Fut,
    Fut: std::future::Future<Output = AdminResult>,
{
    let pool = db::open(&config.db_path)
        .await
        .map_err(|e| AdminError::Business(format!("không mở được {}: {e}", config.db_path.display())))?;
    let result = f(pool.clone()).await;
    pool.close().await;
    admin::fix_db_owner(&config.db_path);
    result
}

fn client(config: &Config) -> Result<NetbirdClient, AdminError> {
    NetbirdClient::new(&config.netbird_api, config.pat_file.clone())
        .map_err(|e| AdminError::Business(format!("không tạo được client NetBird: {e}")))
}

async fn run(cli: Cli) -> AdminResult {
    let config = Config::load(&cli.config)
        .map_err(|e| AdminError::Business(format!("không đọc được {}: {e:#}", cli.config.display())))?;
    match cli.command {
        Command::Invite { email, name, days, groups } => {
            let args = invite::InviteArgs { email, name, days, groups };
            invite::run(&client(&config)?, &config.domain, args).await
        }
        Command::ListPending => {
            let nb = client(&config)?;
            with_db(&config, |db| async move { list_pending::run(&nb, &db).await }).await
        }
        Command::RevokeRecovery { email } => {
            with_db(&config, |db| async move { revoke::run(&db, &email).await }).await
        }
        Command::SmbRotate => {
            let file = config.smb_password_file.clone();
            let user = config.smb_user.clone();
            with_db(
                &config,
                |db| async move { smb_rotate::run(&db, &file, &user, &smb_rotate::Smbpasswd).await },
            )
            .await
        }
        Command::ValidateTools { path } => validate_tools::run(&path.unwrap_or(config.tool_config.clone())),
    }
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("warn")))
        .init();
    let json_out = cli.json;
    match run(cli).await {
        Ok(report) => {
            if json_out {
                println!("{}", report.json);
            } else {
                println!("{}", report.text);
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            if json_out {
                println!("{}", json!({ "ok": false, "error": e.to_string(), "exit": e.exit_code() }));
            } else {
                eprintln!("{e}");
            }
            ExitCode::from(e.exit_code() as u8)
        }
    }
}
