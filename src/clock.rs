use std::time::Duration;

use tokio::time::{Instant, sleep_until};

pub struct Clock {
    clock: Instant,
    start: Instant,
    delta: Duration,
}

impl Clock {
    pub fn new() -> Self {
        Clock {
            clock: Instant::now(),
            start: Instant::now(),
            delta: Duration::from_secs(0),
        }
    }

    pub async fn sleep(&mut self, duration: Duration) {
        if let Some(sync_clock) = self.clock.checked_add(self.delta) {
            self.start = sync_clock + duration;
        } else {
            self.start = self.clock + duration;
        }
        sleep_until(self.start).await
    }

    pub fn set_delta(&mut self, delta: Duration) {
        self.delta = delta;
    }

    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }
}
