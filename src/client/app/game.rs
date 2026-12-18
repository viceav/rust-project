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
    SubmitAnswer(String),
    RequestAudioPlayback,
}

pub enum GameResponse {
    AnswerResult(bool),
    NewGame(usize),
    UpComingGame((String, String)),
}

pub(crate) struct Game {
    guess: String,
    guess_len: usize,
    guessing: bool,
    right_guess: Option<bool>,
    current_screen: CurrentScreen,
}

impl Game {
    pub(crate) fn new() -> Self {
        Game {
            guess: String::new(),
            guess_len: 0,
            guessing: false,
            right_guess: None,
            current_screen: CurrentScreen::NoGame,
        }
    }

    pub(crate) fn handle_client_event(&mut self, client_event: GameResponse) {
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

    pub(crate) fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<GameRequest> {
        match key_event.code {
            crossterm::event::KeyCode::Char(c) => {
                if key_event.modifiers == KeyModifiers::ALT && c == 'r' {
                    return Some(GameRequest::RequestAudioPlayback);
                }
                self.update(GameAction::InsertChar(c));
                None
            }
            crossterm::event::KeyCode::Backspace => {
                self.update(GameAction::DeleteChar);
                None
            }
            crossterm::event::KeyCode::Enter => {
                return Some(GameRequest::SubmitAnswer(self.guess.clone()));
            }
            _ => None,
        }
    }

    pub(crate) fn update(&mut self, game_action: GameAction) {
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
                self.current_screen = CurrentScreen::Game;
            }
            GameAction::UpComingGame(previous_info) => {
                self.current_screen = CurrentScreen::UpComingGame {
                    previous_word: previous_info.0,
                    previous_winner: previous_info.1,
                };
            }
        }
    }

    pub(crate) fn render(&self, frame: &mut Frame, area: Rect) {
        // `area` is the inside of the app's border: body + one line of key hints.
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);

        // Spaced letter slots padded with `_` (e.g. "hel", len 5 -> "H E L _ _").
        // Counts chars, not bytes, so accented letters take a single slot.
        let slots = |word: &str, len: usize, style: Style| -> Line<'static> {
            let mut letters: Vec<String> =
                word.chars().map(|c| c.to_uppercase().to_string()).collect();
            letters.resize(len.max(letters.len()), "_".to_string());
            Line::styled(letters.join(" "), style)
        };

        // ── Body: depends on the current screen ────────────────────────────
        let lines: Vec<Line> = match &self.current_screen {
            CurrentScreen::NoGame => vec![
                Line::from("No game in progress").bold(),
                Line::from(""),
                Line::from("Waiting for the server to start a new round…").dark_gray(),
            ],
            CurrentScreen::UpComingGame {
                previous_word,
                previous_winner,
            } => {
                let winner = if previous_winner.is_empty() {
                    Span::from("nobody").dark_gray().italic()
                } else {
                    Span::from(previous_winner.clone()).yellow().bold()
                };
                vec![
                    Line::from("Round over!").bold(),
                    Line::from(""),
                    Line::from(vec![Span::from("Winner: "), winner]),
                    Line::from(""),
                    Line::from("The word was").dark_gray(),
                    slots(previous_word, 0, Style::new().bold().green()),
                    Line::from(""),
                    Line::from("Next round starting soon…").dark_gray(),
                ]
            }
            CurrentScreen::Game => {
                // `right_guess` is read together with `guessing`:
                //  - guessing + Some(false) -> last answer was wrong, retry
                //  - not guessing + Some(true) -> won
                //  - not guessing otherwise -> answer sent, waiting for the verdict
                let (status, word_style) = match (self.guessing, self.right_guess) {
                    (true, Some(false)) => (
                        Line::from("✗ Wrong answer, try again").red().bold(),
                        Style::new().bold(),
                    ),
                    (true, _) => (
                        Line::from("Listen and type the word").dark_gray(),
                        Style::new().bold(),
                    ),
                    (false, Some(true)) => (
                        Line::from("✓ Correct!").green().bold(),
                        Style::new().bold().green(),
                    ),
                    (false, _) => (Line::from("Checking answer…").yellow(), Style::new().bold()),
                };

                vec![
                    Line::from(format!("Guess the word ({} letters)", self.guess_len)).bold(),
                    Line::from(""),
                    slots(&self.guess, self.guess_len, word_style),
                    Line::from(format!("{}/{}", self.guess.chars().count(), self.guess_len))
                        .dark_gray(),
                    Line::from(""),
                    status,
                ]
            }
        };

        // Vertically center the body content.
        let content = body.centered_vertically(Constraint::Length(lines.len() as u16));
        frame.render_widget(Paragraph::new(lines).centered(), content);

        // ── Footer: key hints, only while the player can type ──────────────
        if matches!(self.current_screen, CurrentScreen::Game) && self.guessing {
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
