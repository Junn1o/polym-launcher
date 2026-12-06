use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;

pub const VERIFY_CONCURRENCY: usize = 4;
pub const PERMIT_WAIT: Duration = Duration::from_secs(10);

pub struct Recovery {
    #[allow(dead_code)]
    sem: Arc<Semaphore>,
    #[allow(dead_code)]
    wait: Duration,
}

impl Recovery {
    pub fn new(concurrency: usize, wait: Duration) -> Self {
        Self { sem: Arc::new(Semaphore::new(concurrency)), wait }
    }
}

impl Default for Recovery {
    fn default() -> Self {
        Self::new(VERIFY_CONCURRENCY, PERMIT_WAIT)
    }
}
