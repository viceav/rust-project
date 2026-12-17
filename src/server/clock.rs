use std::time::Duration;

use tokio::sync::mpsc::{Receiver, Sender};

use crate::clock::Clock;

pub enum ClockRequest {
    StartCountdown(Duration),
}

pub enum ClockResponse {
    CountdownFinished,
}

pub struct ServerClock {
    clock: Clock,
    rx: Receiver<ClockRequest>,
    tx: Sender<ClockResponse>,
}

impl ServerClock {
    pub fn new(tx: Sender<ClockResponse>, rx: Receiver<ClockRequest>) -> Self {
        ServerClock {
            clock: Clock::new(),
            rx,
            tx,
        }
    }

    pub async fn run(&mut self) {
        loop {
            if let Some(event) = self.rx.recv().await {
                self.handle_request(event).await;
            }
        }
    }

    async fn handle_request(&mut self, event: ClockRequest) {
        match event {
            ClockRequest::StartCountdown(duration) => {
                self.clock.sleep(duration).await;
                let _ = self.tx.send(ClockResponse::CountdownFinished).await;
            }
        }
    }
}
