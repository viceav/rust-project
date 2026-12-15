use crossterm::event::KeyEvent;
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Position, Rect},
    style::Stylize,
    text::{Line, Span},
    widgets::{Block, BorderType, Paragraph},
};

enum PairAction {
    InsertChar(char),
    DeleteChar,
    Done,
    Retry,
}

pub enum PairRequest {
    Code(String),
    Done,
}

pub enum PairResponse {
    Paired(bool),
}

pub(crate) struct Pair {
    code: String,
    paired: Option<bool>,
}

impl Pair {
    pub(crate) fn new() -> Self {
        Pair {
            code: String::new(),
            paired: None,
        }
    }

    pub(crate) fn handle_client_event(&mut self, client_event: PairResponse) {
        match client_event {
            PairResponse::Paired(done) => {
                if done {
                    self.update(PairAction::Done);
                } else {
                    self.update(PairAction::Retry);
                }
            }
        }
    }

    pub(crate) fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<PairRequest> {
        match key_event.code {
            crossterm::event::KeyCode::Char(c) => {
                self.update(PairAction::InsertChar(c));
                None
            }
            crossterm::event::KeyCode::Backspace => {
                self.update(PairAction::DeleteChar);
                None
            }
            crossterm::event::KeyCode::Enter => todo!(),
            _ => None,
        }
    }

    pub(crate) fn update(&mut self, pair_action: PairAction) {
        match pair_action {
            PairAction::InsertChar(c) => {
                self.code.push(c);
            }
            PairAction::DeleteChar => {
                self.code.pop();
            }
            PairAction::Done => {
                self.paired = Some(true);
            }
            PairAction::Retry => {
                self.code.clear();
                self.paired = Some(false);
            }
        }
    }

    pub(crate) fn render(&self, frame: &mut Frame, area: Rect) {
        // `area` is the inside of the app's border: body + one line of key hints.
        let [body, footer] =
            Layout::vertical([Constraint::Min(0), Constraint::Length(1)]).areas(area);

        // ── Body: title, input box and status, centered as a block ─────────
        let [title_area, _, input_area, _, status_area] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Length(1),
            Constraint::Length(3),
            Constraint::Length(1),
            Constraint::Length(1),
        ])
        .areas(body.centered_vertically(Constraint::Length(7)));

        frame.render_widget(
            Line::from("Enter the pairing code").bold().centered(),
            title_area,
        );

        // Input box: grows with the code, at least 24 columns wide.
        let code = Line::from(self.code.as_str());
        let code_width = code.width() as u16;
        let input_area =
            input_area.centered_horizontally(Constraint::Length(code_width.max(20) + 4));
        let input_block = Block::bordered().border_type(BorderType::Rounded);
        let input_inner = input_block.inner(input_area);
        let input = match self.paired {
            Some(true) => Paragraph::new(code.green().bold()),
            _ => Paragraph::new(code),
        };
        frame.render_widget(input.block(input_block), input_area);

        let status = match self.paired {
            None => Line::from("Type the code shown by the server").dark_gray(),
            Some(false) => Line::from("✗ Invalid code, try again").red().bold(),
            Some(true) => Line::from("✓ Paired! Press Enter to start").green().bold(),
        };
        frame.render_widget(status.centered(), status_area);

        // ── Cursor: at the end of the code while it can still be edited ────
        if self.paired != Some(true) {
            let x = (input_inner.x + code_width).min(input_inner.right().saturating_sub(1));
            frame.set_cursor_position(Position::new(x, input_inner.y));
        }

        // ── Footer: key hints ──────────────────────────────────────────────
        let hints = match self.paired {
            Some(true) => Line::from(vec![Span::from(" Enter ").reversed(), Span::from(" start")]),
            _ => Line::from(vec![
                Span::from(" Enter ").reversed(),
                Span::from(" submit  "),
                Span::from(" Backspace ").reversed(),
                Span::from(" delete"),
            ]),
        };
        frame.render_widget(hints.centered(), footer);
    }
}
