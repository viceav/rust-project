use std::io;

use crossterm::event::{
    Event::{self},
    EventStream, KeyEvent,
};
use futures_util::{StreamExt, future::FutureExt};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    style::Stylize,
    text::Line,
    widgets::{Block, BorderType},
};
use tokio::sync::mpsc::{Receiver, Sender, error::SendError};

use crate::client::app::{
    game::{Game, GameRequest, GameResponse},
    pair::{Pair, PairRequest, PairResponse},
};

enum CurrentScreen {
    Pair,
    Game,
    Admin,
}

pub enum AppResponse {
    Game(GameResponse),
    Pair(PairResponse),
}

pub enum AppRequest {
    Game(GameRequest),
    Pair(PairRequest),
    StartGame(String),
}

enum AppAction {
    ChangeScreen(CurrentScreen),
    StartGame,
}

pub struct App {
    game: Game,
    pair: Pair,
    admin: Option<(String, String)>,
    current_screen: CurrentScreen,
    rx: Receiver<AppResponse>,
    tx: Sender<AppRequest>,
}

impl App {
    pub fn new(
        tx: Sender<AppRequest>,
        rx: Receiver<AppResponse>,
        admin: Option<(String, String)>,
    ) -> Self {
        let code: String;
        let admin_bool: bool;

        if let Some(admin) = admin.clone() {
            code = admin.0;
            admin_bool = true;
        } else {
            code = String::new();
            admin_bool = false;
        }

        let game = Game::new();
        let pair = Pair::new(code, admin_bool);

        App {
            game,
            pair,
            admin: admin,
            current_screen: CurrentScreen::Pair,
            rx,
            tx,
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<bool>
    where
        io::Error: From<B::Error>,
    {
        let mut event_stream = EventStream::new();

        loop {
            terminal.draw(|f| self.render(f))?;

            tokio::select! {
                Some(Ok(tui_event)) = event_stream.next().fuse() => {
                    if let Event::Key(key_event) = tui_event {
                        if let Some(app_request) = self.handle_key_event(key_event) {
                            self.handle_app_request(app_request).await;
                        }
                    }
                },
                Some(controller_event) = self.rx.recv() =>  self.handle_client_event(controller_event),
            };
        }
    }

    fn handle_client_event(&mut self, event: AppResponse) {
        match event {
            AppResponse::Game(game_response) => self.game.handle_client_event(game_response),
            AppResponse::Pair(pair_response) => self.pair.handle_client_event(pair_response),
        }
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> Option<AppRequest> {
        let app_request = match self.current_screen {
            CurrentScreen::Game => {
                if let Some(request) = self.game.handle_key_event(key) {
                    return Some(AppRequest::Game(request));
                }
                None
            }
            CurrentScreen::Pair => {
                if let Some(request) = self.pair.handle_key_event(key) {
                    return Some(AppRequest::Pair(request));
                }
                None
            }
            CurrentScreen::Admin => match key.code {
                crossterm::event::KeyCode::Enter => self.update(AppAction::StartGame),
                _ => None,
            },
        };
        app_request
    }

    async fn handle_app_request(&mut self, request: AppRequest) {
        match request {
            AppRequest::Pair(pair_request) => match pair_request {
                PairRequest::Done => {
                    if self.admin.is_some() {
                        self.update(AppAction::ChangeScreen(CurrentScreen::Admin));
                    } else {
                        self.update(AppAction::ChangeScreen(CurrentScreen::Game));
                    }
                }
                _ => {
                    let _ = self.tx.send(AppRequest::Pair(pair_request)).await;
                }
            },
            _ => {
                let _ = self.tx.send(request).await;
            }
        }
    }

    fn update(&mut self, app_action: AppAction) -> Option<AppRequest> {
        match app_action {
            AppAction::ChangeScreen(current_screen) => {
                self.current_screen = current_screen;
                None
            }
            AppAction::StartGame => {
                self.update(AppAction::ChangeScreen(CurrentScreen::Game));
                Some(AppRequest::StartGame(self.admin.clone().unwrap().1))
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        // Shared chrome: one rounded border whose title names the current screen.
        let title = match self.current_screen {
            CurrentScreen::Pair => " Spelling game · pairing ",
            CurrentScreen::Game => " Spelling game ",
        };
        let outer = Block::bordered()
            .border_type(BorderType::Rounded)
            .title(Line::from(title).bold().centered());
        let inner = outer.inner(frame.area());
        frame.render_widget(outer, frame.area());

        // Each component draws its own content (and key hints) inside the border.
        match self.current_screen {
            CurrentScreen::Pair => self.pair.render(frame, inner),
            CurrentScreen::Game => self.game.render(frame, inner),
        }
    }
}
