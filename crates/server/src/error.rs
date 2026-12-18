use secrecy::SecretString;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerError {
    #[error("configuração: {0}")]
    Config(String),
    #[error("open: {0}")]
    OpenCode(String),
    #[error("banco de dados: {0}")]
    Database(String),
    #[error("não encontrado: {0}")]
    NotFound(String),
    #[error("inválido: {0}")]
    Invalid(String),
    #[error("interna: {0}")]
    Internal(String),
}

impl ServerError {
    pub fn code(&self) -> &'static str {
        match self {
            ServerError::Config(_) => "config",
            ServerError::OpenCode(_) => "opencode",
            ServerError::Database(_) => "database",
            ServerError::NotFound(_) => "not_found",
            ServerError::Invalid(_) => "invalid",
            ServerError::Internal(_) => "internal",
        }
    }

    /// Mensagem pública segura: nunca expõe tokens, chaves ou caminhos internos.
    pub fn public_message(&self) -> String {
        match self {
            ServerError::Config(m) => format!("configuração: {}", m),
            ServerError::OpenCode(_) => "falha ao comunicar com o OpenCode".into(),
            ServerError::Database(_) => "falha no banco de dados local".into(),
            ServerError::NotFound(m) => format!("não encontrado: {}", m),
            ServerError::Invalid(m) => format!("requisição inválida: {}", m),
            ServerError::Internal(_) => "erro interno do servidor".into(),
        }
    }
}

impl From<rusqlite::Error> for ServerError {
    fn from(e: rusqlite::Error) -> Self {
        ServerError::Database(e.to_string())
    }
}

impl From<reqwest::Error> for ServerError {
    fn from(e: reqwest::Error) -> Self {
        ServerError::OpenCode(e.to_string())
    }
}

impl From<url::ParseError> for ServerError {
    fn from(e: url::ParseError) -> Self {
        ServerError::Config(format!("URL inválida: {}", e))
    }
}

impl From<serde_json::Error> for ServerError {
    fn from(e: serde_json::Error) -> Self {
        ServerError::Internal(format!("decode: {}", e))
    }
}

impl From<std::io::Error> for ServerError {
    fn from(e: std::io::Error) -> Self {
        ServerError::Database(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, ServerError>;

#[derive(Debug, Clone)]
pub struct SecretStringWrapper(pub SecretString);

impl std::fmt::Display for SecretStringWrapper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[redacted]")
    }
}
