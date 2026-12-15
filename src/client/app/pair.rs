use crossterm::event::KeyEvent;
use ratatui::Frame;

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

pub struct Pair {
    code: String,
    paired: Option<bool>,
}

impl Pair {
    pub fn new() -> Self {
        Pair {
            code: String::new(),
            paired: None,
        }
    }

    pub fn handle_client_event(&mut self, client_event: PairResponse) {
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

    pub fn handle_key_event(&mut self, key_event: KeyEvent) -> Option<PairRequest> {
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

    pub fn update(&mut self, pair_action: PairAction) {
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

    pub fn render(&self, frame: &mut Frame) {}
}
