mod config;
mod error;
mod history;
mod http;
mod opencode;
mod runs;
mod events;
mod artifacts;
mod report;

use axum::Router;
use opencode_security_shared::RunState;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::{info, warn};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();

    let config = config::ServerConfig::from_env()?;
    info!(
        "opencode-security-ui server starting on {}",
        config.bind_addr
    );

    let history = history::History::open(std::path::Path::new(&config.database_path))?;
    let history_arc = Arc::new(Mutex::new(history));
    let opencode = opencode::OpenCodeClient::new(&config);
    let run_service = runs::RunService::new(history_arc.clone(), opencode)?;

    let app = http::build_router(config.clone(), history_arc, run_service)?;

    let addr: SocketAddr = config.bind_addr.parse()?;
    let listener = tokio::net::TcpListener::bind(addr).await?;
    info!("listening on http://{}", addr);

    axum::serve(listener, app).await?;
    Ok(())
}

#[allow(dead_code)]
fn _placeholder() {
    let _ = RunState::Draft;
}
