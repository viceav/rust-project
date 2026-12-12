use std::io;

use crossterm::event::{Event::Key, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures_util::{StreamExt, future::FutureExt};
use ratatui::{Frame, Terminal, backend::Backend};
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
                key_action = App::handle_events(&mut event_stream) => key_action,
                incoming_action = self.handle_incoming_events() => incoming_action,
            };

            if action.is_some() {
                self.update(action.unwrap()).await;
            }
        }
    }

    async fn handle_incoming_events(&mut self) -> Option<GameAction> {
        match self.rx.recv().await {
            Some(event) => {
                let action = match event {
                    IncomingEvent::UpcomingGame(previous_game_info) => {
                        GameAction::UpcomingGame(previous_game_info)
                    }
                    IncomingEvent::NewGame(len) => GameAction::NewGame(len),
                    IncomingEvent::ChangeLanguage(lang) => GameAction::ChangeLanguage(lang),
                    IncomingEvent::AnswerResult(is_correct) => GameAction::AnswerResult(is_correct),
                };
                Some(action)
            }
            None => None,
        }
    }

    async fn handle_events(event_stream: &mut EventStream) -> Option<GameAction> {
        match event_stream.next().fuse().await {
            Some(Ok(event)) => match event {
                Key(key) if key.kind == KeyEventKind::Press => App::handle_key_events(key),
                _ => None,
            },
            _ => None,
        }
    }

    fn handle_key_events(key: KeyEvent) -> Option<GameAction> {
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

    fn render(&self, frame: &mut Frame) {}
}
