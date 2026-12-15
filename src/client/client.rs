use std::{collections::HashSet, time::Instant};

use futures_util::StreamExt;
use libp2p::{
    PeerId, Swarm,
    mdns::Event::{Discovered, Expired},
    request_response::Event::Message,
    swarm::SwarmEvent,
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
    protocol::{Audio, MyBehaviour, MyBehaviourEvent, Request, Response},
};

pub struct Client {
    audio: Audio,
    playback: Playback,
    start: Instant,
    admin: String,
    code: String,
    server: Option<PeerId>,
    possible_servers: HashSet<PeerId>,
    swarm: Swarm<MyBehaviour>,
    rx: Receiver<OutgoingEvent>,
    tx: Sender<IncomingEvent>,
}

impl Client {
    pub fn new(tx: Sender<IncomingEvent>, rx: Receiver<OutgoingEvent>, admin: String) -> Self {
        // setup swarm
        //
        let playback = Playback::new().expect("Failed to initialize audio playback");

        Client {
            audio: Vec::new(),
            playback,
            start: Instant::now(),
            admin,
            code: "".to_string(),
            server: None,
            possible_servers: HashSet::new(),
            swarm: todo!(),
            rx,
            tx,
        }
    }

    async fn run(&mut self) {
        loop {
            if self.code.is_empty() {
                // Waiting for the code so we can discover and connect to the server
                match self.rx.recv().await {
                    Some(event) => self.handle_tui_event(event).await,
                    _ => {}
                }
            } else {
                select! {
                    Some(event) = self.rx.recv() => self.handle_tui_event(event).await,
                    event = self.swarm.select_next_some() => self.handle_swarm_event(event).await,
                }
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
            }
            OutgoingEvent::PairRequest(code) => {
                for peer_id in self.possible_servers.iter() {
                    self.swarm.behaviour_mut().request_response.send_request(
                        &peer_id,
                        Request::PairRequest {
                            code: self.code.clone(),
                        },
                    );
                }
            }
        }
    }

    async fn handle_swarm_event(&mut self, event: SwarmEvent<MyBehaviourEvent>) {
        match event {
            SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(Discovered(list))) => {
                for (peer_id, _) in list {
                    self.possible_servers.insert(peer_id);
                }
            }
            SwarmEvent::Behaviour(MyBehaviourEvent::Mdns(Expired(list))) => {
                for (peer_id, _) in list {
                    self.possible_servers.remove(&peer_id);
                }
            }
            SwarmEvent::Behaviour(MyBehaviourEvent::RequestResponse(Message {
                peer,
                message,
                ..
            })) => match message {
                libp2p::request_response::Message::Response { response, .. } => match response {
                    Response::PairResponse { success } => {
                        if success {
                            self.server = Some(peer);
                            // self.tx.send(IncomingEvent::PairSuccess).await;
                        }
                    }
                    Response::NewGame { word_len, audio } => {
                        self.audio = audio;
                        self.tx.send(IncomingEvent::NewGame(word_len)).await;
                    }
                    Response::AnswerResponse { correct } => {
                        self.tx.send(IncomingEvent::AnswerResult(correct)).await;
                    }
                },
                _ => {}
            },
            _ => {}
        }
    }
}
