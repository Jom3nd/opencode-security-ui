use axum::{
    extract::{Path, State},
    Json,
};
use crate::error::{Result, ServerError};
use crate::http::AppState;

pub async fn list_forms(Path(_id): Path<String>, State(_state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "data": [] })))
}

pub async fn reply_form(
    Path((_run_id, _form_id)): Path<(String, String)>,
    State(_state): State<AppState>,
    Json(_body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "ok": true })))
}

pub async fn list_permissions(Path(_id): Path<String>, State(_state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "data": [] })))
}

pub async fn reply_permission(
    Path((_run_id, _request_id)): Path<(String, String)>,
    State(_state): State<AppState>,
    Json(_body): Json<serde_json::Value>,
) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "ok": true })))
}
