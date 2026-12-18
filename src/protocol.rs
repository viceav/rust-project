use std::time::Duration;

use libp2p::{
    mdns,
    request_response::{self},
    swarm::NetworkBehaviour,
};
use serde::{Deserialize, Serialize};

pub type Audio = Vec<u8>;

#[derive(Debug, Serialize, Deserialize)]
pub enum Request {
    PairRequest {
        code: String,
        player: String,
    },
    StartGame {
        admin: String,
    },
    NewGame {
        word_len: usize,
        audio: Audio,
        duration: Duration,
        previous_word: String,
        previous_winner: String,
    },
    AnswerRequest {
        word: String,
        duration: Duration,
    },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Response {
    PairResponse { success: bool },
    AnswerResponse { correct: bool },
}

#[derive(NetworkBehaviour)]
pub struct MyBehaviour {
    pub mdns: mdns::tokio::Behaviour,
    pub request_response: request_response::json::Behaviour<Request, Response>,
}
