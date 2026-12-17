use dotenv::{dotenv, var};
use std::{collections::HashMap, time::Duration};

use crate::server::api::{audio::audio::AudioHandler, words::words::WordHandler};

const WORD_BASE_URL: &str = "WORD_BASE_URL";
const WORD_EDITION: &str = "WORD_EDITION";
const AUDIO_BASE_URL: &str = "AUDIO_BASE_URL";

pub struct Game {
    admin: String,
    word: String,
    player_guesses: HashMap<String, (String, Duration)>,
    word_handler: WordHandler,
    audio_handler: AudioHandler,
}

impl Game {
    pub fn new(admin: String) -> Self {
        let _ = dotenv();

        let word_base_url = var(WORD_BASE_URL).expect(WORD_BASE_URL);
        let word_edition = var(WORD_EDITION).expect(WORD_EDITION);
        let audio_base_url = var(AUDIO_BASE_URL).expect(AUDIO_BASE_URL);

        Game {
            admin,
            word: String::new(),
            player_guesses: HashMap::new(),
            word_handler: WordHandler::new(&word_base_url, &word_edition),
            audio_handler: AudioHandler::new(&audio_base_url),
        }
    }
}
