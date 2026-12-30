//! Cliente tipado da API HTTP V2 do OpenCode (snapshot v2.5.1, §6.7).
//! Nunca expõe tokens nem chama `GET /api/credential`. Todas as chamadas são
//! síncronas (`ureq`) e executadas em `tokio::task::spawn_blocking`.

use crate::error::ServerError;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::time::Duration;

const JSON: &str = "application/json";
const REQUIRED_COMMANDS: [&str; 5] = [
    "opencode-security-scan",
    "opencode-security-changes",
    "opencode-security-deps",
    "opencode-security-patch",
    "opencode-security-refresh",
];
const COMMANDS_RETRY_ATTEMPTS: u32 = 30;
const COMMANDS_RETRY_DELAY_MS: u64 = 300;

/// Cliente da API OpenCode. A credencial é opcional e nunca sai do servidor.
pub struct OpenCodeClient {
    base: String,
    authorization: Option<String>,
}

impl OpenCodeClient {
    pub fn new(base: &str, authorization: Option<String>) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
            authorization,
        }
    }

    fn agent() -> ureq::Agent {
        ureq::AgentBuilder::new()
            .timeout_read(Duration::from_secs(30))
            .timeout_write(Duration::from_secs(30))
            .build()
    }

    /// Executa uma requisição HTTP e interpreta o corpo JSON. Respostas `204`
    /// ou vazias viram `null`, conforme o contrato V2.
    fn request<T>(
        method: &str,
        url: &str,
        authorization: &Option<String>,
        body: Option<&Value>,
    ) -> Result<T, ServerError>
    where
        T: DeserializeOwned,
    {
        let mut req = Self::agent().request(method, url);
        req = req.set("Accept", JSON);
        if let Some(auth) = authorization {
            req = req.set("Authorization", auth);
        }
        let result = match body {
            Some(b) => {
                req = req.set("Content-Type", JSON);
                req.send_json(b)
            }
            None => req.call(),
        };
        let resp = match result {
            Ok(resp) => resp,
            Err(ureq::Error::Status(code, resp)) => {
                let text = resp.into_string().unwrap_or_default();
                let redacted = redact_secrets(&text);
                let snippet: String = redacted.chars().take(400).collect();
                return Err(ServerError::upstream(format!(
                    "OpenCode respondeu HTTP {code}: {snippet}"
                )));
            }
            Err(ureq::Error::Transport(t)) => {
                return Err(ServerError::transport(format!("{t}")));
            }
        };

        let status = resp.status();
        let text = resp
            .into_string()
            .map_err(|e| ServerError::upstream(format!("ler resposta: {e}")))?;
        if status == 204 || text.trim().is_empty() {
            return serde_json::from_str("null")
                .map_err(|e| ServerError::upstream(format!("resposta vazia inválida: {e}")));
        }
        let redacted = redact_secrets(&text);
        let parsed: T = serde_json::from_str(&redacted)
            .map_err(|e| ServerError::upstream(format!("corpo da resposta inválido: {e}")))?;
        Ok(parsed)
    }

    async fn get_json(&self, path: &str) -> Result<Value, ServerError> {
        let base = self.base.clone();
        let authorization = self.authorization.clone();
        let path = path.to_string();
        tokio::task::spawn_blocking(move || {
            Self::request::<Value>("GET", &format!("{base}{path}"), &authorization, None)
        })
        .await
        .map_err(|e| ServerError::transport(format!("join: {e}")))?
    }

    async fn send(
        &self,
        method: &str,
        path: &str,
        body: Option<Value>,
    ) -> Result<Value, ServerError> {
        let base = self.base.clone();
        let authorization = self.authorization.clone();
        let path = path.to_string();
        let method = method.to_string();
        tokio::task::spawn_blocking(move || {
            Self::request::<Value>(
                &method,
                &format!("{base}{path}"),
                &authorization,
                body.as_ref(),
            )
        })
        .await
        .map_err(|e| ServerError::transport(format!("join: {e}")))?
    }

    async fn post_json<B: Serialize>(&self, path: &str, body: &B) -> Result<Value, ServerError> {
        let value = serde_json::to_value(body)
            .map_err(|e| ServerError::upstream(format!("serializar corpo: {e}")))?;
        self.send("POST", path, Some(value)).await
    }

    /// `GET /api/info`.
    pub async fn info(&self) -> Result<Value, ServerError> {
        self.get_json("/api/info").await
    }

    /// Consulta comandos com retry: o OpenCode carrega comandos globais de forma
    /// assíncrona por localização, então respostas iniciais podem vir incompletas.
    async fn get_commands(&self, path: &str) -> Result<Value, ServerError> {
        for attempt in 0..=COMMANDS_RETRY_ATTEMPTS {
            let value = self.get_json(path).await?;
            if commands_complete(&value) || attempt == COMMANDS_RETRY_ATTEMPTS {
                return Ok(value);
            }
            tokio::time::sleep(Duration::from_millis(COMMANDS_RETRY_DELAY_MS)).await;
        }
        unreachable!()
    }

    /// `GET /api/command`.
    pub async fn list_commands(&self) -> Result<Value, ServerError> {
        self.get_commands("/api/command").await
    }

    /// `GET /api/command?location[directory]=...`.
    pub async fn list_commands_at(&self, directory: &str) -> Result<Value, ServerError> {
        let path = format!(
            "/api/command?location%5Bdirectory%5D={}",
            urlencoding::encode(directory)
        );
        self.get_commands(&path).await
    }

    /// `GET /api/integration`.
    pub async fn list_integrations(&self) -> Result<Value, ServerError> {
        self.get_json("/api/integration").await
    }

    /// `GET /api/provider`.
    pub async fn list_providers(&self) -> Result<Value, ServerError> {
        self.get_json("/api/provider").await
    }

    /// `GET /api/model`.
    pub async fn list_models(&self) -> Result<Value, ServerError> {
        self.get_json("/api/model").await
    }

    /// `GET /api/session/{session_id}`.
    pub async fn get_session(&self, session_id: &str) -> Result<Value, ServerError> {
        self.get_json(&format!("/api/session/{}", urlencoding::encode(session_id)))
            .await
    }

    /// `POST /api/session`. O corpo segue `Location.PublicRef` (`{directory}`).
    pub async fn create_session(
        &self,
        directory: &str,
        title: &str,
        metadata: &Value,
    ) -> Result<String, ServerError> {
        let body = serde_json::json!({
            "location": { "directory": directory },
            "title": title,
            "metadata": metadata,
        });
        let val = self.post_json("/api/session", &body).await?;
        let id = val
            .pointer("/data/id")
            .and_then(|v| v.as_str())
            .or_else(|| val.get("id").and_then(|v| v.as_str()))
            .ok_or_else(|| ServerError::upstream("sessão criada sem ID".to_string()))?;
        Ok(id.to_string())
    }

    /// `POST /api/session/{session_id}/command` (204 sem corpo).
    pub async fn run_command(
        &self,
        session_id: &str,
        spec: &CommandSpecDto,
    ) -> Result<Value, ServerError> {
        self.post_json(
            &format!("/api/session/{}/command", urlencoding::encode(session_id)),
            spec,
        )
        .await
    }

    /// `POST /api/session/{session_id}/interrupt`.
    pub async fn interrupt(&self, session_id: &str) -> Result<Value, ServerError> {
        self.send(
            "POST",
            &format!("/api/session/{}/interrupt", urlencoding::encode(session_id)),
            None,
        )
        .await
    }

    /// `GET /api/session/{session_id}/message`.
    pub async fn list_messages(&self, session_id: &str) -> Result<Value, ServerError> {
        self.get_json(&format!(
            "/api/session/{}/message",
            urlencoding::encode(session_id)
        ))
        .await
    }

    /// `GET /api/event` (não usado como proxy genérico; apenas leitura direta).
    pub async fn list_events(&self) -> Result<Value, ServerError> {
        self.get_json("/api/event").await
    }

    /// `GET /api/session/{session_id}/form`.
    pub async fn list_forms(&self, session_id: &str) -> Result<Value, ServerError> {
        self.get_json(&format!(
            "/api/session/{}/form",
            urlencoding::encode(session_id)
        ))
        .await
    }

    /// `POST /api/session/{session_id}/form/{form_id}/reply` (204).
    pub async fn reply_form(
        &self,
        session_id: &str,
        form_id: &str,
        reply: &Value,
    ) -> Result<Value, ServerError> {
        self.post_json(
            &format!(
                "/api/session/{}/form/{}/reply",
                urlencoding::encode(session_id),
                urlencoding::encode(form_id)
            ),
            reply,
        )
        .await
    }

    /// `GET /api/session/{session_id}/permission`.
    pub async fn list_permissions(&self, session_id: &str) -> Result<Value, ServerError> {
        self.get_json(&format!(
            "/api/session/{}/permission",
            urlencoding::encode(session_id)
        ))
        .await
    }

    /// `POST /api/session/{session_id}/permission/{request_id}/reply` (204).
    pub async fn reply_permission(
        &self,
        session_id: &str,
        request_id: &str,
        reply: &Value,
    ) -> Result<Value, ServerError> {
        self.post_json(
            &format!(
                "/api/session/{}/permission/{}/reply",
                urlencoding::encode(session_id),
                urlencoding::encode(request_id)
            ),
            reply,
        )
        .await
    }

    /// `POST /api/integration/{integration_id}/connect/key` (204).
    /// A chave é encaminhada e descartada; erros nunca ecoam o valor.
    pub async fn connect_key(&self, integration_id: &str, key: &str) -> Result<(), ServerError> {
        let body = serde_json::json!({ "key": key });
        let res = self
            .post_json(
                &format!(
                    "/api/integration/{}/connect/key",
                    urlencoding::encode(integration_id)
                ),
                &body,
            )
            .await;
        match res {
            Ok(_) => Ok(()),
            Err(e) => {
                let msg = if key.is_empty() {
                    e.to_string()
                } else {
                    e.to_string().replace(key, "[redacted]")
                };
                Err(ServerError::upstream(msg))
            }
        }
    }

    /// `GET /api/fs/list?path=...`.
    pub async fn fs_list(&self, path: &str) -> Result<Value, ServerError> {
        self.get_json(&format!("/api/fs/list?path={}", urlencoding::encode(path)))
            .await
    }

    /// `GET /api/fs/find?pattern=...`.
    pub async fn fs_find(&self, pattern: &str) -> Result<Value, ServerError> {
        self.get_json(&format!(
            "/api/fs/find?pattern={}",
            urlencoding::encode(pattern)
        ))
        .await
    }

    /// `GET /api/fs/read/*`.
    pub async fn fs_read(&self, path: &str) -> Result<Value, ServerError> {
        self.get_json(&format!("/api/fs/read/{}", urlencoding::encode(path)))
            .await
    }
}

