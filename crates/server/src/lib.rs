//! Servidor Axum local (fachada restrita) para o OpenCode Security UI.
//! Não é um proxy genérico: permite apenas operações da allowlist e nunca
//! expõe credenciais nem endpoints de credenciais upstream.

pub mod artifacts;
pub mod config;
pub mod error;
pub mod events;
pub mod history;
pub mod http;
pub mod opencode;
pub mod report;
pub mod runs;
pub mod terminal;

use opencode_security_shared::{CreateRunRequest, Operation};
use std::sync::Arc;

/// Estado compartilhado do servidor, injetado nas rotas Axum.
pub struct AppState {
    pub config: config::ServerConfig,
    pub client: opencode::OpenCodeClient,
    pub history: history::History,
    pub events: Arc<events::EventHub>,
}

pub type AppStateRef = std::sync::Arc<AppState>;

#[allow(dead_code)]
fn _assert_request_used(_: &CreateRunRequest) {}
#[allow(dead_code)]
fn _assert_operation_used(_: Operation) {}
