use std::collections::HashSet;

use libp2p::{PeerId, Swarm, request_response::Event::Message, swarm::SwarmEvent};

use crate::{
    clock::Clock,
    protocol::{self, MyBehaviour, MyBehaviourEvent, Request, Response},
    server::{
        api::{audio::audio::AudioHandler, words::words::WordHandler},
        game::Game,
    },
};

pub struct Server {
    clock: Clock,
    game: Game,
    code: String,
    pairing: bool,
    clients: HashSet<PeerId>,
    swarm: Swarm<MyBehaviour>,
}

impl Server {
    pub fn new(admin: String) -> (Self, String) {
        let code = Server::generate_code();

        (
            Server {
                clock: Clock::new(),
                game: Game::new(admin),
                code: code,
                pairing: true,
                clients: HashSet::new(),
                swarm: todo!(),
            },
            code,
        )
    }

    fn generate_code() -> String {
        let mut code = vec![];
        for _ in 0..6 {
            let value = rand::random_range(0..9);
            code.push(value);
        }
        String::from_iter(code.iter().map(|v| v.to_string()))
    }

    fn handle_swarm_event(&mut self, event: SwarmEvent<MyBehaviourEvent>) {
        match event {
            SwarmEvent::Behaviour(MyBehaviourEvent::RequestResponse(Message {
                peer,
                message,
                ..
            })) => match message {
                libp2p::request_response::Message::Request {
                    request, channel, ..
                } => match request {
                    protocol::Request::PairRequest { code } => {
                        if self.pairing {
                            let success: bool;

                            if self.code == code {
                                success = true;
                                self.clients.insert(peer);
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
                        };
                    }
                    Request::AnswerRequest { word, duration } => todo!(),
                    _ => {}
                },
                _ => {}
            },
            _ => {}
        }
    }
}
