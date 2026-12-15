use crossterm::event::{KeyEvent, KeyModifiers};
use ratatui::Frame;

enum GameAction {
    NewGame(usize),
    InsertChar(char),
    DeleteChar,
    Correct,
    Wrong,
}

pub enum GameRequest {
    RequestAudioPlayback,
}

pub enum GameResponse {
    AnswerResult(bool),
    NewGame(usize),
}

pub struct Game {
    guess: String,
    guess_len: usize,
    right_guess: Option<bool>,
}

impl Game {
    pub fn new() -> Self {
        Game {
            guess: String::new(),
            guess_len: 0,
            right_guess: None,
        }
    }

    pub fn handle_client_event(&mut self, client_event: GameResponse) {
        match client_event {
            GameResponse::AnswerResult(correct) => {
                if correct {
                    self.update(GameAction::Correct);
                } else {
                    self.update(GameAction::Wrong);
                }
            }
            GameResponse::NewGame(guess_len) => self.update(GameAction::NewGame(guess_len)),
        }
    }

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<GameRequest> {
        match key_event.code {
            crossterm::event::KeyCode::Char(c) => {
                if key_event.modifiers == KeyModifiers::ALT && c == 'r' {
                    todo!()
                }
                self.update(GameAction::InsertChar(c));
                None
            }
            crossterm::event::KeyCode::Backspace => {
                self.update(GameAction::DeleteChar);
                None
            }
            crossterm::event::KeyCode::Enter => todo!(),
            _ => None,
        }
    }

    pub fn update(&mut self, game_action: GameAction) {
        match game_action {
            GameAction::InsertChar(c) => {
                if self.guess.chars().count() < self.guess_len {
                    self.guess.push(c);
                }
            }
            GameAction::DeleteChar => {
                self.guess.pop();
            }
            GameAction::Correct => {
                self.right_guess = Some(true);
            }
            GameAction::Wrong => {
                self.guess.clear();
                self.right_guess = Some(false);
            }
            GameAction::NewGame(guess_len) => {
                self.guess.clear();
                self.guess_len = guess_len;
                self.right_guess = None;
            }
        }
    }

    pub fn render(&self, frame: &mut Frame) {}
}
