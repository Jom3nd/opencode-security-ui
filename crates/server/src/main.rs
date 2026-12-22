use opencode_security_server::{
    AppState, config::ServerConfig, error::ServerError, history::History, http::build_router,
    opencode::OpenCodeClient,
};
use secrecy::ExposeSecret;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), ServerError> {
    let config = ServerConfig::from_env()?;
    let history = History::open(&config.database_path)?;
    history.reconcile()?;
    let client = OpenCodeClient::new(
        &config.public_url(),
        config
            .opencode_token
            .clone()
            .map(|t| t.expose_secret().clone()),
    );
    let events = Arc::new(opencode_security_server::events::EventHub::new());

    let state = Arc::new(AppState {
        config,
        client,
        history,
        events,
    });

    let router = build_router(Arc::clone(&state));

    let addr = state.config.bind_addr;
    eprintln!("opencode-security-server listening on http://{addr} (loopback only)");

    let listener = TcpListener::bind(addr)
        .await
        .map_err(|e| ServerError::transport(format!("endereço {addr} indisponível: {e}")))?;
    axum::serve(listener, router.into_make_service())
        .await
        .map_err(|e| ServerError::transport(format!("servidor: {e}")))?;

    Ok(())
}
