use crate::client::{
    app::app::{App, AppRequest, AppResponse},
    client::Client,
};

struct Controller {}

impl Controller {
    async fn run(admin: Option<(String, String)>) {
        let (tui_tx, tui_rx) = tokio::sync::mpsc::channel::<AppResponse>(32);
        let (client_tx, client_rx) = tokio::sync::mpsc::channel::<AppRequest>(32);

        let admin_str: String;
        if let Some(admin) = admin.clone() {
            admin_str = admin.1;
        } else {
            admin_str = String::new();
        }

        let tui = App::new(client_tx, tui_rx, admin);
        let client = Client::new(tui_tx, client_rx, admin_str);

        // setup client in the background
    }
}
