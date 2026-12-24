//! Cliente da API same-origin do servidor (§7.2).
//! Todas as requisições vão para o backend Axum local; nada vai direto ao
//! OpenCode do navegador e nenhum token é conhecido pelo WASM.

use opencode_security_shared::{CreateRunRequest, RunRecord};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use wasm_bindgen::JsCast;
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;

#[derive(Debug, Clone, serde::Deserialize)]
pub struct RunsPage {
    pub runs: Vec<RunRecord>,
    #[serde(default)]
    pub next_cursor: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct RunEnvelope {
    run: RunRecord,
}

async fn fetch_raw(
    method: &str,
    path: &str,
    body: Option<String>,
    accept: &str,
) -> Result<String, String> {
    let window = web_sys::window().ok_or("sem window")?;
    let headers = web_sys::Headers::new().map_err(|e| format!("headers: {e:?}"))?;
    headers
        .set("Accept", accept)
        .map_err(|e| format!("header accept: {e:?}"))?;
    if body.is_some() {
        headers
            .set("Content-Type", "application/json")
            .map_err(|e| format!("header content-type: {e:?}"))?;
    }

    let init = web_sys::RequestInit::new();
    init.set_method(method);
    let headers_js: &JsValue = headers.as_ref();
    init.set_headers(headers_js);
    if let Some(b) = body {
        let js = JsValue::from_str(&b);
        init.set_body(&js);
    }
    let req = web_sys::Request::new_with_str_and_init(path, &init)
        .map_err(|e| format!("request: {e:?}"))?;
    let promise = window.fetch_with_request(&req);
    let resp_val = JsFuture::from(promise)
        .await
        .map_err(|e| format!("fetch: {e:?}"))?;
    let resp: web_sys::Response = resp_val
        .dyn_into()
        .map_err(|_| "resposta inválida".to_string())?;
    let status = resp.status();
    let text_promise = resp.text().map_err(|e| format!("text: {e:?}"))?;
    let text = JsFuture::from(text_promise)
        .await
        .map_err(|e| format!("text: {e:?}"))?
        .as_string()
        .unwrap_or_default();
    if !(200..300).contains(&status) {
        let msg = serde_json::from_str::<Value>(&text)
            .ok()
            .and_then(|v| {
                v.get("message")
                    .and_then(|m| m.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| format!("HTTP {status}"));
        return Err(msg);
    }
    Ok(text)
}

async fn request_json<T: DeserializeOwned>(
    method: &str,
    path: &str,
    body: Option<String>,
) -> Result<T, String> {
    let text = fetch_raw(method, path, body, "application/json").await?;
    serde_json::from_str(&text).map_err(|e| format!("resposta inválida: {e}"))
}

async fn get_json(path: &str) -> Result<Value, String> {
    request_json("GET", path, None).await
}

async fn post_json<B: Serialize>(path: &str, body: &B) -> Result<Value, String> {
    let text = serde_json::to_string(body).map_err(|e| format!("serializar: {e}"))?;
    request_json("POST", path, Some(text)).await
}

async fn post_empty_json(path: &str) -> Result<Value, String> {
    request_json("POST", path, None).await
}

pub async fn connection() -> Result<Value, String> {
    get_json("/api/connection").await
}

pub async fn app_update() -> Result<Value, String> {
    get_json("/api/app/update").await
}

pub async fn app_update_execute(download_url: &str) -> Result<Value, String> {
    post_json(
        "/api/app/update/execute",
        &serde_json::json!({ "download_url": download_url }),
    )
    .await
}

pub async fn terminal_info() -> Result<Value, String> {
    get_json("/api/terminal/info").await
}

pub async fn catalog(kind: &str) -> Result<Value, String> {
    get_json(&format!("/api/catalog/{kind}")).await
}

pub async fn catalog_commands(directory: Option<&str>) -> Result<Value, String> {
    let path = match directory.filter(|d| !d.trim().is_empty()) {
        Some(dir) => format!(
            "/api/catalog/commands?directory={}",
            urlencoding::encode(dir)
        ),
        None => "/api/catalog/commands".to_string(),
    };
    get_json(&path).await
}

pub async fn connect_key(integration_id: &str, key: &str) -> Result<Value, String> {
    let path = format!(
        "/api/catalog/integrations/{}/key",
        urlencoding::encode(integration_id)
    );
    post_json(&path, &serde_json::json!({ "key": key })).await
}

pub async fn fs_list(path: &str) -> Result<Value, String> {
    post_json("/api/fs/list", &serde_json::json!({ "path": path })).await
}

pub async fn list_runs(
    query: Option<&str>,
    operation: Option<&str>,
    state: Option<&str>,
    cursor: Option<&str>,
    limit: Option<usize>,
) -> Result<RunsPage, String> {
    let mut params: Vec<String> = Vec::new();
    if let Some(q) = query.filter(|q| !q.is_empty()) {
        params.push(format!("query={}", urlencoding::encode(q)));
    }
    if let Some(o) = operation.filter(|o| !o.is_empty()) {
        params.push(format!("operation={}", urlencoding::encode(o)));
    }
    if let Some(s) = state.filter(|s| !s.is_empty()) {
        params.push(format!("state={}", urlencoding::encode(s)));
    }
    if let Some(c) = cursor.filter(|c| !c.is_empty()) {
        params.push(format!("cursor={}", urlencoding::encode(c)));
    }
    if let Some(l) = limit {
        params.push(format!("limit={l}"));
    }
    let url = if params.is_empty() {
        "/api/runs".to_string()
    } else {
        format!("/api/runs?{}", params.join("&"))
    };
    request_json("GET", &url, None).await
}

pub async fn create_run(req: &CreateRunRequest) -> Result<RunRecord, String> {
    let text = serde_json::to_string(req).map_err(|e| format!("serializar: {e}"))?;
    let env: RunEnvelope = request_json("POST", "/api/runs", Some(text)).await?;
    Ok(env.run)
}

pub async fn get_run(id: &str) -> Result<RunRecord, String> {
    let env: RunEnvelope = request_json(
        "GET",
        &format!("/api/runs/{}", urlencoding::encode(id)),
        None,
    )
    .await?;
    Ok(env.run)
}

pub async fn get_messages(id: &str) -> Result<Value, String> {
    get_json(&format!("/api/runs/{}/messages", urlencoding::encode(id))).await
}

pub async fn cancel_run(id: &str) -> Result<Value, String> {
    post_empty_json(&format!("/api/runs/{}/cancel", urlencoding::encode(id))).await
}

pub async fn get_forms(id: &str) -> Result<Value, String> {
    get_json(&format!("/api/runs/{}/forms", urlencoding::encode(id))).await
}

pub async fn reply_form(run_id: &str, form_id: &str, body: &Value) -> Result<Value, String> {
    post_json(
        &format!(
            "/api/runs/{}/forms/{}/reply",
            urlencoding::encode(run_id),
            urlencoding::encode(form_id)
        ),
        body,
    )
    .await
}

pub async fn get_permissions(id: &str) -> Result<Value, String> {
    get_json(&format!(
        "/api/runs/{}/permissions",
        urlencoding::encode(id)
    ))
    .await
}

pub async fn reply_permission(
    run_id: &str,
    request_id: &str,
    body: &Value,
) -> Result<Value, String> {
    post_json(
        &format!(
            "/api/runs/{}/permissions/{}/reply",
            urlencoding::encode(run_id),
            urlencoding::encode(request_id)
        ),
        body,
    )
    .await
}

/// Lê um artefato textual do run. `kind` é restrito pelo servidor.
pub async fn get_report(
    run_id: &str,
    kind: &str,
    file: Option<&str>,
    download: bool,
) -> Result<String, String> {
    let mut url = format!(
        "/api/runs/{}/report/{}",
        urlencoding::encode(run_id),
        urlencoding::encode(kind)
    );
    let mut sep = '?';
    if let Some(f) = file {
        url.push_str(&format!("{sep}file={}", urlencoding::encode(f)));
        sep = '&';
    }
    if download {
        url.push_str(&format!("{sep}download=1"));
    }
    fetch_raw("GET", &url, None, "*/*").await
}

/// Lê o relatório Markdown já renderizado e sanitizado pelo servidor.
pub async fn get_report_html(run_id: &str) -> Result<String, String> {
    let url = format!(
        "/api/runs/{}/report/markdown?format=html",
        urlencoding::encode(run_id)
    );
    fetch_raw("GET", &url, None, "text/html").await
}

/// URL para download direto de um artefato (mesma origem).
pub fn report_download_url(run_id: &str, kind: &str, file: Option<&str>) -> String {
    let mut url = format!(
        "/api/runs/{}/report/{}?download=1",
        urlencoding::encode(run_id),
        urlencoding::encode(kind)
    );
    if let Some(f) = file {
        url.push_str(&format!("&file={}", urlencoding::encode(f)));
    }
    url
}

/// Assina o SSE same-origin. Retorna o handle para fechar quando a tela sair.
pub fn subscribe_events(on_event: impl Fn(Value) + 'static) -> Option<web_sys::EventSource> {
    let es = web_sys::EventSource::new("/api/events").ok()?;
    let cb = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::MessageEvent)>::new(
        move |ev: web_sys::MessageEvent| {
            let data = ev.data();
            if let Some(text) = data.as_string() {
                if let Ok(value) = serde_json::from_str::<Value>(&text) {
                    on_event(value);
                }
            }
        },
    );
    es.set_onmessage(Some(cb.as_ref().unchecked_ref()));
    cb.forget();
    Some(es)
}
