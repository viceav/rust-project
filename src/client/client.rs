use std::time::Instant;

use futures_util::StreamExt;
use libp2p::{
    PeerId, Swarm, mdns::Event::Discovered, request_response::Event::Message, swarm::SwarmEvent,
};
use tokio::{
    select,
    sync::mpsc::{Receiver, Sender},
};

use crate::{
    client::{
        playback::Playback,
        tui::{IncomingEvent, OutgoingEvent},
    },
    protocol::{Audio, MyBehaviour, MyBehaviourEvent, Request},
};

struct Client {
    audio: Audio,
    playback: Playback,
    start: Instant,
    code: String,
    swarm: Swarm<MyBehaviour>,
    server: Option<PeerId>,
    rx: Receiver<OutgoingEvent>,
    tx: Sender<IncomingEvent>,
}

impl Client {
    async fn adftry(&mut self) {
        select! {
            Some(event) = self.rx.recv() => {
                self.handle_tui_event(event).await;
            }
            event = self.swarm.select_next_some() => {
                self.handle_event(event).await;
            }
        }
    }

    async fn handle_tui_event(&mut self, event: OutgoingEvent) {
        match event {
            OutgoingEvent::SubmitAnswer(answer) => {
                if let Some(server) = self.server {
                    self.swarm.behaviour_mut().request_response.send_request(
                        &server,
                        Request::AnswerRequest {
                            word: answer,
                            duration: self.start.elapsed(),
                        },
                    );
                }
            }
            OutgoingEvent::RequestAudioPlayback => {
                let _ = self.playback.play(self.audio.clone());
                ()
            }
        }
    }

    async fn handle_event(&mut self, event: SwarmEvent<MyBehaviourEvent>) {
        match event {
            SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(Discovered(list))) => {
                for (peer_id, _) in list {
                    self.swarm.behaviour_mut().request_response.send_request(
                        &peer_id,
                        Request::PairRequest {
                            code: self.code.clone(),
                        },
                    );
                }
            }
            SwarmEvent::Behaviour(MyBehaviourEvent::RequestResponse(Message {
                message, ..
            })) => match message {
                libp2p::request_response::Message::Request { request, .. } => todo!(),
                libp2p::request_response::Message::Response { response, .. } => todo!(),
            },
            _ => {}
        }
    }
}