/// Indica se a resposta de `/api/command` contém os cinco comandos obrigatórios.
fn commands_complete(value: &Value) -> bool {
    let items = value.as_array().map(Vec::as_slice).or_else(|| {
        value
            .get("data")
            .and_then(|v| v.as_array())
            .map(Vec::as_slice)
    });
    let Some(items) = items else {
        return false;
    };
    let names: Vec<&str> = items
        .iter()
        .filter_map(|item| {
            item.as_str()
                .or_else(|| item.get("name").and_then(|v| v.as_str()))
        })
        .map(|name| name.trim_start_matches('/'))
        .collect();
    REQUIRED_COMMANDS
        .iter()
        .all(|required| names.iter().any(|name| name == required))
}

/// DTO de especificação de comando repassado ao cliente (sem nomes vindos do browser).
#[derive(Debug, Clone, Serialize)]
pub struct CommandSpecDto {
    pub name: String,
    pub text: String,
}

/// Redige cabeçalhos e valores sensíveis em mensagens de erro.
pub fn redact_secrets(text: &str) -> String {
    let redacted = simple_redact(
        text,
        "Authorization: Bearer ",
        "Authorization: Bearer [redacted]",
    );
    let redacted = simple_redact(&redacted, "Bearer ", "Bearer [redacted]");
    let redacted = simple_redact(&redacted, "api_key=", "api_key=[redacted]");
    let redacted = simple_redact(&redacted, "OPENCODE_TOKEN=", "OPENCODE_TOKEN=[redacted]");
    redact_json_field(&redacted, "key")
}

