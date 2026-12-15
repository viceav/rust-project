use crossterm::event::{KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::Paragraph,
};

enum CurrentScreen {
    NoGame,
    Game,
    UpComingGame {
        previous_word: String,
        previous_winner: String,
    },
}

enum GameAction {
    NewGame(usize),
    UpComingGame((String, String)),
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
    UpComingGame((String, String)),
}

pub struct Game {
    guess: String,
    guess_len: usize,
    guessing: bool,
    right_guess: Option<bool>,
    current_screen: CurrentScreen,
}

impl Game {
    pub fn new() -> Self {
        Game {
            guess: String::new(),
            guess_len: 0,
            guessing: false,
            right_guess: None,
            current_screen: CurrentScreen::NoGame,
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
            GameResponse::UpComingGame(previous_info) => {
                self.update(GameAction::UpComingGame(previous_info))
            }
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
                if self.guessing && self.right_guess != Some(true) {
                    if self.guess.chars().count() < self.guess_len {
                        self.guess.push(c);
                    }
                }
            }
            GameAction::DeleteChar => {
                if self.guessing && self.right_guess != Some(true) {
                    self.guess.pop();
                }
            }
            GameAction::Correct => {
                self.right_guess = Some(true);
                self.guessing = false;
            }
            GameAction::Wrong => {
                self.guess.clear();
                self.right_guess = Some(false);
            }
            GameAction::NewGame(guess_len) => {
                self.guess.clear();
                self.guess_len = guess_len;
                self.right_guess = None;
                self.guessing = true;
            }
            GameAction::UpComingGame(previous_info) => {
                self.current_screen = CurrentScreen::UpComingGame {
                    previous_word: previous_info.0,
                    previous_winner: previous_info.1,
                };
            }
        }
    }

    pub fn render(&self, frame: &mut Frame, area: Rect) {
        // `area` is the inside of the app's border: body + one line of key hints.
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);

        // ── Body ───────────────────────────────────────────────────────────
        // `guess_len == 0` means no `NewGame` has arrived yet.
        let lines: Vec<Line> = if self.guess_len == 0 {
            vec![
                Line::from("Waiting for the next round…").bold(),
                Line::from(""),
                Line::from("The game starts as soon as the server sends a word").dark_gray(),
            ]
        } else {
            // Spaced letter slots padded with `_` (e.g. "hel", len 5 -> "H E L _ _").
            // Counts chars, not bytes, so accented letters take a single slot.
            let mut letters: Vec<String> = self
                .guess
                .chars()
                .map(|c| c.to_uppercase().to_string())
                .collect();
            letters.resize(self.guess_len, "_".to_string());

            let (status, word_style) = match self.right_guess {
                None => (
                    Line::from("Listen and type the word").dark_gray(),
                    Style::new().bold(),
                ),
                Some(true) => (
                    Line::from("✓ Correct!").green().bold(),
                    Style::new().bold().green(),
                ),
                Some(false) => (
                    Line::from("✗ Wrong answer, try again").red().bold(),
                    Style::new().bold(),
                ),
            };

            vec![
                Line::from(format!("Guess the word ({} letters)", self.guess_len)).bold(),
                Line::from(""),
                Line::styled(letters.join(" "), word_style),
                Line::from(format!("{}/{}", self.guess.chars().count(), self.guess_len))
                    .dark_gray(),
                Line::from(""),
                status,
            ]
        };

        // Vertically center the body content.
        let content = body.centered_vertically(Constraint::Length(lines.len() as u16));
        frame.render_widget(Paragraph::new(lines).centered(), content);

        // ── Footer: key hints, only while there is something to type ──────
        if self.guess_len > 0 && self.right_guess != Some(true) {
            let hints = Line::from(vec![
                Span::from(" Enter ").reversed(),
                Span::from(" submit  "),
                Span::from(" Backspace ").reversed(),
                Span::from(" delete  "),
                Span::from(" Alt+R ").reversed(),
                Span::from(" replay audio"),
            ])
            .centered();
            frame.render_widget(hints, footer);
        }
    }
}
