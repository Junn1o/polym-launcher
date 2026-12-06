use serde_json::json;

use super::{AdminError, AdminResult, Report};
use crate::netbird::{InviteRequest, NetbirdClient};
use crate::password;

pub struct InviteArgs {
    pub email: String,
    pub name: String,
    pub days: u32,
    pub groups: Vec<String>,
}

pub async fn run(client: &NetbirdClient, domain: &str, args: InviteArgs) -> AdminResult {
    let email = args.email.trim().to_string();
    if !password::valid_email(&email) {
        return Err(AdminError::Usage(format!("email không hợp lệ: {email}")));
    }
    let name = args.name.trim().to_string();
    if name.is_empty() {
        return Err(AdminError::Usage("tên không được rỗng".into()));
    }
    if !(1..=365).contains(&args.days) {
        return Err(AdminError::Usage("--days phải trong khoảng 1-365".into()));
    }
    let req = InviteRequest {
        email: email.clone(),
        name,
        role: "user".into(),
        auto_groups: args.groups,
        expires_in: Some(u64::from(args.days) * 86_400),
    };
    let resp = client.create_invite(&req).await?;
    let link = format!("https://{domain}/invite?token={}", resp.invite_token);
    let expires = resp.invite_expires_at.unwrap_or_default();
    tracing::info!(target: "audit", action = "invite", email = %email, result = "ok");
    Ok(Report {
        text: format!("Link: {link}\nHết hạn: {expires}"),
        json: json!({ "link": link, "expires_at": expires }),
    })
}
