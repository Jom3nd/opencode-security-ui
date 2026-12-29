//! API interna same-origin do servidor (§7.2).
//! Allowlist de operações, validação de tipos, sem proxy genérico upstream.

mod terminal; // módulo http/terminal.rs
mod updater; // módulo http/updater.rs

use crate::AppStateRef;
use crate::artifacts::ArtifactManager;
use crate::error::{ApiError, ServerError};
use crate::report::sanitize_markdown;
use crate::runs::RunService;
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{StatusCode, Uri},
    response::{
        Html, IntoResponse, Response,
        sse::{Event, KeepAlive, Sse},
    },
    routing::{get, post},
};
use opencode_security_shared::{ArtifactKind, Operation, RunFilter, RunState};
use serde::Deserialize;
use tokio_stream::{StreamExt, wrappers::BroadcastStream};
use tower_http::services::ServeDir;

pub fn build_router(state: AppStateRef) -> Router {
    let dist = std::env::var("OPENCODE_SECURITY_DIST").unwrap_or_else(|_| "web/dist".to_string());
    Router::new()
        .route("/api/health", get(health))
        .route("/api/connection", get(connection))
        .route("/api/catalog/integrations", get(catalog_integrations))
        .route("/api/catalog/providers", get(catalog_providers))
        .route("/api/catalog/models", get(catalog_models))
        .route("/api/catalog/commands", get(catalog_commands))
        .route(
            "/api/catalog/integrations/{id}/key",
            post(catalog_connect_key),
        )
        .route("/api/fs/list", post(fs_list))
        // Terminal routes
        .route("/api/terminal/info", get(terminal::info))
        .route("/api/terminal/ws", get(terminal::ws))
        .route("/api/runs", get(list_runs).post(create_run))
        .route("/api/runs/{id}", get(get_run))
        .route("/api/runs/{id}/messages", get(get_messages))
        .route("/api/runs/{id}/cancel", post(cancel_run))
        .route("/api/runs/{id}/forms", get(get_forms))
        .route("/api/runs/{id}/forms/{form_id}/reply", post(reply_form))
        .route("/api/runs/{id}/permissions", get(get_permissions))
        .route(
            "/api/runs/{id}/permissions/{request_id}/reply",
            post(reply_permission),
        )
        .route("/api/runs/{id}/report/{kind}", get(get_report))
        .route("/api/events", get(events_stream))
        .merge(updater::routes())
        .layer(DefaultBodyLimit::max(64 * 1024))
        .fallback_service(ServeDir::new(dist).fallback(get(spa_fallback)))
        .with_state(state)
}

async fn spa_fallback(uri: Uri) -> Response {
    let path = uri.path();
    if path == "/api" || path.starts_with("/api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "code": "not_found",
                "message": "rota de API não encontrada"
            })),
        )
            .into_response();
    }
    let last = path.rsplit('/').next().unwrap_or("");
    // Assets ausentes e dotfiles recebem 404; rotas de cliente recebem o shell.
    if last.starts_with('.') || last.contains('.') {
        return StatusCode::NOT_FOUND.into_response();
    }
    let dist = std::env::var("OPENCODE_SECURITY_DIST").unwrap_or_else(|_| "web/dist".to_string());
    let index = std::path::Path::new(&dist).join("index.html");
    match std::fs::read_to_string(index) {
        Ok(html) => Html(html).into_response(),
        Err(_) => StatusCode::NOT_FOUND.into_response(),
    }
}

async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok" }))
}

async fn connection(State(state): State<AppStateRef>) -> Json<serde_json::Value> {
    let url = state.config.public_url();
    match state.client.info().await {
        Ok(info) => {
            let data = info.get("data").unwrap_or(&info);
            let version = data
                .get("version")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string());
            Json(serde_json::json!({
                "connected": true,
                "url": url,
                "version": version,
            }))
        }
        Err(_) => Json(serde_json::json!({
            "connected": false,
            "url": url,
            "version": null,
        })),
    }
}

async fn catalog_integrations(
    State(state): State<AppStateRef>,
) -> Result<Json<serde_json::Value>, ServerError> {
    Ok(Json(state.client.list_integrations().await?))
}

