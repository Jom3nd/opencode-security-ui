//! Erros do servidor com sanitização de segredos (§9.6).
//! A mensagem pública nunca expõe tokens, chaves ou cabeçalhos de autorização.

use serde::Serialize;
use thiserror::Error;
use url::ParseError as UrlParseError;

#[derive(Debug, Clone, Error, Serialize)]
#[serde(rename_all = "snake_case", tag = "code", content = "message")]
pub enum ServerError {
    #[error("configuração inválida: {0}")]
    Config(String),
    #[error("não autorizado")]
    Unauthorized,
    #[error("não encontrado: {0}")]
    NotFound(String),
    #[error("solicitação inválida: {0}")]
    BadRequest(String),
    #[error("falha de transporte ao comunicar com o OpenCode")]
    Transport(String),
    #[error("resposta inesperada do OpenCode: {0}")]
    Upstream(String),
    #[error("artefato não disponível: {0}")]
    ArtifactMissing(String),
    #[error("caminho de artefato não permitido: {0}")]
    ArtifactPath(String),
    #[error("banco de dados do histórico indisponível: {0}")]
    History(String),
    #[error("interno")]
    Internal,
}

impl ServerError {
    pub fn config(msg: impl Into<String>) -> Self {
        Self::Config(msg.into())
    }
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self::BadRequest(msg.into())
    }
    pub fn transport(msg: impl Into<String>) -> Self {
        Self::Transport(msg.into())
    }
    pub fn upstream(msg: impl Into<String>) -> Self {
        Self::Upstream(msg.into())
    }
    pub fn artifact_missing(msg: impl Into<String>) -> Self {
        Self::ArtifactMissing(msg.into())
    }
    pub fn artifact_path(msg: impl Into<String>) -> Self {
        Self::ArtifactPath(msg.into())
    }
    pub fn history(msg: impl Into<String>) -> Self {
        Self::History(msg.into())
    }
}

impl From<std::io::Error> for ServerError {
    fn from(e: std::io::Error) -> Self {
        Self::history(e.to_string())
    }
}

impl From<UrlParseError> for ServerError {
    fn from(e: UrlParseError) -> Self {
        Self::config(format!("URL inválida: {e}"))
    }
}

/// Resposta de erro da API HTTP (sempre sem segredos).
#[derive(Debug, Clone, Serialize)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl ApiError {
    pub fn from_server_error(e: &ServerError) -> Self {
        let code = match e {
            ServerError::Config(_) => "config_error",
            ServerError::Unauthorized => "unauthorized",
            ServerError::NotFound(_) => "not_found",
            ServerError::BadRequest(_) => "bad_request",
            ServerError::Transport(_) => "transport_error",
            ServerError::Upstream(_) => "upstream_error",
            ServerError::ArtifactMissing(_) => "artifact_missing",
            ServerError::ArtifactPath(_) => "artifact_path",
            ServerError::History(_) => "history_error",
            ServerError::Internal => "internal_error",
        };
        Self {
            code: code.to_string(),
            message: e.to_string(),
        }
    }
}
