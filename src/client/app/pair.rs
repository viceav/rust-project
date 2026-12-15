use crossterm::event::KeyEvent;
use ratatui::Frame;

pub enum PairAction {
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

struct Pair {
    code: String,
    paired: Option<bool>,
}

impl Pair {
    fn new() -> Self {
        Pair {
            code: String::new(),
            paired: None,
        }
    }

    fn handle_client_event(&mut self, client_event: PairResponse) {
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

    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            crossterm::event::KeyCode::Char(c) => {
                self.update(PairAction::InsertChar(c));
            }
            crossterm::event::KeyCode::Backspace => {
                self.update(PairAction::DeleteChar);
            }
            crossterm::event::KeyCode::Enter => todo!(),
            _ => {}
        }
    }

    fn update(&mut self, pair_action: PairAction) {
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

    fn render(&self, frame: &mut Frame) {}
}
