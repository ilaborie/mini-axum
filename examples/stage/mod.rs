use std::time::{Duration, Instant};

mod hat;
pub use hat::*;

mod rabbit;
pub use rabbit::*;

mod audience;
pub use audience::*;

#[derive(Clone)]
pub struct Stage {
    started_at: Instant,
    pub(super) rabbit_pool: RabbitPool,
}

impl Stage {
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let started_at = Instant::now();
        let rabbit_pool = RabbitPool::default();
        Self {
            started_at,
            rabbit_pool,
        }
    }

    #[must_use]
    pub fn uptime(&self) -> Duration {
        self.started_at.elapsed()
    }
}
