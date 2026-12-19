use std::time::Duration;

use tokio::time::{Instant, sleep_until};

pub struct Clock {
    start: Instant,
    delta: Duration,
}

impl Clock {
    pub fn new() -> Self {
        Clock {
            start: Instant::now(),
            delta: Duration::from_secs(0),
        }
    }

    pub async fn sleep(&mut self, duration: Duration) {
        let now = Instant::now();
        if let Some(sync_clock) = now.checked_add(self.delta) {
            self.start = sync_clock + duration;
        } else {
            self.start = now + duration;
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
