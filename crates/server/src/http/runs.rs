use axum::{
    extract::{Path, State},
    Json,
};
use crate::error::{Result, ServerError};
use crate::http::AppState;
use opencode_security_shared::{CreateRunRequest, RunFilter};

pub async fn list_runs(State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    let _filter: RunFilter = serde_json::from_value(serde_json::Value::Null).unwrap();
    let runs = state.run_service.list_runs(&filter_from_query()).await?;
    Ok(Json(serde_json::json!({ "runs": runs })))
}

pub async fn create_run(
    State(state): State<AppState>,
    Json(req): Json<CreateRunRequest>,
) -> Result<Json<serde_json::Value>> {
    let run = state.run_service.create_run(req).await?;
    Ok(Json(serde_json::json!({ "run": run })))
}

pub async fn get_run(Path(id): Path<String>, State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    let run = state.run_service.sync_run(&id).await?;
    Ok(Json(serde_json::json!({ "run": run })))
}

pub async fn cancel_run(Path(id): Path<String>, State(state): State<AppState>) -> Result<Json<serde_json::Value>> {
    let run = state.run_service.cancel_run(&id).await?;
    Ok(Json(serde_json::json!({ "run": run })))
}

pub async fn messages(Path(_id): Path<String>, State(_state): State<AppState>) -> Result<Json<serde_json::Value>> {
    Ok(Json(serde_json::json!({ "messages": [] })))
}

pub async fn report(
    Path((_id, _kind)): Path<(String, String)>,
    State(_state): State<AppState>,
) -> Result<Json<serde_json::Value>> {
    Err(ServerError::NotFound("relatório não disponível".into()))
}

fn filter_from_query() -> RunFilter {
    RunFilter {
        query: None,
        operation: None,
        state: None,
        cursor: None,
        limit: Some(50),
    }
}
