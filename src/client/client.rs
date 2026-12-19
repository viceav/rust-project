use std::collections::HashSet;

use futures_util::StreamExt;
use libp2p::{
    PeerId, StreamProtocol, Swarm, SwarmBuilder,
    mdns::{
        self, Config,
        Event::{Discovered, Expired},
    },
    noise,
    request_response::{self, Event::Message, ProtocolSupport},
    swarm::SwarmEvent,
    tcp, yamux,
};
use tokio::{
    select,
    sync::mpsc::{Receiver, Sender},
};

use crate::{
    client::{
        app::{
            app::{AppRequest, AppResponse},
            game::GameResponse,
            pair::PairResponse,
        },
        playback::Playback,
    },
    clock::Clock,
    protocol::{Audio, MyBehaviour, MyBehaviourEvent, Request, Response},
};

pub struct Client {
    audio: Audio,
    playback: Playback,
    clock: Clock,
    server: Option<PeerId>,
    possible_servers: HashSet<PeerId>,
    swarm: Swarm<MyBehaviour>,
    rx: Receiver<AppRequest>,
    tx: Sender<AppResponse>,
}

impl Client {
    pub fn new(
        tx: Sender<AppResponse>,
        rx: Receiver<AppRequest>,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let swarm = SwarmBuilder::with_new_identity()
            .with_tokio()
            .with_tcp(
                tcp::Config::default(),
                noise::Config::new,
                yamux::Config::default,
            )?
            .with_behaviour(|key| {
                let mdns = mdns::tokio::Behaviour::new(
                    mdns::Config::default(),
                    key.public().to_peer_id(),
                )?;

                let request_response = request_response::json::Behaviour::new(
                    [(
                        StreamProtocol::new("/spelling-game/1.0"),
                        ProtocolSupport::Full,
                    )],
                    request_response::Config::default(),
                );

                Ok(MyBehaviour {
                    mdns,
                    request_response,
                })
            })?
            .build();

        let playback = Playback::new().expect("Failed to initialize audio playback");

        Ok(Client {
            audio: Vec::new(),
            playback,
            clock: Clock::new(),
            server: None,
            possible_servers: HashSet::new(),
            swarm,
            rx,
            tx,
        })
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

        loop {
            select! {
                Some(event) = self.rx.recv() => self.handle_tui_event(event).await,
                event = self.swarm.select_next_some() => self.handle_swarm_event(event).await,
            }
        }
    }

    async fn handle_tui_event(&mut self, event: AppRequest) {
        match event {
            AppRequest::Game(game_request) => match game_request {
                super::app::game::GameRequest::RequestAudioPlayback => {
                    let _ = self.playback.play(self.audio.clone());
                }
                super::app::game::GameRequest::SubmitAnswer(answer) => {
                    if let Some(server) = self.server {
                        self.swarm.behaviour_mut().request_response.send_request(
                            &server,
                            Request::AnswerRequest {
                                word: answer,
                                duration: self.clock.elapsed(),
                            },
                        );
                    }
                }
            },
            AppRequest::Pair(pair_request) => match pair_request {
                super::app::pair::PairRequest::Code((code, player)) => {
                    for peer_id in self.possible_servers.iter() {
                        self.swarm.behaviour_mut().request_response.send_request(
                            &peer_id,
                            Request::PairRequest {
                                code: code.clone(),
                                player: player.clone(),
                            },
                        );
                    }
                }
                _ => {}
            },
            AppRequest::StartGame(admin) => {
                if let Some(server) = self.server {
                    self.swarm
                        .behaviour_mut()
                        .request_response
                        .send_request(&server, Request::StartGame { admin });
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
                        self.server = Some(peer);
                        let _ = self
                            .tx
                            .send(AppResponse::Pair(PairResponse::Paired(success)))
                            .await;
                    }
                    Response::AnswerResponse { correct } => {
                        let _ = self
                            .tx
                            .send(AppResponse::Game(GameResponse::AnswerResult(correct)))
                            .await;
                    }
                },
                libp2p::request_response::Message::Request { request, .. } => match request {
                    Request::NewGame {
                        word_len,
                        audio,
                        duration,
                        previous_word,
                        previous_winner,
                    } => {
                        self.audio = audio;
                        let _ = self
                            .tx
                            .send(AppResponse::Game(GameResponse::UpComingGame((
                                previous_word,
                                previous_winner,
                            ))))
                            .await;
                        self.clock.sleep(duration).await;
                        let _ = self
                            .tx
                            .send(AppResponse::Game(GameResponse::NewGame(word_len)))
                            .await;
                        self.playback
                            .play(self.audio.clone())
                            .expect("Failed to play audio");
                    }
                    _ => {}
                },
            },
            _ => {}
        }
    }
}
