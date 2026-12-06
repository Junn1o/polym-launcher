use std::collections::HashSet;

use serde::Serialize;
use sqlx::SqlitePool;
use time::OffsetDateTime;
use time::format_description::well_known::Rfc3339;

use crate::db::{format_rfc3339, now_rfc3339};
use crate::netbird::{Idp, User};

#[derive(Debug, Clone, Serialize)]
pub struct PendingUser {
    pub id: String,
    pub name: String,
    pub email: String,
    pub idp: Idp,
    pub registered_at_estimate: String,
}

// NetBird returns Go's zero time for users who never logged in; treat that as absent.
fn usable_last_login(raw: Option<&str>) -> Option<OffsetDateTime> {
    let t = OffsetDateTime::parse(raw?, &Rfc3339).ok()?;
    (t.year() > 1970).then_some(t)
}

pub async fn list(db: &SqlitePool, users: impl IntoIterator<Item = &User>) -> sqlx::Result<Vec<PendingUser>> {
    let pending: Vec<&User> =
        users.into_iter().filter(|u| u.pending_approval && !u.is_service_user).collect();
    let ids: HashSet<&str> = pending.iter().map(|u| u.id.as_str()).collect();

    let seen: Vec<String> = sqlx::query_scalar("SELECT user_id FROM pending_seen").fetch_all(db).await?;
    for stale in seen.iter().filter(|id| !ids.contains(id.as_str())) {
        sqlx::query("DELETE FROM pending_seen WHERE user_id = ?").bind(stale).execute(db).await?;
    }

    let mut out = Vec::with_capacity(pending.len());
    for u in pending {
        let estimate = match usable_last_login(u.last_login.as_deref()) {
            Some(t) => format_rfc3339(t),
            None => first_seen(db, &u.id).await?,
        };
        out.push(PendingUser {
            id: u.id.clone(),
            name: u.name.clone(),
            email: u.email.clone(),
            idp: u.idp(),
            registered_at_estimate: estimate,
        });
    }
    out.sort_by(|a, b| b.registered_at_estimate.cmp(&a.registered_at_estimate));
    Ok(out)
}

async fn first_seen(db: &SqlitePool, user_id: &str) -> sqlx::Result<String> {
    sqlx::query("INSERT OR IGNORE INTO pending_seen (user_id, first_seen_at) VALUES (?, ?)")
        .bind(user_id)
        .bind(now_rfc3339())
        .execute(db)
        .await?;
    sqlx::query_scalar("SELECT first_seen_at FROM pending_seen WHERE user_id = ?")
        .bind(user_id)
        .fetch_one(db)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_garbage_last_login_ignored() {
        assert!(usable_last_login(Some("0001-01-01T00:00:00Z")).is_none());
        assert!(usable_last_login(Some("")).is_none());
        assert!(usable_last_login(None).is_none());
        assert!(usable_last_login(Some("2026-12-06T06:30:54.477782Z")).is_some());
    }
}
