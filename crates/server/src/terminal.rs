//! Terminal local (PTY) e validações de segurança.

use std::path::PathBuf;
use url::Url;

/// Valida que o diretório é absoluto e existe como diretório.
pub fn validate_directory(path: &str) -> Result<PathBuf, String> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err("diretório vazio".to_string());
    }
    let candidate = PathBuf::from(trimmed);
    if !candidate.is_absolute() {
        return Err("diretório deve ser absoluto".to_string());
    }
    if !candidate.is_dir() {
        return Err(format!("diretório não encontrado: {}", candidate.display()));
    }
    Ok(candidate)
}

/// Valida um identificador de modelo `provider/model[#variant]`.
pub fn validate_model(model: &str) -> Result<(), String> {
    let len = model.len();
    if len == 0 || len > 200 {
        return Err("modelo inválido".to_string());
    }
    let mut chars = model.chars();
    let first = chars.next().unwrap_or_default();
    if !first.is_ascii_alphanumeric() {
        return Err("modelo inválido".to_string());
    }
    if !chars.all(|c| {
        c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ':' | '/' | '@' | '#' | '+' | '-')
    }) {
        return Err("modelo contém caracteres inválidos".to_string());
    }
    Ok(())
}

/// Argumentos para o subcomando interativo `opencode mini`.
pub fn opencode_args(model: Option<&str>) -> Vec<String> {
    let mut args = vec!["mini".to_string()];
    if let Some(model) = model.map(str::trim).filter(|m| !m.is_empty()) {
        args.push("--model".to_string());
        args.push(model.to_string());
    }
    args
}

fn normalized_authority(url: &Url) -> Option<String> {
    let host = url.host_str()?.to_ascii_lowercase();
    let host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host
    };
    match url.port() {
        Some(port) => Some(format!("{host}:{port}")),
        None => Some(host),
    }
}

/// Aceita `Origin` ausente ou equivalente ao cabeçalho `Host` via HTTP.
pub fn origin_allowed(origin: Option<&str>, host: Option<&str>) -> bool {
    let Some(host) = host.map(str::trim).filter(|h| !h.is_empty()) else {
        return false;
    };
    let origin = origin.map(str::trim).filter(|o| !o.is_empty());
    let Some(origin) = origin else {
        return true;
    };
    let Ok(origin_url) = Url::parse(origin) else {
        return false;
    };
    if origin_url.scheme() != "http" {
        return false;
    }
    let Ok(host_url) = Url::parse(&format!("http://{host}")) else {
        return false;
    };
    normalized_authority(&origin_url) == normalized_authority(&host_url)
}

/// Diretório inicial padrão para o terminal.
pub fn default_directory() -> PathBuf {
    for key in ["HOME", "USERPROFILE"] {
        if let Ok(value) = std::env::var(key) {
            let path = PathBuf::from(value);
            if path.is_dir() {
                return path;
            }
        }
    }
    std::env::current_dir()
        .ok()
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opencode_args_with_and_without_model() {
        assert_eq!(opencode_args(None), vec!["mini"]);
        assert_eq!(
            opencode_args(Some("opencode/deepseek-v4.1-flash-free")),
            vec!["mini", "--model", "opencode/deepseek-v4.1-flash-free"]
        );
    }

    #[test]
    fn model_validation_accepts_catalog_ids_and_rejects_injection() {
        for ok in [
            "opencode/deepseek-v4.1-flash-free",
            "ollama/qwen3:4b",
            "provider/model#variant",
            "provider/model@1",
        ] {
            assert!(validate_model(ok).is_ok(), "{ok} deveria ser aceito");
        }
        for bad in ["", "-evil", "a b", "a;b", "a\nb", "a/b --flag"] {
            assert!(validate_model(bad).is_err(), "{bad} deveria ser rejeitado");
        }
    }

    #[test]
    fn directory_validation_requires_absolute_existing_directory() {
        let existing = default_directory();
        assert!(validate_directory(&existing.to_string_lossy()).is_ok());
        assert!(validate_directory("relative/path").is_err());
        assert!(validate_directory(&format!(
            "{}{}__does_not_exist__",
            std::env::temp_dir().display(),
            std::path::MAIN_SEPARATOR
        ))
        .is_err());
    }

    #[test]
    fn origin_must_be_absent_or_match_host() {
        assert!(origin_allowed(None, Some("127.0.0.1:8080")));
        assert!(origin_allowed(
            Some("http://127.0.0.1:8080"),
            Some("127.0.0.1:8080")
        ));
        assert!(origin_allowed(
            Some("http://localhost:7000"),
            Some("localhost:7000")
        ));
        assert!(!origin_allowed(
            Some("http://evil.example"),
            Some("127.0.0.1:8080")
        ));
        assert!(!origin_allowed(
            Some("http://127.0.0.1:9999"),
            Some("127.0.0.1:8080")
        ));
        assert!(!origin_allowed(
            Some("http://127.0.0.1:8080"),
            None
        ));
    }
}
