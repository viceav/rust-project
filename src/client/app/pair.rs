use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

enum Field {
    Code,
    Player,
}

enum PairAction {
    InsertChar(char),
    DeleteChar,
    Enter,
    Done,
    Retry,
}

pub enum PairRequest {
    Code((String, String)),
    Done,
}

pub enum PairResponse {
    Paired(bool),
}

pub(crate) struct Pair {
    code: String,
    player: String,
    field: Field,
    admin: bool,
    paired: Option<bool>,
}

impl Pair {
    pub(crate) fn new(code: String, admin: bool) -> Self {
        let field: Field;
        if !code.is_empty() {
            field = Field::Player;
        } else {
            field = Field::Code;
        }

        Pair {
            code,
            player: String::new(),
            field,
            admin,
            paired: None,
        }
    }

    pub(crate) fn handle_client_event(
        &mut self,
        client_event: PairResponse,
    ) -> Option<PairRequest> {
        match client_event {
            PairResponse::Paired(done) => {
                if done {
                    Some(self.update(PairAction::Done).unwrap())
                } else {
                    self.update(PairAction::Retry);
                    None
                }
            }
        }
    }

    pub(crate) fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<PairRequest> {
        match key_event.code {
            crossterm::event::KeyCode::Char(c) => self.update(PairAction::InsertChar(c)),
            crossterm::event::KeyCode::Backspace => self.update(PairAction::DeleteChar),
            crossterm::event::KeyCode::Enter => self.update(PairAction::Enter),
            _ => None,
        }
    }

    pub(crate) fn update(&mut self, pair_action: PairAction) -> Option<PairRequest> {
        match pair_action {
            PairAction::InsertChar(c) => {
                match self.field {
                    Field::Code => {
                        if self.code.chars().count() < 6 {
                            self.code.push(c)
                        }
                    }
                    Field::Player => {
                        if self.player.chars().count() < 6 {
                            self.player.push(c)
                        }
                    }
                }
                None
            }
            PairAction::DeleteChar => {
                match self.field {
                    Field::Code => {
                        self.code.pop();
                    }
                    Field::Player => {
                        if self.player.is_empty() && !self.admin {
                            self.field = Field::Code;
                        } else {
                            self.player.pop();
                        }
                    }
                };
                None
            }
            PairAction::Done => {
                self.paired = Some(true);
                Some(PairRequest::Done)
            }
            PairAction::Retry => {
                self.code.clear();
                self.paired = Some(false);
                self.field = Field::Code;
                None
            }
            PairAction::Enter => match self.field {
                Field::Code => {
                    self.field = Field::Player;
                    None
                }
                Field::Player => Some(PairRequest::Code((self.code.clone(), self.player.clone()))),
            },
        }
    }

    pub(crate) fn render(&self, frame: &mut Frame, area: Rect) {
        // `area` is the inside of the app's border: body + one line of key hints.
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);

        // ── Body: title, input box(es) and status, centered as a block ─────
        // The admin already has the code, so its row collapses to zero height
        // and only the player name box is shown.
        let code_height = if self.admin { 0 } else { 3 };
        let [title_area, _, code_area, player_area, _, status_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(code_height),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(body.centered_vertically(Constraint::Length(7 + code_height)));

        let heading = if self.admin {
            "Host a game"
        } else {
            "Join a game"
        };
        frame.render_widget(Line::from(heading).bold().centered(), title_area);

        // Both boxes share a width: they grow with the longest value, at least 24 columns.
        let code = Line::from(self.code.as_str());
        let player = Line::from(self.player.as_str());
        let code_width = if self.admin { 0 } else { code.width() };
        let box_width = code_width.max(player.width()).max(20) as u16 + 4;

        let paired = self.paired == Some(true);
        let code_focused = !paired && matches!(self.field, Field::Code);
        let player_focused = !paired && matches!(self.field, Field::Player);

        // Draws one labeled input box; the focused one gets a highlighted border
        // and the terminal cursor at the end of its text.
        let mut input_box = |label: &str, value: Line, focused: bool, area: Rect| {
            let area = area.centered_horizontally(Constraint::Length(box_width));
            let mut block = Block::bordered()
                .border_type(BorderType::Rounded)
                .title(format!(" {label} "));
            block = if focused {
                block.cyan()
            } else {
                block.dark_gray()
            };
            let inner = block.inner(area);
            let width = value.width() as u16;
            let value = if paired {
                value.green().bold()
            } else {
                value.white()
            };
            frame.render_widget(Paragraph::new(value).block(block), area);

            if focused {
                let x = (inner.x + width).min(inner.right().saturating_sub(1));
                frame.set_cursor_position(Position::new(x, inner.y));
            }
        };
        if !self.admin {
            input_box("Pairing code", code, code_focused, code_area);
        }
        input_box("Player name", player, player_focused, player_area);

        let status = match (self.paired, &self.field) {
            (Some(true), _) => Line::from("✓ Paired! Waiting for the game to start…")
                .green()
                .bold(),
            (Some(false), _) if self.admin => Line::from("✗ Couldn't pair, try again").red().bold(),
            (Some(false), _) => Line::from("✗ Invalid code, try again").red().bold(),
            (None, Field::Code) => Line::from("Type the code shown by the server").dark_gray(),
            (None, Field::Player) => {
                Line::from("Choose the name other players will see").dark_gray()
            }
        };
        frame.render_widget(status.centered(), status_area);

        // ── Footer: key hints for the focused field ────────────────────────
        let enter_hint = match self.field {
            Field::Code => " next  ",
            Field::Player => " join  ",
        };
        if !paired {
            let hints = Line::from(vec![
                Span::from(" Enter ").reversed(),
                Span::from(enter_hint),
                Span::from(" Backspace ").reversed(),
                Span::from(" delete"),
            ]);
            frame.render_widget(hints.centered(), footer);
        }
    }
}
