use std::io;

use crossterm::event::{
    Event::{self, Key},
    EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers,
};
use futures_util::{StreamExt, future::FutureExt};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Alignment, Constraint, Layout},
    style::{Color, Modifier, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph, Wrap},
};
use tokio::sync::mpsc::{Receiver, Sender, error::SendError};

enum CurrentScreen {
    NoGame,
    UpComingGame,
    NewGame,
}

pub enum IncomingEvent {
    UpcomingGame((String, String)),
    NewGame(usize),
    ChangeLanguage(String),
    AnswerResult(bool),
}

pub enum OutgoingEvent {
    SubmitAnswer(String),
    RequestAudioPlayback,
}

enum GameAction {
    UpcomingGame((String, String)),
    NewGame(usize),
    ChangeLanguage(String),
    AnswerResult(bool),
    SubmitAnswer,
    RequestAudioPlayback,
    InsertChar(char),
    DeleteChar,
}

pub struct App {
    guess: String,
    guessing: bool,
    right_guess: Option<bool>,
    previous_winner: String,
    len: usize,
    lang: String,
    current_screen: CurrentScreen,
    rx: Receiver<IncomingEvent>,
    tx: Sender<OutgoingEvent>,
    err: Option<SendError<OutgoingEvent>>,
}

impl App {
    pub fn new(tx: Sender<OutgoingEvent>, rx: Receiver<IncomingEvent>) -> Self {
        App {
            guess: String::new(),
            guessing: false,
            right_guess: None,
            previous_winner: String::new(),
            len: 0,
            lang: String::new(),
            current_screen: CurrentScreen::NoGame,
            rx: rx,
            tx: tx,
            err: None,
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<bool>
    where
        io::Error: From<B::Error>,
    {
        let mut event_stream = EventStream::new();

        loop {
            terminal.draw(|f| self.render(f))?;

            let action = tokio::select! {
                tui_event = event_stream.next().fuse() => {
                    if let Some(Ok(event)) = tui_event {
                        self.handle_events(event).await
                    } else {
                        None
                    }
                }
                controller_event = self.rx.recv() => {
                    if let Some(event) = controller_event {
                        Some(self.handle_controller_events(event).await)
                    } else {
                        None
                    }
                },
            };

            if action.is_some() {
                self.update(action.unwrap()).await;
            }
        }
    }

    async fn handle_controller_events(&self, event: IncomingEvent) -> GameAction {
        match event {
            IncomingEvent::UpcomingGame(previous_game_info) => {
                GameAction::UpcomingGame(previous_game_info)
            }
            IncomingEvent::NewGame(len) => GameAction::NewGame(len),
            IncomingEvent::ChangeLanguage(lang) => GameAction::ChangeLanguage(lang),
            IncomingEvent::AnswerResult(is_correct) => GameAction::AnswerResult(is_correct),
        }
    }

    async fn handle_events(&self, event: Event) -> Option<GameAction> {
        match event {
            Key(key) if key.kind == KeyEventKind::Press => self.handle_key_events(key),
            _ => None,
        }
    }

    fn handle_key_events(&self, key: KeyEvent) -> Option<GameAction> {
        match key.code {
            KeyCode::Char(c) => {
                if key.modifiers == KeyModifiers::ALT && c == 'r' {
                    return Some(GameAction::RequestAudioPlayback);
                }
                Some(GameAction::InsertChar(c))
            }
            KeyCode::Backspace => Some(GameAction::DeleteChar),
            KeyCode::Enter => Some(GameAction::SubmitAnswer),

            _ => None,
        }
    }

    async fn update(&mut self, action: GameAction) {
        match action {
            GameAction::UpcomingGame(previous_winner) => {
                let (previous_winner, previous_word) = previous_winner;
                self.guessing = false;
                self.guess = previous_word;
                self.previous_winner = previous_winner;
                self.current_screen = CurrentScreen::UpComingGame;
            }
            GameAction::NewGame(len) => {
                self.guessing = true;
                self.len = len;
                self.guess.clear();
                self.current_screen = CurrentScreen::NewGame;
            }
            GameAction::ChangeLanguage(lang) => {
                self.lang = lang;
            }
            GameAction::AnswerResult(correct) => {
                if !correct {
                    self.guessing = true;
                }
                self.right_guess = Some(correct);
            }
            GameAction::SubmitAnswer => {
                match self
                    .tx
                    .send(OutgoingEvent::SubmitAnswer(self.guess.clone()))
                    .await
                {
                    Ok(_) => {
                        self.guessing = false;
                        self.guess.clear();
                        self.err = None;
                    }
                    Err(e) => self.err = Some(e),
                }
            }
            GameAction::RequestAudioPlayback => {
                match self.tx.send(OutgoingEvent::RequestAudioPlayback).await {
                    Ok(_) => self.err = None,
                    Err(e) => self.err = Some(e),
                }
            }
            GameAction::InsertChar(char) => {
                if self.guessing && self.guess.len() < self.len {
                    self.guess.push(char);
                }
            }
            GameAction::DeleteChar => {
                if self.guessing && !self.guess.is_empty() {
                    self.guess.pop();
                }
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        // Turns a word into spaced letter slots, padding with `_` up to `len`
        // (e.g. "hel" with len 5 -> "H E L _ _"). Counts chars, not bytes, so
        // accented letters (á, ñ, ...) take a single slot.
        let slots = |word: &str, len: usize| -> Line<'static> {
            let mut letters: Vec<String> =
                word.chars().map(|c| c.to_uppercase().to_string()).collect();
            while letters.len() < len {
                letters.push("_".to_string());
            }
            Line::from(letters.join(" "))
                .alignment(Alignment::Center)
                .style(Style::default().add_modifier(Modifier::BOLD))
        };

        // ── Frame: outer block + body + footer ─────────────────────────────
        let lang = if self.lang.is_empty() {
            "—".to_string()
        } else {
            self.lang.to_uppercase()
        };
        let outer = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(Line::from(" Spelling game ").bold().centered())
            .title_bottom(Line::from(format!(" lang: {lang} ")).right_aligned());

        let inner = outer.inner(frame.area());
        frame.render_widget(outer, frame.area());

        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(2)]).areas(inner);

        // ── Body: depends on the current screen ────────────────────────────
        let lines: Vec<Line> = match self.current_screen {
            CurrentScreen::NoGame => vec![
                Line::from("No game in progress").bold().centered(),
                Line::from(""),
                Line::from("Waiting for the server to start a new round…")
                    .dark_gray()
                    .centered(),
            ],
            CurrentScreen::UpComingGame => {
                // `guess` holds the previous round's word on this screen.
                let len = self.guess.chars().count();
                let winner = if self.previous_winner.is_empty() {
                    Span::from("nobody").dark_gray().italic()
                } else {
                    Span::from(self.previous_winner.clone()).yellow().bold()
                };
                vec![
                    Line::from("Round over!").bold().centered(),
                    Line::from(""),
                    Line::from(vec![Span::from("Winner: "), winner]).centered(),
                    Line::from(""),
                    Line::from("The word was").dark_gray().centered(),
                    slots(&self.guess, len).green(),
                    Line::from(""),
                    Line::from("Next round starting soon…")
                        .dark_gray()
                        .centered(),
                ]
            }
            CurrentScreen::NewGame => {
                let typed = self.guess.chars().count();

                // `right_guess` is only meaningful relative to `guessing`:
                //  - guessing + Some(false) -> last submission was wrong, retry
                //  - not guessing + Some(true) -> won
                //  - not guessing otherwise -> waiting for the server's verdict
                let status = match (self.guessing, self.right_guess) {
                    (true, Some(false)) => Line::from("✗ Wrong answer, try again").red().bold(),
                    (true, _) => Line::from("Listen and type the word").dark_gray(),
                    (false, Some(true)) => Line::from("✓ Correct!").green().bold(),
                    (false, _) => Line::from("Checking answer…").yellow(),
                };

                let word_style = match (self.guessing, self.right_guess) {
                    (false, Some(true)) => Style::default().fg(Color::Green),
                    _ => Style::default(),
                };

                vec![
                    Line::from(format!("Guess the word ({} letters)", self.len))
                        .bold()
                        .centered(),
                    Line::from(""),
                    slots(&self.guess, self.len).patch_style(word_style),
                    Line::from(format!("{typed}/{}", self.len))
                        .dark_gray()
                        .centered(),
                    Line::from(""),
                    status.centered(),
                ]
            }
        };

        // Vertically center the body content.
        let body_height = lines.len() as u16;
        let [_, content, _] = Layout::vertical([
            Constraint::Fill(1),
            Constraint::Length(body_height),
            Constraint::Fill(1),
        ])
        .areas(body);
        frame.render_widget(
            Paragraph::new(lines)
                .alignment(Alignment::Center)
                .wrap(Wrap { trim: true }),
            content,
        );

        // ── Footer: key hints + last send error, if any ───────────────────
        let hints = match self.current_screen {
            CurrentScreen::NewGame => Line::from(vec![
                Span::from(" Enter ").reversed(),
                Span::from(" submit  "),
                Span::from(" Backspace ").reversed(),
                Span::from(" delete  "),
                Span::from(" Alt+R ").reversed(),
                Span::from(" replay audio"),
            ]),
            _ => Line::from(""),
        }
        .centered();

        let error = match &self.err {
            Some(e) => Line::from(format!("Connection error: {e}"))
                .red()
                .centered(),
            None => Line::from(""),
        };

        frame.render_widget(Paragraph::new(vec![error, hints]), footer);
    }
}
