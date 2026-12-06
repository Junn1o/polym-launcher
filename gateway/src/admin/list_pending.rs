use sqlx::SqlitePool;

use super::{AdminResult, Report};
use crate::netbird::{Idp, NetbirdClient};
use crate::pending;

fn idp_name(idp: Idp) -> &'static str {
    match idp {
        Idp::Local => "local",
        Idp::Google => "google",
        Idp::Other => "other",
    }
}

pub async fn run(client: &NetbirdClient, db: &SqlitePool) -> AdminResult {
    let users = client.list_users().await?;
    let list = pending::list(db, &users).await?;
    let text = if list.is_empty() {
        "Không có tài khoản chờ duyệt.".to_string()
    } else {
        let mut out = format!("{:<20}  {:<6}  {:<32}  {:<20}  {}", "THỜI GIAN", "IDP", "EMAIL", "TÊN", "ID");
        for u in &list {
            out.push_str(&format!(
                "\n{:<20}  {:<6}  {:<32}  {:<20}  {}",
                u.registered_at_estimate,
                idp_name(u.idp),
                u.email,
                u.name,
                u.id
            ));
        }
        out
    };
    Ok(Report { text, json: serde_json::to_value(&list).unwrap_or_default() })
}
