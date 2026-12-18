use opencode_security_shared::{
    ArtifactKind, CreateRunRequest, Effort, Operation, PatchSelection, RunFilter, RunRecord, RunState,
};
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::{Request, RequestInit, RequestMode, RequestCredentials, Headers};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub opencode_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CatalogResponse {
    pub integrations: Vec<serde_json::Value>,
    pub providers: Vec<serde_json::Value>,
    pub models: Vec<serde_json::Value>,
    pub commands: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRunResponse {
    pub run: RunRecord,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListRunsResponse {
    pub runs: Vec<RunRecord>,
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunDetailResponse {
    pub run: RunRecord,
    pub messages: Vec<serde_json::Value>,
    pub pending_forms: Vec<serde_json::Value>,
    pub pending_permissions: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArtifactResponse {
    pub kind: ArtifactKind,
    pub name: String,
    pub content: String,
    pub is_binary: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("network: {0}")]
    Network(String),
    #[error("status {0}: {1}")]
    Status(u16, String),
    #[error("decode: {0}")]
    Decode(String),
}

impl From<serde_json::Error> for ApiError {
    fn from(e: serde_json::Error) -> Self {
        ApiError::Decode(e.to_string())
    }
}

pub struct ApiClient {
    base: String,
}

impl ApiClient {
    pub fn new(base: &str) -> Self {
        Self {
            base: base.trim_end_matches('/').to_string(),
        }
    }

    async fn request_json<T: serde::de::DeserializeOwned, S: AsRef<str>>(
        &self,
        method: &str,
        path: S,
        body: Option<&serde_json::Value>,
    ) -> Result<T, ApiError> {
        let url = format!("{}{}", self.base, path.as_ref());
        let mut opts = RequestInit::new();
        opts.method(method);
        opts.mode(RequestMode::Cors);
        opts.credentials(RequestCredentials::SameOrigin);

        if let Some(b) = body {
            let headers = Headers::new().unwrap();
            headers.set("Content-Type", "application/json").unwrap();
            opts.headers(&headers).unwrap();
            opts.body(Some(&JsValue::from_str(&serde_json::to_string(b).unwrap())))
                .unwrap();
        }

        let request = Request::new_with_str_and_init(&url, &opts).unwrap();
        let window = web_sys::window().unwrap();
        let resp = window.fetch_with_request(&request).await.map_err(|e| {
            ApiError::Network(format!("{:?}", e))
        })?;

        let status = resp.status();
        let text = resp.text().await.map_err(|e| {
            ApiError::Network(format!("{:?}", e))
        })?;

        if !(200..=299).contains(&status) {
            return Err(ApiError::Status(status, text));
        }

        if std::any::type_name::<T>() == std::any::type_name::<String>() {
            let s = text;
            return serde_json::from_str(&s).map_err(ApiError::from);
        }
        serde_json::from_str(&text).map_err(ApiError::from)
    }

    pub async fn health(&self) -> Result<HealthResponse, ApiError> {
        self.request_json("GET", "/api/health", None).await
    }

    pub async fn catalog(&self) -> Result<CatalogResponse, ApiError> {
        self.request_json("GET", "/api/catalog", None).await
    }

    pub async fn create_run(&self, req: &CreateRunRequest) -> Result<CreateRunResponse, ApiError> {
        let body = serde_json::to_value(req).unwrap();
        self.request_json("POST", "/api/runs", Some(&body)).await
    }

    pub async fn list_runs(&self, filter: &RunFilter) -> Result<ListRunsResponse, ApiError> {
        let mut qs = vec![];
        if let Some(q) = &filter.query {
            qs.push(format!("query={}", urlencoding::encode(q)));
        }
        if let Some(op) = filter.operation {
            qs.push(format!("operation={:?}", op));
        }
        if let Some(st) = filter.state {
            qs.push(format!("state={:?}", st));
        }
        if let Some(c) = &filter.cursor {
            qs.push(format!("cursor={}", urlencoding::encode(c)));
        }
        if let Some(l) = filter.limit {
            qs.push(format!("limit={}", l));
        }
        let path = if qs.is_empty() {
            "/api/runs".to_string()
        } else {
            format!("/api/runs?{}", qs.join("&"))
        };
        self.request_json("GET", &path, None).await
    }

    pub async fn run_detail(&self, id: &str) -> Result<RunDetailResponse, ApiError> {
        self.request_json("GET", &format!("/api/runs/{}", id), None)
            .await
    }

    pub async fn cancel_run(&self, id: &str) -> Result<RunRecord, ApiError> {
        self.request_json("POST", &format!("/api/runs/{}/cancel", id), None)
            .await
    }

    pub async fn reply_form(
        &self,
        run_id: &str,
        form_id: &str,
        answer: &serde_json::Value,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "answer": answer });
        self.request_json(
            "POST",
            &format!("/api/runs/{}/forms/{}/reply", run_id, form_id),
            Some(&body),
        )
        .await
    }

    pub async fn reply_permission(
        &self,
        run_id: &str,
        request_id: &str,
        decision: &str,
    ) -> Result<(), ApiError> {
        let body = serde_json::json!({ "decision": decision });
        self.request_json(
            "POST",
            &format!(
                "/api/runs/{}/permissions/{}/reply",
                run_id, request_id
            ),
            Some(&body),
        )
        .await
    }

    pub async fn read_artifact(
        &self,
        run_id: &str,
        kind: ArtifactKind,
        name: Option<&str>,
    ) -> Result<ArtifactResponse, ApiError> {
        let path = match name {
            Some(n) => format!("/api/runs/{}/report/{}/{}", run_id, kind_name(kind), n),
            None => format!("/api/runs/{}/report/{}", run_id, kind_name(kind)),
        };
        self.request_json("GET", &path, None).await
    }

    pub async fn connect_key(
        &self,
        integration_id: &str,
        key: &str,
    ) -> Result<serde_json::Value, ApiError> {
        let body = serde_json::json!({ "key": key });
        self.request_json(
            "POST",
            &format!("/api/catalog/integrations/{}/key", integration_id),
            Some(&body),
        )
        .await
    }

    pub fn event_source(&self) -> web_sys::EventSource {
        web_sys::EventSource::new(&format!("{}/api/events", self.base)).unwrap()
    }
}

fn kind_name(kind: ArtifactKind) -> &'static str {
    match kind {
        ArtifactKind::Markdown => "markdown",
        ArtifactKind::Jsonl => "jsonl",
        ArtifactKind::Sarif => "sarif",
        ArtifactKind::Stamp => "stamp",
        ArtifactKind::PatchIndex => "patch-index",
        ArtifactKind::PatchesJsonl => "patches-jsonl",
        ArtifactKind::Patch => "patch",
        ArtifactKind::PatchNote => "patch-note",
    }
}

// helper para urlencoding (placeholder simples; produção deve usar crate url)
mod urlencoding {
    pub fn encode(s: &str) -> String {
        s.replace(' ', "%20").replace('#', "%23")
    }
}
