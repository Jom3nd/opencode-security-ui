//! Configuração do servidor e validação de topologia local (§7.2, §7.9).
//! Valores secretos nunca são exibidos nem persistidos pelo servidor.

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr};
use std::str::FromStr;
use url::Url;

use crate::error::ServerError;

/// Configuração do servidor, lida de variáveis de ambiente.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub opencode_url: String,
    #[serde(skip_serializing, skip_deserializing)]
    pub opencode_token: Option<SecretString>,
    pub bind_addr: SocketAddr,
    pub database_path: std::path::PathBuf,
}

impl ServerConfig {
    pub fn from_env() -> Result<Self, ServerError> {
        let opencode_url =
            std::env::var("OPENCODE_URL").unwrap_or_else(|_| "http://127.0.0.1:4096".to_string());
        let url = Url::parse(&opencode_url)
            .map_err(|e| ServerError::config(format!("OPENCODE_URL inválido: {e}")))?;

        if !is_loopback_url(&url) {
            return Err(ServerError::config(
                "OPENCODE_URL deve apontar para loopback (localhost, 127.0.0.1 ou ::1)",
            ));
        }
        if url.scheme() != "http" {
            return Err(ServerError::config(
                "apenas o esquema http é suportado para OPENCODE_URL",
            ));
        }

        let token = std::env::var("OPENCODE_TOKEN")
            .ok()
            .filter(|t| !t.is_empty())
            .map(SecretString::new);

        let bind =
            std::env::var("OPENCODE_BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:4096".to_string());
        let bind_addr = SocketAddr::from_str(&bind)
            .map_err(|e| ServerError::config(format!("OPENCODE_BIND_ADDR inválido: {e}")))?;
        if !bind_addr.ip().is_loopback()
            && std::env::var("OPENCODE_ALLOW_NON_LOOPBACK").as_deref() != Ok("1")
        {
            return Err(ServerError::config(
                "OPENCODE_BIND_ADDR fora de loopback exige OPENCODE_ALLOW_NON_LOOPBACK=1 (exposição explícita)",
            ));
        }

        let db = match std::env::var("OPENCODE_SECURITY_DB_PATH") {
            Ok(v) => std::path::PathBuf::from(v),
            Err(_) => std::env::temp_dir().join("opencode-security-history.json"),
        };

        Ok(Self {
            opencode_url,
            opencode_token: token,
            bind_addr,
            database_path: db,
        })
    }

    pub fn public_form(&self) -> String {
        // Configuração pública nunca inclui o token.
        self.opencode_url.clone()
    }

    pub fn public_url(&self) -> String {
        self.opencode_url.clone()
    }

    pub fn parsed_url(&self) -> Result<Url, ServerError> {
        Url::parse(&self.opencode_url).map_err(|e| ServerError::config(format!("{e}")))
    }
}

fn is_loopback_url(url: &Url) -> bool {
    let host = match url.host_str() {
        Some(h) => h.trim_start_matches('[').trim_end_matches(']'),
        None => return false,
    };
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(v4)) => v4.is_loopback(),
        Ok(IpAddr::V6(v6)) => v6.is_loopback(),
        Err(_) => host.eq_ignore_ascii_case("localhost"),
    }
}

/// Redige um valor secreto para exibição segura.
pub fn redact_secret(s: &SecretString) -> String {
    let exposed = s.expose_secret();
    if exposed.is_empty() {
        String::new()
    } else {
        "[redacted]".to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_loopback_urls() {
        for u in [
            "http://127.0.0.1:4096",
            "http://localhost:4096",
            "http://[::1]:4096",
        ] {
            let url = Url::parse(u).unwrap();
            assert!(is_loopback_url(&url), "{u} deveria ser loopback");
        }
    }

    #[test]
    fn rejects_remote_urls() {
        for u in [
            "https://example.com",
            "http://192.168.1.1:4096",
            "http://10.0.0.5:4096",
        ] {
            let url = Url::parse(u).unwrap();
            assert!(!is_loopback_url(&url), "{u} não deveria ser loopback");
        }
    }
}
