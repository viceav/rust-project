use crate::client::{
    app::app::{App, AppRequest, AppResponse},
    client::Client,
};

struct Controller {}

impl Controller {
    async fn run(admin: String) {
        let (tui_tx, tui_rx) = tokio::sync::mpsc::channel::<AppResponse>(32);
        let (client_tx, client_rx) = tokio::sync::mpsc::channel::<AppRequest>(32);

        let tui = App::new(client_tx, tui_rx);
        let client = Client::new(tui_tx, client_rx, admin);

        // setup client in the background
    }
}