fn simple_redact(text: &str, pattern: &str, replacement: &str) -> String {
    let mut out = String::new();
    let mut start = 0;
    let lower = text.to_lowercase();
    let pat = pattern.to_lowercase();
    while let Some(pos) = lower[start..].find(&pat) {
        let abs = start + pos;
        out.push_str(&text[start..abs]);
        out.push_str(replacement);
        // Avança até o próximo espaço ou fim para redigir o token.
        let mut end = abs + pat.len();
        while end < text.len() && !text.as_bytes()[end].is_ascii_whitespace() {
            end += 1;
        }
        start = end;
    }
    out.push_str(&text[start..]);
    out
}

/// Redige o valor de campos JSON `"key"`/`"token"`/`"answer"` presentes em
/// mensagens de erro textuais.
fn redact_json_field(text: &str, field: &str) -> String {
    let mut out = text.to_string();
    let needle = format!("\"{field}\":\"");
    let mut search_from = 0usize;
    while let Some(rel) = out[search_from..].find(&needle) {
        let start = search_from + rel + needle.len();
        let Some(end_rel) = out[start..].find('"') else {
            break;
        };
        let end = start + end_rel;
        out.replace_range(start..end, "[redacted]");
        search_from = start + "[redacted]".len() + 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_complete_requires_all_five() {
        let all = serde_json::json!({
            "data": REQUIRED_COMMANDS.map(|n| serde_json::json!({ "name": n }))
        });
        assert!(commands_complete(&all));
        let partial = serde_json::json!({
            "data": [{ "name": "/init" }, { "name": "opencode-security-scan" }]
        });
        assert!(!commands_complete(&partial));
        let empty = serde_json::json!({ "data": [] });
        assert!(!commands_complete(&empty));
        assert!(!commands_complete(&serde_json::json!(null)));
    }

    #[test]
    fn redacts_authorization_and_keys() {
        let text = r#"Authorization: Bearer top-secret {"key":"sk-123"}"#;
        let out = redact_secrets(text);
        assert!(!out.contains("top-secret"));
        assert!(!out.contains("sk-123"));
    }
}
