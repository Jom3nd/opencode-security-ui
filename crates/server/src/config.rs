use secrecy::SecretString;
use serde::Deserialize;
use url::Url;
use crate::error::{Result, ServerError};

#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub opencode_url: Url,
    pub opencode_token: Option<SecretString>,
    pub bind_addr: String,
    pub database_path: String,
    pub static_dir: String,
}

impl ServerConfig {
    pub fn from_env() -> Result<Self> {
        let opencode_url = std::env::var("OPENCODE_URL")
            .unwrap_or_else(|_| "http://127.0.0.1:4096".to_string());
        let parsed = Url::parse(&opencode_url).map_err(ServerError::Config)?;
        if !is_loopback(&parsed) {
            return Err(ServerError::Config(
                "OPENCODE_URL deve ser um endereço de loopback (localhost, 127.0.0.1 ou ::1)".into(),
            ));
        }
        if parsed.scheme() != "http" && parsed.scheme() != "https" {
            return Err(ServerError::Config("esquema não suportado".into()));
        }

        let token = std::env::var("OPENCODE_TOKEN").ok().filter(|t| !t.is_empty());
        let token = token.map(SecretString::new);

        let bind_addr = std::env::var("UI_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:5174".to_string());
        let database_path = std::env::var("UI_DATABASE_PATH").unwrap_or_else(|_| "opencode-security-ui.db".to_string());
        let static_dir = std::env::var("UI_STATIC_DIR").unwrap_or_else(|_| "../web/dist".to_string());

        Ok(Self {
            opencode_url: parsed,
            opencode_token: token,
            bind_addr,
            database_path,
            static_dir,
        })
    }
}

fn is_loopback(url: &Url) -> bool {
    let host = match url.host_str() {
        Some(h) => h,
        None => return false,
    };
    host == "localhost"
        || host == "127.0.0.1"
        || host == "::1"
        || host == "0:0:0:0:0:0:0:1"
}

#[derive(Debug, Deserialize)]
pub struct EnvSecretPlaceholder {
    pub value: String,
}
