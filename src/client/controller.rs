use crate::client::{
    client::Client,
    tui::{App, IncomingEvent, OutgoingEvent},
};

struct Controller {}

impl Controller {
    async fn run(admin: String) {
        let (tui_tx, tui_rx) = tokio::sync::mpsc::channel::<IncomingEvent>(32);
        let (client_tx, client_rx) = tokio::sync::mpsc::channel::<OutgoingEvent>(32);

        let tui = App::new(client_tx, tui_rx);
        let client = Client::new(tui_tx, client_rx, admin);

        // setup client in the background
    }
}
