use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;

use tokio::time::Instant;

pub const RECEIVING_TTL: Duration = Duration::from_secs(90);
const PURGE_AFTER: Duration = Duration::from_secs(600);

#[derive(Default)]
pub struct Presence {
    entries: Mutex<HashMap<String, (bool, Instant)>>,
}

impl Presence {
    pub fn report(&self, peer_id: &str, receiving: bool) {
        let now = Instant::now();
        let mut map = self.entries.lock().unwrap_or_else(|p| p.into_inner());
        map.retain(|_, (_, at)| now.duration_since(*at) < PURGE_AFTER);
        map.insert(peer_id.to_string(), (receiving, now));
    }

    pub fn is_receiving(&self, peer_id: &str) -> bool {
        let map = self.entries.lock().unwrap_or_else(|p| p.into_inner());
        matches!(map.get(peer_id), Some((true, at)) if at.elapsed() < RECEIVING_TTL)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(start_paused = true)]
    async fn expires_after_90s() {
        let p = Presence::default();
        p.report("a", true);
        assert!(p.is_receiving("a"));
        tokio::time::advance(Duration::from_secs(89)).await;
        assert!(p.is_receiving("a"));
        tokio::time::advance(Duration::from_secs(2)).await;
        assert!(!p.is_receiving("a"));
    }

    #[tokio::test(start_paused = true)]
    async fn false_report_turns_off_and_unknown_is_off() {
        let p = Presence::default();
        p.report("a", true);
        p.report("a", false);
        assert!(!p.is_receiving("a"));
        assert!(!p.is_receiving("b"));
    }

    #[tokio::test(start_paused = true)]
    async fn old_entries_purged() {
        let p = Presence::default();
        p.report("a", true);
        tokio::time::advance(PURGE_AFTER + Duration::from_secs(1)).await;
        p.report("b", true);
        assert_eq!(p.entries.lock().unwrap().len(), 1);
    }
}
