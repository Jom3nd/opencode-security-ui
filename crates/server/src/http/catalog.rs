use axum::{
    extract::{Path, State},
    Json,
};
use crate::error::{Result, ServerError};
use crate::http::AppState;
use opencode_security_shared::CreateRunRequest;

pub async fn catalog(State(_state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({
        "integrations": [],
        "providers": [],
        "models": [],
        "commands": []
    })))
}

pub async fn connect_key(
    Path(id): Path<String>,
    State(state): State<AppState>,
    Json(body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>> {
    let key = body.get("key").and_then(|v| v.as_str()).ok_or_else(|| ServerError::Invalid("chave ausente".into()))?;
    let _ = state.run_service.opencode.connect_key(&id, key).await?;
    Ok(Json(serde_json::json!({ "connected": true })))
}

pub async fn fs_list(State(_state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "data": [] })))
}