async fn catalog_providers(
    State(state): State<AppStateRef>,
) -> Result<Json<serde_json::Value>, ServerError> {
    Ok(Json(state.client.list_providers().await?))
}

async fn catalog_models(
    State(state): State<AppStateRef>,
) -> Result<Json<serde_json::Value>, ServerError> {
    Ok(Json(state.client.list_models().await?))
}

#[derive(Deserialize)]
struct CommandsQuery {
    directory: Option<String>,
}

async fn catalog_commands(
    State(state): State<AppStateRef>,
    Query(params): Query<CommandsQuery>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let data = match params.directory.filter(|d| !d.trim().is_empty()) {
        Some(dir) => state.client.list_commands_at(&dir).await?,
        None => state.client.list_commands().await?,
    };
    Ok(Json(data))
}

#[derive(Deserialize)]
struct ConnectKeyBody {
    key: String,
}

async fn catalog_connect_key(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
    Json(body): Json<ConnectKeyBody>,
) -> Result<Json<serde_json::Value>, ServerError> {
    if body.key.trim().is_empty() {
        return Err(ServerError::bad_request("chave vazia"));
    }
    if id.is_empty()
        || id.len() > 128
        || !id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
    {
        return Err(ServerError::bad_request(
            "identificador de integração inválido",
        ));
    }
    state.client.connect_key(&id, &body.key).await?;
    // A chave é descartada aqui: nenhuma resposta, log ou histórico a contém.
    Ok(Json(serde_json::json!({ "connected": true })))
}

#[derive(Deserialize)]
struct FsListBody {
    #[serde(default)]
    path: String,
}

async fn fs_list(
    State(state): State<AppStateRef>,
    Json(body): Json<FsListBody>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let path = if body.path.trim().is_empty() {
        std::env::current_dir()
            .map_err(|e| ServerError::bad_request(format!("diretório atual: {e}")))?
            .to_string_lossy()
            .to_string()
    } else {
        body.path
    };
    if !std::path::Path::new(&path).is_absolute() {
        return Err(ServerError::bad_request(
            "caminho de diretório deve ser absoluto",
        ));
    }
    Ok(Json(state.client.fs_list(&path).await?))
}

#[derive(Deserialize)]
struct RunFilterQuery {
    query: Option<String>,
    operation: Option<String>,
    state: Option<String>,
    cursor: Option<String>,
    limit: Option<usize>,
}

async fn list_runs(
    State(state): State<AppStateRef>,
    Query(params): Query<RunFilterQuery>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let operation = match params.operation.as_deref() {
        Some(s) if !s.is_empty() => {
            Some(parse_operation(s).ok_or_else(|| ServerError::bad_request("operação inválida"))?)
        }
        _ => None,
    };
    let run_state = match params.state.as_deref() {
        Some(s) if !s.is_empty() => {
            Some(parse_state(s).ok_or_else(|| ServerError::bad_request("estado inválido"))?)
        }
        _ => None,
    };
    let filter = RunFilter {
        query: params.query,
        operation,
        state: run_state,
        cursor: params.cursor,
        limit: params.limit.map(|l| l.clamp(1, 200)),
    };
    let (page, next) = state.history.list_runs(&filter)?;
    Ok(Json(serde_json::json!({
        "runs": page,
        "next_cursor": next,
    })))
}

async fn create_run(
    State(state): State<AppStateRef>,
    Json(req): Json<opencode_security_shared::CreateRunRequest>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = RunService::create_run(state, req).await?;
    Ok(Json(serde_json::json!({ "run": record })))
}

async fn get_run(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = RunService::sync_run(state, &id).await?;
    Ok(Json(serde_json::json!({ "run": record })))
}

fn record_for(
    state: &AppStateRef,
    id: &str,
) -> Result<opencode_security_shared::RunRecord, ServerError> {
    state
        .history
        .get_run(id)
        .ok_or_else(|| ServerError::not_found("run não encontrado"))
}

