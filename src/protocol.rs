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
    PairRequest { code: String },
    StartGame { admin: String },
    AnswerRequest { word: String, duration: Duration },
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Response {
    PairResponse {
        success: bool,
    },
    NewGame {
        word_len: usize,
        #[serde(with = "serde_bytes")]
        audio: Audio,
    },
    AnswerResponse {
        correct: bool,
    },
}

#[derive(NetworkBehaviour)]
pub struct MyBehaviour {
    mdns: mdns::tokio::Behaviour,
    pub request_response: request_response::json::Behaviour<Request, Response>,
}
