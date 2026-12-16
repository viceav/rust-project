use std::{collections::HashMap, time::Duration};

use libp2p::PeerId;

use crate::clock::Clock;

pub struct Game {
    admin: String,
    playing: bool,
    word: String,
    player_guesses: HashMap<String, (String, Duration)>,
}

impl Game {
    pub fn new(admin: String) -> Self {
        Game {
            admin,
            playing: false,
            word: String::new(),
            player_guesses: HashMap::new(),
        }
    }

    pub fn start_game(&mut self, admin: String) {
        if admin == self.admin {
            self.playing = true;
        }
    }

    pub fn add_guess(&mut self, player: String, guess: (String, Duration)) {
        self.player_guesses.insert(player, guess);
    }
}
