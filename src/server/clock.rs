use std::time::Duration;

use tokio::{
    select,
    sync::mpsc::{Receiver, Sender},
    time::{Instant, sleep_until},
};

pub enum ClockRequest {
    StartCountdown(Duration),
    StartDeadline(Duration),
}

pub enum ClockResponse {
    CountdownFinished,
}

pub struct ServerClock {
    deadline: Option<Instant>,
    rx: Receiver<ClockRequest>,
    tx: Sender<ClockResponse>,
}

impl ServerClock {
    pub fn new(tx: Sender<ClockResponse>, rx: Receiver<ClockRequest>) -> Self {
        ServerClock {
            deadline: None,
            rx,
            tx,
        }
    }

    pub async fn run(&mut self) {
        loop {
            select! {
                Some(event) = self.rx.recv() =>  self.handle_request(event),
                _ = sleep_until(self.deadline.unwrap_or_else(Instant::now)),
                    if self.deadline.is_some()=> self.after_deadline().await,
            }
        }
    }

    fn handle_request(&mut self, event: ClockRequest) {
        match event {
            ClockRequest::StartCountdown(duration) => {
                if self.deadline.is_some() {
                    self.deadline = Some(Instant::now() + duration);
                }
            }
            ClockRequest::StartDeadline(duration) => {
                self.deadline = Some(Instant::now() + duration);
            }
        }
    }

    async fn after_deadline(&mut self) {
        self.deadline = None;
        let _ = self.tx.send(ClockResponse::CountdownFinished).await;
    }
}
