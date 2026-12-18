use dotenv::{dotenv, var};
use std::{collections::HashMap, time::Duration};

use crate::{
    protocol::Audio,
    server::api::{audio::audio::AudioHandler, words::words::WordHandler},
};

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

    pub fn start_game(&mut self, admin: String) -> bool {
        if admin == self.admin { true } else { false }
    }

    pub fn submit_guess(&mut self, player: String, guess: (String, Duration)) -> bool {
        if self.word == guess.0.to_lowercase() {
            self.player_guesses.insert(player, guess);
            true
        } else {
            false
        }
    }

    pub fn is_current_word(&self, word: &str) -> bool {
        self.word == word.to_lowercase()
    }

    pub fn game_winner(&mut self) -> (String, String) {
        let mut winner = String::new();
        let mut best_time = Duration::MAX;

        for (player, (_guess, time)) in &self.player_guesses {
            if *time < best_time {
                best_time = *time;
                winner = player.clone();
            }
        }

        self.player_guesses.clear();
        (winner, self.word.clone())
    }

    pub async fn new_round(&mut self) -> (usize, Audio) {
        // TODO: Handle errors properly
        let word = self.word_handler.new_word().await;
        self.word = word.word.clone().to_lowercase();

        let audio = self
            .audio_handler
            .get_audio(&word.audio_filename)
            .await
            .unwrap();

        (self.word.chars().count(), audio)
    }
}
