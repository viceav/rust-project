use std::io;

use crossterm::event::{
    Event::{self},
    EventStream, KeyEvent,
};
use futures_util::{StreamExt, future::FutureExt};
use ratatui::{
    Frame, Terminal,
    backend::Backend,
    layout::{Constraint, Layout},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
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
    Quit,
}

pub struct App {
    game: Game,
    pair: Pair,
    admin: Option<(String, String)>,
    current_screen: CurrentScreen,
    rx: Receiver<AppResponse>,
    tx: Sender<AppRequest>,
    quit: bool,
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
            quit: false,
        }
    }

    pub async fn run<B: Backend>(&mut self, terminal: &mut Terminal<B>) -> io::Result<bool>
    where
        io::Error: From<B::Error>,
    {
        let mut event_stream = EventStream::new();

        loop {
            if self.quit {
                break Ok(true);
            }

            terminal.draw(|f| self.render(f))?;

            tokio::select! {
                Some(Ok(tui_event)) = event_stream.next().fuse() => {
                    if let Event::Key(key_event) = tui_event {
                        if let Some(app_request) = self.handle_key_event(key_event) {
                            self.handle_app_request(app_request).await;
                        }
                    }
                },
                Some(controller_event) = self.rx.recv() =>  {
                    if let Some(app_request) = self.handle_client_event(controller_event) {
                            self.handle_app_request(app_request).await;
                    }
                },
            };
        }
    }

    fn handle_client_event(&mut self, event: AppResponse) -> Option<AppRequest> {
        match event {
            AppResponse::Game(game_response) => {
                self.game.handle_client_event(game_response);
                None
            }
            AppResponse::Pair(pair_response) => {
                if let Some(request) = self.pair.handle_client_event(pair_response) {
                    return Some(AppRequest::Pair(request));
                }
                None
            }
        }
    }

    fn handle_key_event(&mut self, key: KeyEvent) -> Option<AppRequest> {
        match key.code {
            crossterm::event::KeyCode::Esc => {
                self.update(AppAction::Quit);
            }
            _ => {}
        };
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
            AppAction::Quit => {
                self.quit = true;
                None
            }
        }
    }

    fn render(&self, frame: &mut Frame) {
        // Shared chrome: one rounded border whose title names the current screen.
        let title = match self.current_screen {
            CurrentScreen::Pair => " Spelling game · pairing ",
            CurrentScreen::Game => " Spelling game ",
            CurrentScreen::Admin => " Spelling game · admin ",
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
            CurrentScreen::Admin => {
                // The admin screen only exists to show the game code to share,
                // so it is drawn here rather than in its own component.
                let [body, footer] =
                    Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(inner);

                let [heading_area, _, hint_area, code_area] = Layout::vertical([
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(1),
                    Constraint::Length(3),
                ])
                .areas(body.centered_vertically(Constraint::Length(6)));

                frame.render_widget(
                    Line::from("Your game is ready").bold().centered(),
                    heading_area,
                );
                frame.render_widget(
                    Line::from("Share this code so players can join")
                        .dark_gray()
                        .centered(),
                    hint_area,
                );

                // The code in a highlighted box, wide enough for its text.
                let code = self.admin.as_ref().map_or("", |(code, _)| code.as_str());
                let code = Line::from(code).yellow().bold().centered();
                let code_area = code_area
                    .centered_horizontally(Constraint::Length(code.width().max(12) as u16 + 4));
                let code_block = Block::bordered()
                    .border_type(BorderType::Rounded)
                    .title(Line::from(" Game code ").centered())
                    .yellow();
                frame.render_widget(Paragraph::new(code).block(code_block), code_area);

                let hints = Line::from(vec![
                    Span::from(" Enter ").reversed(),
                    Span::from(" start game"),
                ]);
                frame.render_widget(hints.centered(), footer);
            }
        }
    }
}