async fn get_messages(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = record_for(&state, &id)?;
    let data = state.client.list_messages(&record.session_id).await?;
    Ok(Json(data))
}

async fn cancel_run(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = RunService::cancel_run(state, &id).await?;
    Ok(Json(serde_json::json!({
        "run": record,
        "status": "interrupting",
    })))
}

async fn get_forms(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = record_for(&state, &id)?;
    Ok(Json(state.client.list_forms(&record.session_id).await?))
}

async fn reply_form(
    State(state): State<AppStateRef>,
    Path((run_id, form_id)): Path<(String, String)>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = record_for(&state, &run_id)?;
    if form_id.is_empty() || form_id.len() > 128 {
        return Err(ServerError::bad_request("formID inválido"));
    }
    let answer = body
        .get("answer")
        .filter(|v| v.is_object())
        .ok_or_else(|| ServerError::bad_request("resposta de formulário deve conter 'answer'"))?;
    state
        .client
        .reply_form(
            &record.session_id,
            &form_id,
            &serde_json::json!({ "answer": answer }),
        )
        .await?;
    let _ = RunService::sync_run(state, &run_id).await;
    Ok(Json(serde_json::json!({ "ok": true })))
}

async fn get_permissions(
    State(state): State<AppStateRef>,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = record_for(&state, &id)?;
    Ok(Json(
        state.client.list_permissions(&record.session_id).await?,
    ))
}

async fn reply_permission(
    State(state): State<AppStateRef>,
    Path((run_id, request_id)): Path<(String, String)>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>, ServerError> {
    let record = record_for(&state, &run_id)?;
    if request_id.is_empty() || request_id.len() > 128 {
        return Err(ServerError::bad_request("requestID inválido"));
    }
    let decision = body
        .get("decision")
        .and_then(|v| v.as_str())
        .ok_or_else(|| ServerError::bad_request("decisão de permissão obrigatória"))?;
    if !matches!(decision, "once" | "always" | "reject") {
        return Err(ServerError::bad_request(
            "decisão deve ser once, always ou reject",
        ));
    }
    let mut reply = serde_json::json!({ "decision": decision });
    if let Some(message) = body.get("message").and_then(|v| v.as_str()) {
        if !message.is_empty() {
            reply["message"] = serde_json::json!(message);
        }
    }
    state
        .client
        .reply_permission(&record.session_id, &request_id, &reply)
        .await?;
    let _ = RunService::sync_run(state, &run_id).await;
    Ok(Json(serde_json::json!({ "ok": true })))
}

#[derive(Deserialize, Default)]
struct ReportQuery {
    file: Option<String>,
    download: Option<String>,
    format: Option<String>,
}

async fn get_report(
    State(state): State<AppStateRef>,
    Path((id, kind)): Path<(String, String)>,
    Query(query): Query<ReportQuery>,
) -> Result<Response, ServerError> {
    let record = record_for(&state, &id)?;
    let artifact_kind = parse_artifact_kind(&kind)
        .ok_or_else(|| ServerError::bad_request("tipo de relatório inválido"))?;
    let download = matches!(query.download.as_deref(), Some("1") | Some("true"));
    let name = query.file.as_deref();
    let content = ArtifactManager::read_artifact(&record, artifact_kind, name)?;

    if matches!(artifact_kind, ArtifactKind::Markdown)
        && query.format.as_deref() == Some("html")
        && !download
    {
        let html = sanitize_markdown(&content)?;
        return Ok((
            [
                ("content-type", "text/html; charset=utf-8".to_string()),
                ("x-content-type-options", "nosniff".to_string()),
                (
                    "content-security-policy",
                    "default-src 'none'; style-src 'unsafe-inline'".to_string(),
                ),
            ],
            html,
        )
            .into_response());
    }

    let filename = artifact_filename(artifact_kind, name);
    let content_type = match artifact_kind {
        ArtifactKind::Markdown | ArtifactKind::PatchIndex | ArtifactKind::PatchNote => {
            "text/markdown; charset=utf-8"
        }
        ArtifactKind::Jsonl | ArtifactKind::PatchesJsonl => "application/x-ndjson; charset=utf-8",
        ArtifactKind::Sarif | ArtifactKind::Stamp => "application/json; charset=utf-8",
        ArtifactKind::Patch => "text/x-diff; charset=utf-8",
    };
    let mut headers = axum::http::HeaderMap::new();
    headers.insert(
        axum::http::header::CONTENT_TYPE,
        axum::http::HeaderValue::from_static(content_type),
    );
    headers.insert(
        axum::http::HeaderName::from_static("x-content-type-options"),
        axum::http::HeaderValue::from_static("nosniff"),
    );
    if download {
        if let Ok(value) =
            axum::http::HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
        {
            headers.insert(axum::http::header::CONTENT_DISPOSITION, value);
        }
    }
    Ok((headers, content).into_response())
}

fn artifact_filename(kind: ArtifactKind, name: Option<&str>) -> String {
    let clean = |n: &str| -> String {
        n.chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, 'F' | '.' | '-' | '_'))
            .collect()
    };
    match kind {
        ArtifactKind::Markdown => "OPENCODE-SECURITY-RESULTS.md".into(),
        ArtifactKind::Jsonl => "OPENCODE-SECURITY-RESULTS.jsonl".into(),
        ArtifactKind::Sarif => "OPENCODE-SECURITY-RESULTS.sarif".into(),
        ArtifactKind::Stamp => "review-stamp.json".into(),
        ArtifactKind::PatchIndex => "PATCHES.md".into(),
        ArtifactKind::PatchesJsonl => "patches.jsonl".into(),
        ArtifactKind::Patch => format!("{}.patch", clean(name.unwrap_or("patch"))),
        ArtifactKind::PatchNote => format!("{}.md", clean(name.unwrap_or("patch"))),
    }
}

