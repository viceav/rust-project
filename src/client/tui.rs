use std::io;

use crossterm::event::{Event::Key, EventStream, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use futures_util::{StreamExt, future::FutureExt};
use ratatui::{Frame, Terminal, backend::Backend};
use tokio::sync::mpsc::{Receiver, Sender};

enum CurrentScreen {
    NoGame,
    UpComingGame,
    NewGame,
}

pub enum IncomingEvent {
    UpcomingGame(String),
    NewGame(usize),
    ChangeLanguage(String),
    AnswerResult(bool),
}

pub enum OutgoingEvent {
    SubmitAnswer(String),
    RequestAudioPlayback,
}

enum GameAction {
    UpcomingGame(String),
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
    last_guess: Option<bool>,
    previous_winner: Option<String>,
    len: usize,
    lang: String,
    current_screen: CurrentScreen,
    rx: Receiver<IncomingEvent>,
    tx: Sender<OutgoingEvent>,
}

impl App {
    pub fn new(tx: Sender<OutgoingEvent>, rx: Receiver<IncomingEvent>) -> Self {
        App {
            guess: String::new(),
            guessing: false,
            last_guess: None,
            previous_winner: None,
            len: 0,
            lang: String::new(),
            current_screen: CurrentScreen::NoGame,
            rx: rx,
            tx: tx,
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
                // self.update()
            }
        }
    }

    async fn handle_incoming_events(&mut self) -> Option<GameAction> {
        match self.rx.recv().await {
            Some(event) => {
                let action = match event {
                    IncomingEvent::UpcomingGame(previous_winner) => {
                        GameAction::UpcomingGame(previous_winner)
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

    fn update(&mut self, action: GameAction) {
        match action {
            GameAction::UpcomingGame(previous_winner) => todo!(),
            GameAction::NewGame(len) => todo!(),
            GameAction::ChangeLanguage(lang) => todo!(),
            GameAction::AnswerResult(correct) => todo!(),
            GameAction::SubmitAnswer => todo!(),
            GameAction::RequestAudioPlayback => todo!(),
            GameAction::InsertChar(char) => todo!(),
            GameAction::DeleteChar => todo!(),
        }
    }

    fn render(&self, frame: &mut Frame) {}
}
