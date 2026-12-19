use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use futures_util::StreamExt;
use libp2p::{
    PeerId, StreamProtocol, Swarm, SwarmBuilder, mdns, noise,
    request_response::{self, Event::Message, ProtocolSupport},
    swarm::SwarmEvent,
    tcp, yamux,
};
use tokio::{
    select,
    sync::mpsc::{Receiver, Sender},
};

use crate::{
    protocol::{Audio, MyBehaviour, MyBehaviourEvent, Request, Response},
    server::{
        clock::{ClockRequest, ClockResponse, ServerClock},
        game::Game,
    },
};

pub struct Server {
    game: Game,
    code: String,
    pairing: bool,
    receiving_answers: bool,
    first_received: bool,
    clients: HashMap<PeerId, String>,
    swarm: Swarm<MyBehaviour>,
    rx: Receiver<ClockResponse>,
    tx: Sender<ClockRequest>,
}

impl Server {
    pub fn new(admin: String) -> Result<(Self, String), Box<dyn std::error::Error>> {
        let code = Server::generate_code();
        let (clock_tx, clock_rx) = tokio::sync::mpsc::channel::<ClockRequest>(1);
        let (server_tx, server_rx) = tokio::sync::mpsc::channel::<ClockResponse>(1);

        tokio::task::spawn(async move {
            let mut clock = ServerClock::new(server_tx, clock_rx);
            clock.run().await;
        });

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

        Ok((
            Server {
                game: Game::new(admin),
                code: code.clone(),
                pairing: true,
                receiving_answers: false,
                first_received: false,
                clients: HashMap::new(),
                swarm,
                rx: server_rx,
                tx: clock_tx,
            },
            code,
        ))
    }

    pub async fn run(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        self.swarm.listen_on("/ip4/0.0.0.0/tcp/0".parse()?)?;

        loop {
            select! {
                Some(clock_event) = self.rx.recv() => self.handle_clock_event(clock_event).await,
                swarm_event = self.swarm.select_next_some() => self.handle_swarm_event(swarm_event).await,
            }
        }
    }

    fn generate_code() -> String {
        let mut code = vec![];
        for _ in 0..6 {
            let value = rand::random_range(0..9);
            code.push(value);
        }
        String::from_iter(code.iter().map(|v| v.to_string()))
    }

    async fn handle_swarm_event(&mut self, event: SwarmEvent<MyBehaviourEvent>) {
        match event {
            SwarmEvent::Behaviour(MyBehaviourEvent::RequestResponse(Message {
                peer,
                message,
                ..
            })) => match message {
                libp2p::request_response::Message::Request {
                    request, channel, ..
                } => match request {
                    Request::PairRequest { code, player } => {
                        if self.pairing {
                            let success: bool;

                            if self.code == code {
                                success = true;
                                self.clients.insert(peer, player);
                            } else {
                                success = false;
                            }

                            let _ = self
                                .swarm
                                .behaviour_mut()
                                .request_response
                                .send_response(channel, Response::PairResponse { success });
                        }
                    }
                    Request::StartGame { admin } => {
                        if self.game.start_game(admin) {
                            self.pairing = false;
                            let (word_len, audio) = self.game.new_round().await;
                            self.send_game_to_peers(word_len, audio, String::new(), String::new())
                                .await
                        };
                    }
                    Request::AnswerRequest { word, duration } => {
                        if self.receiving_answers
                            && let Some(player) = self.clients.get(&peer)
                        {
                            if !self.first_received && self.game.is_current_word(&word) {
                                self.first_received = true;
                                let _ = self
                                    .tx
                                    .send(ClockRequest::StartCountdown(
                                        Duration::from_secs(1) + Duration::from_millis(500),
                                    ))
                                    .await;
                            }
                            let correct =
                                self.game.submit_guess(player.to_string(), (word, duration));
                            let _ = self
                                .swarm
                                .behaviour_mut()
                                .request_response
                                .send_response(channel, Response::AnswerResponse { correct });
                        }
                    }
                    _ => {}
                },
                _ => {}
            },
            _ => {}
        }
    }

    async fn handle_clock_event(&mut self, event: ClockResponse) {
        match event {
            ClockResponse::CountdownFinished => {
                self.receiving_answers = false;
                let (winner, word) = self.game.game_winner();
                let (word_len, audio) = self.game.new_round().await;
                self.send_game_to_peers(word_len, audio, word, winner).await;
            }
        }
    }

    async fn send_game_to_peers(
        &mut self,
        word_len: usize,
        audio: Audio,
        previous_word: String,
        previous_winner: String,
    ) {
        self.first_received = false;
        self.receiving_answers = true;
        for (peer, _) in &self.clients {
            let _ = self.swarm.behaviour_mut().request_response.send_request(
                peer,
                Request::NewGame {
                    word_len,
                    audio: audio.clone(),
                    duration: Duration::from_secs(2),
                    previous_word: previous_word.clone(),
                    previous_winner: previous_winner.clone(),
                },
            );
        }
        let _ = self
            .tx
            .send(ClockRequest::StartDeadline(Duration::from_secs(10)))
            .await;
    }
}
