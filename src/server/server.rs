use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use dotenv::{dotenv, var};
use libp2p::{PeerId, Swarm, request_response::Event::Message, swarm::SwarmEvent};

use crate::{
    clock::Clock,
    protocol::{self, MyBehaviour, MyBehaviourEvent, Request, Response},
    server::{
        api::{audio::audio::AudioHandler, words::words::WordHandler},
        game::Game,
    },
};

const WORD_BASE_URL: &str = "WORD_BASE_URL";
const WORD_EDITION: &str = "WORD_EDITION";
const AUDIO_BASE_URL: &str = "AUDIO_BASE_URL";

pub struct Server {
    clock: Clock,
    game: Game,
    code: String,
    clients: HashSet<PeerId>,
    swarm: Swarm<MyBehaviour>,
    word_handler: WordHandler,
    audio_handler: AudioHandler,
}

impl Server {
    pub fn new(admin: String) -> (Self, String) {
        let _ = dotenv();

        let word_base_url = var(WORD_BASE_URL).expect(WORD_BASE_URL);
        let word_edition = var(WORD_EDITION).expect(WORD_EDITION);
        let audio_base_url = var(AUDIO_BASE_URL).expect(AUDIO_BASE_URL);

        let code = Server::generate_code();

        (
            Server {
                clock: Clock::new(),
                game: Game::new(admin),
                code: code,
                clients: HashSet::new(),
                swarm: todo!(),
                word_handler: WordHandler::new(&word_base_url, &word_edition),
                audio_handler: AudioHandler::new(&audio_base_url),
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
                    Request::StartGame { admin } => self.game.start_game(admin),
                    Request::AnswerRequest { word, duration } => todo!(),
                    _ => {}
                },
                _ => {}
            },
            _ => {}
        }
    }
}
