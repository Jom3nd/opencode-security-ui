use crate::error::{Result, ServerError};
use secrecy::SecretString;
use serde::{Deserialize, Serialize};
use url::Url;
use crate::config::ServerConfig;

#[derive(Debug, Clone)]
pub struct OpenCodeClient {
    base: Url,
    token: Option<SecretString>,
    client: reqwest::Client,
}

#[derive(Debug, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    #[allow(dead_code)]
    pub title: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateSessionResponse {
    pub data: SessionInfo,
}

#[derive(Debug, Deserialize)]
pub struct CommandResponse {}

#[derive(Debug, Deserialize)]
pub struct MessageList {
    pub messages: Vec<serde_json::Value>,
}

impl OpenCodeClient {
    pub fn new(config: &ServerConfig) -> Self {
        Self {
            base: config.opencode_url.clone(),
            token: config.opencode_token.clone(),
            client: reqwest::Client::new(),
        }
    }

    fn headers(&self) -> reqwest::header::HeaderMap {
        let mut m = reqwest::header::HeaderMap::new();
        m.insert("Content-Type", "application/json".parse().unwrap());
        if let Some(t) = &self.token {
            if let Ok(v) = t.expose_secret().parse() {
                m.insert("Authorization", v);
            }
        }
        m
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base, path)
    }

    pub async fn info(&self) -> Result<serde_json::Value> {
        let res = self.client.get(self.url("/api/info")).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("info falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn list_commands(&self) -> Result<serde_json::Value> {
        let res = self.client.get(self.url("/api/command")).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("command list falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn list_integrations(&self) -> Result<serde_json::Value> {
        let res = self.client.get(self.url("/api/integration")).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("integration list falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn list_providers(&self) -> Result<serde_json::Value> {
        let res = self.client.get(self.url("/api/provider")).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("provider list falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn list_models(&self) -> Result<serde_json::Value> {
        let res = self.client.get(self.url("/api/model")).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("model list falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn create_session(&self, directory: &str, title: &str, run_id: &str) -> Result<SessionInfo> {
        let payload = serde_json::json!({
            "title": title,
            "metadata": {
                "source": "opencode-security-ui",
                "runID": run_id,
                "directory": directory,
            },
            "location": { "directory": directory },
        });
        let res = self.client
            .post(self.url("/api/session"))
            .headers(self.headers())
            .json(&payload)
            .send()
            .await?;
        if !res.status().is_success() {
            let status = res.status();
            return Err(ServerError::OpenCode(format!("create session status {}", status)));
        }
        let body: CreateSessionResponse = res.json().await?;
        Ok(body.data)
    }

    pub async fn run_command(&self, session_id: &str, name: &str, text: &str) -> Result<CommandResponse> {
        let payload = serde_json::json!({ "name": name, "text": text });
        let res = self.client
            .post(self.url(&format!("/api/session/{}/command", session_id)))
            .headers(self.headers())
            .json(&payload)
            .send()
            .await?;
        if !res.status().is_success() {
            let status = res.status();
            return Err(ServerError::OpenCode(format!("command status {}", status)));
        }
        Ok(CommandResponse {})
    }

    pub async fn interrupt(&self, session_id: &str) -> Result<()> {
        let res = self.client
            .post(self.url(&format!("/api/session/{}/interrupt", session_id)))
            .headers(self.headers())
            .send()
            .await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("interrupt falhou".into()));
        }
        Ok(())
    }

    pub async fn list_messages(&self, session_id: &str) -> Result<Vec<serde_json::Value>> {
        let res = self.client
            .get(self.url(&format!("/api/session/{}/message", session_id)))
            .headers(self.headers())
            .send()
            .await?;
        if !res.status().is_success() {
            return Ok(vec![]);
        }
        let body: MessageList = res.json().await?;
        Ok(body.messages)
    }

    pub async fn list_forms(&self, session_id: &str) -> Result<Vec<serde_json::Value>> {
        let res = self.client
            .get(self.url(&format!("/api/session/{}/form", session_id)))
            .headers(self.headers())
            .send()
            .await?;
        if !res.status().is_success() {
            return Ok(vec![]);
        }
        let body: serde_json::Value = res.json().await?;
        Ok(body.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default())
    }

    pub async fn list_permissions(&self, session_id: &str) -> Result<Vec<serde_json::Value>> {
        let res = self.client
            .get(self.url(&format!("/api/session/{}/permission", session_id)))
            .headers(self.headers())
            .send()
            .await?;
        if !res.status().is_success() {
            return Ok(vec![]);
        }
        let body: serde_json::Value = res.json().await?;
        Ok(body.get("data").and_then(|d| d.as_array()).cloned().unwrap_or_default())
    }

    pub async fn fs_list(&self, path: Option<&str>) -> Result<serde_json::Value> {
        let mut url = self.url("/api/fs/list");
        if let Some(p) = path {
            url = format!("{}?path={}", url, urlencoding::encode(p));
        }
        let res = self.client.get(&url).headers(self.headers()).send().await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("fs list falhou".into()));
        }
        Ok(res.json().await?)
    }

    pub async fn fs_read(&self, path: &str) -> Result<bytes::Bytes> {
        let res = self.client
            .get(self.url(&format!("/api/fs/read/{}", path)))
            .headers(self.headers())
            .send()
            .await?;
        if !res.status().is_success() {
            return Err(ServerError::OpenCode("fs read falhou".into()));
        }
        Ok(res.bytes().await?)
    }

    /// Nunca expõe /api/credential: a rota inclui valores secretos.
    pub fn refuse_credential_route() -> &'static str {
        "GET /api/credential não é usada pela interface"
    }
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        s.replace(' ', "%20").replace('#', "%23").replace('/', "%2F")
    }
}
