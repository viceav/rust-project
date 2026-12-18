use crossterm::{
    event::DisableMouseCapture,
    execute,
    terminal::{Clear, ClearType, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::backend::CrosstermBackend;

use crate::client::{
    app::app::{App, AppRequest, AppResponse},
    client::Client,
};

pub struct Controller {}

impl Controller {
    pub async fn run(admin: Option<(String, String)>) -> Result<(), Box<dyn std::error::Error>> {
        let (tui_tx, tui_rx) = tokio::sync::mpsc::channel::<AppResponse>(32);
        let (client_tx, client_rx) = tokio::sync::mpsc::channel::<AppRequest>(32);

        tokio::task::spawn(async move {
            let mut client = Client::new(tui_tx, client_rx).expect("Failed to create client");
            let _ = client.run().await;
        });

        enable_raw_mode()?;
        let backend = CrosstermBackend::new(std::io::stdout());
        let mut terminal = ratatui::Terminal::new(backend)?;

        execute!(terminal.backend_mut(), Clear(ClearType::All))?;
        let mut tui = App::new(client_tx, tui_rx, admin);
        let _ = tui.run(&mut terminal).await;

        disable_raw_mode()?;
        execute!(
            terminal.backend_mut(),
            LeaveAlternateScreen,
            DisableMouseCapture
        )?;
        terminal.show_cursor()?;

        Ok(())
    }
}
