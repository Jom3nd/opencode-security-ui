//! Verificação e execução de atualização do aplicativo.
//! Manifest (JSON) lido de `UPDATE_MANIFEST_URL` (env) ou da URL padrão do repositório.
//! Exemplo: { "version": "0.2.1", "download_url": "https://.../setup.exe", "mandatory": false }
//! O navegador apenas chama os endpoints same-origin; o download/execução roda no servidor local.

use crate::AppStateRef;
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::{get, post},
};
use serde::Deserialize;
use serde_json::Value;
use std::process::Command;
use tokio::task::spawn_blocking;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_MANIFEST_URL: &str =
    "https://raw.githubusercontent.com/Jom3nd/opencode-security-ui/master/update-manifest.json";

#[derive(Debug, Clone, serde::Serialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub available: bool,
    pub latest_version: Option<String>,
    pub download_url: Option<String>,
    pub mandatory: bool,
}

#[derive(Debug, Deserialize)]
pub struct UpdateQuery {
    #[allow(dead_code)]
    manifest_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ExecuteBody {
    pub download_url: String,
}

pub async fn check(
    State(_state): State<AppStateRef>,
    Query(query): Query<UpdateQuery>,
) -> Json<UpdateInfo> {
    let manifest_url = query
        .manifest_url
        .or_else(|| std::env::var("UPDATE_MANIFEST_URL").ok())
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_MANIFEST_URL.to_string());

    let mut info = UpdateInfo {
        current_version: APP_VERSION.to_string(),
        available: false,
        latest_version: None,
        download_url: None,
        mandatory: false,
    };

    if manifest_url.is_empty() {
        return Json(info);
    }

    let manifest = spawn_blocking(move || {
        let body = ureq::get(&manifest_url)
            .call()
            .map_err(|e| format!("manifest: {e:?}"))?
            .into_string()
            .map_err(|e| format!("manifest read: {e:?}"))?;
        serde_json::from_str::<Value>(&body).map_err(|e| format!("manifest json: {e}"))
    })
    .await
    .unwrap_or_else(|e| Err(format!("task: {e}")));

    if let Ok(data) = manifest {
        let latest = data
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let url = data
            .get("download_url")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let mandatory = data
            .get("mandatory")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if !latest.is_empty() {
            info.latest_version = Some(latest.clone());
            info.download_url = url;
            info.mandatory = mandatory;
            info.available = version_newer(&latest, APP_VERSION);
        }
    } else if let Err(e) = manifest {
        eprintln!("verificação de atualização falhou: {e}");
    }

    Json(info)
}

pub async fn execute(
    State(_state): State<AppStateRef>,
    Json(body): Json<ExecuteBody>,
) -> Result<Json<Value>, axum::http::StatusCode> {
    let url = body.download_url;
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(axum::http::StatusCode::BAD_REQUEST);
    }
    let _ = spawn_blocking(move || {
        if let Err(e) = download_and_install(&url) {
            eprintln!("atualização: {e}");
        }
        std::process::exit(0);
    })
    .await;
    Ok(Json(serde_json::json!({ "status": "started" })))
}

fn download_and_install(url: &str) -> Result<(), String> {
    let resp = ureq::get(url)
        .call()
        .map_err(|e| format!("download: {e:?}"))?;
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut resp.into_reader(), &mut bytes)
        .map_err(|e| format!("read: {e}"))?;
    let tmp = std::env::temp_dir().join("opencode-security-update.exe");
    std::fs::write(&tmp, &bytes).map_err(|e| format!("write: {e}"))?;
    let status = Command::new(&tmp)
        .arg("/S")
        .status()
        .map_err(|e| format!("executar instalador: {e}"))?;
    if !status.success() {
        return Err(format!("instalador retornou {status}"));
    }
    Ok(())
}

fn version_newer(candidate: &str, current: &str) -> bool {
    let mut a = candidate.split('.').filter_map(|p| p.parse::<u64>().ok());
    let mut b = current.split('.').filter_map(|p| p.parse::<u64>().ok());
    loop {
        match (a.next(), b.next()) {
            (Some(x), Some(y)) => {
                if x != y {
                    return x > y;
                }
            }
            (Some(x), None) => return x > 0,
            (None, Some(_)) => return false,
            (None, None) => return false,
        }
    }
}

pub fn routes() -> Router<AppStateRef> {
    Router::new()
        .route("/api/app/update", get(check))
        .route("/api/app/update/execute", post(execute))
}
