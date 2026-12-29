//! Configuração do servidor e validação de topologia local (§7.2, §7.9).
//! Valores secretos nunca são exibidos nem persistidos pelo servidor.

use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::str::FromStr;
use std::time::Duration;
use url::Url;

use crate::error::ServerError;

/// Configuração do servidor, lida de variáveis de ambiente.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub opencode_url: String,
    #[serde(skip_serializing, skip_deserializing)]
    pub opencode_token: Option<SecretString>,
    #[serde(skip_serializing, skip_deserializing)]
    pub opencode_basic_auth: Option<SecretString>,
    pub bind_addr: SocketAddr,
    pub database_path: std::path::PathBuf,
}

impl ServerConfig {
    pub fn from_env() -> Result<Self, ServerError> {
        let explicit_url = std::env::var("OPENCODE_URL").ok();
        let mut opencode_url = explicit_url
            .clone()
            .unwrap_or_else(|| "http://127.0.0.1:4096".to_string());
        let mut basic_auth = None;
        if explicit_url.is_none() {
            if let Some(service) = ensure_local_service() {
                opencode_url = service.url;
                basic_auth = Some(SecretString::new(service.password));
            }
        }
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
            opencode_basic_auth: basic_auth,
            bind_addr,
            database_path: db,
        })
    }

    /// Cabeçalho `Authorization` para a API do OpenCode, se houver credencial.
    pub fn authorization_header(&self) -> Option<String> {
        if let Some(token) = &self.opencode_token {
            return Some(format!("Bearer {}", token.expose_secret()));
        }
        self.opencode_basic_auth.as_ref().map(|password| {
            format!(
                "Basic {}",
                base64_encode(format!("opencode:{}", password.expose_secret()).as_bytes())
            )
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

struct LocalService {
    url: String,
    password: String,
}

fn state_service_path() -> Option<std::path::PathBuf> {
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
    let mut path = std::path::PathBuf::from(home);
    path.push(".local");
    path.push("state");
    path.push("opencode");
    path.push("service.json");
    Some(path)
}

fn read_local_service() -> Option<LocalService> {
    let text = std::fs::read_to_string(state_service_path()?).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let url = value.get("url")?.as_str()?.trim().to_string();
    let password = value.get("password")?.as_str()?.to_string();
    let parsed = Url::parse(&url).ok()?;
    if parsed.scheme() != "http" || !is_loopback_url(&parsed) || password.is_empty() {
        return None;
    }
    Some(LocalService { url, password })
}

fn service_reachable(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let Some(port) = parsed.port_or_known_default() else {
        return false;
    };
    let Ok(mut addrs) = (host, port).to_socket_addrs() else {
        return false;
    };
    let Some(addr) = addrs.next() else {
        return false;
    };
    std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(400)).is_ok()
}

fn ensure_local_service() -> Option<LocalService> {
    if let Some(service) = read_local_service() {
        if service_reachable(&service.url) {
            return Some(service);
        }
    }
    start_opencode_service();
    read_local_service().filter(|service| service_reachable(&service.url))
}

fn start_opencode_service() {
    let Some(binary) = crate::terminal::resolve_opencode_binary() else {
        return;
    };
    let mut command = if binary
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.eq_ignore_ascii_case("cmd") || e.eq_ignore_ascii_case("bat"))
        .unwrap_or(false)
    {
        let mut cmd = std::process::Command::new("cmd.exe");
        cmd.arg("/C").arg(&binary).args(["service", "start"]);
        cmd
    } else {
        let mut cmd = std::process::Command::new(&binary);
        cmd.args(["service", "start"]);
        cmd
    };
    command
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let _ = command.status();
}

fn base64_encode(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let b1 = chunk[0];
        let b2 = *chunk.get(1).unwrap_or(&0);
        let b3 = *chunk.get(2).unwrap_or(&0);
        let n = ((b1 as u32) << 16) | ((b2 as u32) << 8) | (b3 as u32);
        out.push(TABLE[((n >> 18) & 63) as usize] as char);
        out.push(TABLE[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((n >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(n & 63) as usize] as char
        } else {
            '='
        });
    }
    out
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
    fn base64_encodes_basic_auth() {
        assert_eq!(base64_encode(b"opencode:secret"), "b3BlbmNvZGU6c2VjcmV0");
        assert_eq!(base64_encode(b"a"), "YQ==");
        assert_eq!(base64_encode(b"ab"), "YWI=");
        assert_eq!(base64_encode(b"abc"), "YWJj");
    }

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
