use axum::{
    routing::{get, post},
    Router,
};
use crate::config::ServerConfig;
use crate::error::{Result, ServerError};
use crate::history::History;
use crate::runs::RunService;
use std::sync::Arc;

mod catalog;
mod runs;
mod interactions;

pub struct AppState {
    pub config: ServerConfig,
    pub history: Arc<tokio::sync::Mutex<History>>,
    pub run_service: Arc<RunService>,
}

pub fn build_router(
    config: ServerConfig,
    history: Arc<tokio::sync::Mutex<History>>,
    run_service: RunService,
) -> Result<Router> {
    let state = Arc::new(AppState {
        config,
        history,
        run_service: Arc::new(run_service),
    });

    let api = Router::new()
        .route("/health", get(health))
        .route("/connection", get(connection))
        .route("/catalog", get(catalog::catalog))
        .route("/catalog/integrations/:id/key", post(catalog::connect_key))
        .route("/fs/list", post(catalog::fs_list))
        .route("/runs", get(runs::list_runs).post(runs::create_run))
        .route("/runs/:id", get(runs::get_run))
        .route("/runs/:id/cancel", post(runs::cancel_run))
        .route("/runs/:id/messages", get(runs::messages))
        .route("/runs/:id/forms", get(interactions::list_forms))
        .route(
            "/runs/:id/forms/:form_id/reply",
            post(interactions::reply_form),
        )
        .route("/runs/:id/permissions", get(interactions::list_permissions))
        .route(
            "/runs/:id/permissions/:request_id/reply",
            post(interactions::reply_permission),
        )
        .route("/runs/:id/report/:kind", get(runs::report))
        .route("/events", get(crate::events::event_stream))
        .with_state(state);

    Ok(Router::new().merge(api))
}

async fn health() -> &'static str {
    "ok"
}

async fn connection() -> &'static str {
    "loopback"
}