async fn events_stream(State(state): State<AppStateRef>) -> Result<impl IntoResponse, ServerError> {
    let rx = state.events.subscribe();
    let stream = BroadcastStream::new(rx)
        .filter_map(|result| result.ok())
        .map(|e| {
            Ok::<Event, std::convert::Infallible>(Event::default().json_data(e).unwrap_or_default())
        });
    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}

fn parse_operation(s: &str) -> Option<Operation> {
    match s {
        "repository" => Some(Operation::Repository),
        "changes" => Some(Operation::Changes),
        "dependencies" => Some(Operation::Dependencies),
        "patches" => Some(Operation::Patches),
        "refresh" => Some(Operation::Refresh),
        _ => None,
    }
}

fn parse_state(s: &str) -> Option<RunState> {
    match s {
        "connecting" => Some(RunState::Connecting),
        "awaiting_input" => Some(RunState::AwaitingInput),
        "running" => Some(RunState::Running),
        "succeeded" => Some(RunState::Succeeded),
        "failed" => Some(RunState::Failed),
        "interrupted" => Some(RunState::Interrupted),
        "report_missing" => Some(RunState::ReportMissing),
        _ => None,
    }
}

fn parse_artifact_kind(s: &str) -> Option<ArtifactKind> {
    match s {
        "markdown" => Some(ArtifactKind::Markdown),
        "jsonl" => Some(ArtifactKind::Jsonl),
        "sarif" => Some(ArtifactKind::Sarif),
        "stamp" => Some(ArtifactKind::Stamp),
        "patch-index" => Some(ArtifactKind::PatchIndex),
        "patches-jsonl" => Some(ArtifactKind::PatchesJsonl),
        "patch" => Some(ArtifactKind::Patch),
        "patch-note" => Some(ArtifactKind::PatchNote),
        _ => None,
    }
}

impl IntoResponse for ServerError {
    fn into_response(self) -> Response {
        let status = match &self {
            ServerError::NotFound(_) => StatusCode::NOT_FOUND,
            ServerError::BadRequest(_) | ServerError::ArtifactPath(_) => StatusCode::BAD_REQUEST,
            ServerError::Unauthorized => StatusCode::UNAUTHORIZED,
            ServerError::ArtifactMissing(_) => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        (status, Json(ApiError::from_server_error(&self))).into_response()
    }
}
