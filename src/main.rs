use project::{client::controller::Controller, server::server::Server};

fn main() {
    let args = std::env::args().collect::<Vec<String>>();
    let binding = "".to_string();
    let admin = args.get(1).unwrap_or(&binding).to_string();
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Failed to create runtime");

    rt.block_on(async move {
        let code: String;
        if !admin.is_empty() {
            let server_admin = admin.clone();
            let (mut server, c) = Server::new(server_admin).expect("Failed to start server");
            code = c;
            tokio::task::spawn(async move {
                let _ = server.run().await;
            });
        } else {
            code = String::new();
        }

        let ctl_admin = if !admin.is_empty() {
            Some((code, admin))
        } else {
            None
        };

        let _ = Controller::run(ctl_admin).await;
    })
}
