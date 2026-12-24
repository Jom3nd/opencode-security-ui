//! Estado reativo da aplicação (CSR), rotas e modelo do formulário de execução.

use leptos::prelude::*;
use opencode_security_shared::{CreateRunRequest, Effort, Operation, PatchSelection};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Console,
    History,
    Terminal,
    Run(String),
    RunReport(String),
}

/// Interpreta o pathname do navegador em uma rota da aplicação.
pub fn parse_route(path: &str) -> Route {
    let path = path.trim_end_matches('/');
    if path == "/history" {
        return Route::History;
    }
    if path == "/terminal" {
        return Route::Terminal;
    }
    if let Some(rest) = path.strip_prefix("/runs/") {
        let mut parts = rest.split('/');
        let id = parts.next().unwrap_or("");
        if !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            match parts.next() {
                Some("report") if parts.next().is_none() => {
                    return Route::RunReport(id.to_string());
                }
                None => return Route::Run(id.to_string()),
                _ => {}
            }
        }
    }
    Route::Console
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct VisualPreferences {
    pub scanlines: bool,
    pub reduced_motion: bool,
}

/// Lê um booleano salvo ("1"/"0") com default seguro. Qualquer valor desconhecido
/// cai no default. Apenas chaves visuais conhecidas são lidas/gravadas.
pub fn parse_bool_pref(raw: Option<&str>, default: bool) -> bool {
    match raw {
        Some("1") | Some("true") => true,
        Some("0") | Some("false") => false,
        _ => default,
    }
}

pub const PREF_SCANLINES_KEY: &str = "ocsec.pref.scanlines";
pub const PREF_REDUCED_MOTION_KEY: &str = "ocsec.pref.reducedMotion";

#[cfg(target_arch = "wasm32")]
pub fn load_preferences() -> VisualPreferences {
    let storage = web_sys::window().and_then(|w| w.local_storage().ok().flatten());
    let get = |key: &str| -> Option<String> {
        storage
            .as_ref()
            .and_then(|s| s.get_item(key).ok().flatten())
    };
    let system_reduced = web_sys::window()
        .and_then(|w| {
            w.match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
        })
        .map(|mq| mq.matches())
        .unwrap_or(false);
    VisualPreferences {
        scanlines: parse_bool_pref(get(PREF_SCANLINES_KEY).as_deref(), true),
        reduced_motion: parse_bool_pref(get(PREF_REDUCED_MOTION_KEY).as_deref(), system_reduced),
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn load_preferences() -> VisualPreferences {
    VisualPreferences {
        scanlines: true,
        reduced_motion: false,
    }
}

#[cfg(target_arch = "wasm32")]
pub fn save_preferences(prefs: &VisualPreferences) {
    if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(PREF_SCANLINES_KEY, if prefs.scanlines { "1" } else { "0" });
        let _ = storage.set_item(
            PREF_REDUCED_MOTION_KEY,
            if prefs.reduced_motion { "1" } else { "0" },
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn save_preferences(_prefs: &VisualPreferences) {}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ConnectionState {
    pub connected: bool,
    pub url: String,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdateStatus {
    pub available: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub download_url: Option<String>,
    pub mandatory: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModelOption {
    pub id: String,
    pub name: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IntegrationOption {
    pub id: String,
    pub name: String,
    pub connected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    pub commands: Vec<String>,
    pub models: Vec<ModelOption>,
    pub integrations: Vec<IntegrationOption>,
    pub providers: Vec<String>,
    pub commands_loaded: bool,
}

/// Estado global reativo (fornecido via context).
#[derive(Clone, Copy)]
pub struct AppState {
    pub connection: RwSignal<ConnectionState>,
    pub catalog: RwSignal<Catalog>,
    pub prefs: RwSignal<VisualPreferences>,
    pub error: RwSignal<Option<String>>,
    pub update: RwSignal<UpdateStatus>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            connection: RwSignal::new(ConnectionState::default()),
            catalog: RwSignal::new(Catalog::default()),
            prefs: RwSignal::new(load_preferences()),
            error: RwSignal::new(None),
            update: RwSignal::new(UpdateStatus::default()),
        }
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn provide_app_state() -> AppState {
    let state = AppState::new();
    provide_context(state);
    state
}

pub fn use_app_state() -> AppState {
    expect_context::<AppState>()
}

#[derive(Clone, Copy)]
pub struct RouteState {
    pub route: RwSignal<Route>,
}

pub fn provide_route_state() -> RouteState {
    let initial = current_pathname();
    let rs = RouteState {
        route: RwSignal::new(parse_route(&initial)),
    };
    provide_context(rs);
    rs
}

pub fn use_route_state() -> RouteState {
    expect_context::<RouteState>()
}

#[cfg(target_arch = "wasm32")]
pub fn current_pathname() -> String {
    web_sys::window()
        .and_then(|w| w.location().pathname().ok())
        .unwrap_or_else(|| "/".to_string())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_pathname() -> String {
    "/".to_string()
}

/// Navega para um path interno (history.pushState + atualização do sinal).
#[cfg(target_arch = "wasm32")]
pub fn navigate(path: &str) {
    if let Some(win) = web_sys::window() {
        let _ = win
            .history()
            .and_then(|h| h.push_state_with_url(&wasm_bindgen::JsValue::NULL, "", Some(path)));
        if let Some(rs) = use_context::<RouteState>() {
            rs.route.set(parse_route(path));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn navigate(path: &str) {
    if let Some(rs) = use_context::<RouteState>() {
        rs.route.set(parse_route(path));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PatchMode {
    All,
    High,
    Ids,
}

/// Modelo do formulário de execução (§8.2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunFormModel {
    pub operation: Operation,
    pub directory: String,
    pub area: String,
    pub reference: String,
    pub effort: Effort,
    pub patch_mode: PatchMode,
    pub patch_ids: String,
    pub report_directory: String,
    pub model: String,
    pub network_ack: bool,
}

impl Default for RunFormModel {
    fn default() -> Self {
        Self {
            operation: Operation::Repository,
            directory: String::new(),
            area: String::new(),
            reference: String::new(),
            effort: Effort::Medium,
            patch_mode: PatchMode::All,
            patch_ids: String::new(),
            report_directory: String::new(),
            model: String::new(),
            network_ack: false,
        }
    }
}

impl RunFormModel {
    pub fn show_area(&self) -> bool {
        matches!(self.operation, Operation::Repository)
    }
    pub fn show_reference(&self) -> bool {
        matches!(self.operation, Operation::Changes)
    }
    pub fn show_effort(&self) -> bool {
        self.operation.accepts_effort()
    }
    pub fn show_patch_fields(&self) -> bool {
        matches!(self.operation, Operation::Patches)
    }
    pub fn requires_network_ack(&self) -> bool {
        matches!(self.operation, Operation::Dependencies | Operation::Refresh)
    }
    pub fn patch_ids_valid(&self) -> bool {
        if self.patch_mode != PatchMode::Ids {
            return true;
        }
        let ids: Vec<&str> = self
            .patch_ids
            .split(',')
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect();
        !ids.is_empty()
            && ids.iter().all(|id| {
                id.starts_with('F') && id.len() > 1 && id[1..].chars().all(|c| c.is_ascii_digit())
            })
    }
    pub fn can_submit(&self) -> bool {
        if self.directory.trim().is_empty() {
            return false;
        }
        if self.show_patch_fields()
            && (self.report_directory.trim().is_empty() || !self.patch_ids_valid())
        {
            return false;
        }
        if self.requires_network_ack() && !self.network_ack {
            return false;
        }
        true
    }

    pub fn selection(&self) -> Option<PatchSelection> {
        if !self.show_patch_fields() {
            return None;
        }
        match self.patch_mode {
            PatchMode::All => Some(PatchSelection::All),
            PatchMode::High => Some(PatchSelection::High),
            PatchMode::Ids => {
                let ids: Vec<String> = self
                    .patch_ids
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                Some(PatchSelection::Ids(ids))
            }
        }
    }

    pub fn to_request(&self) -> CreateRunRequest {
        CreateRunRequest {
            directory: self.directory.clone(),
            operation: self.operation,
            area: if self.show_area() && !self.area.trim().is_empty() {
                Some(self.area.clone())
            } else {
                None
            },
            reference: if self.show_reference() && !self.reference.trim().is_empty() {
                Some(self.reference.clone())
            } else {
                None
            },
            effort: if self.show_effort() {
                Some(self.effort)
            } else {
                None
            },
            selection: self.selection(),
            report_directory: if self.show_patch_fields()
                && !self.report_directory.trim().is_empty()
            {
                Some(self.report_directory.clone())
            } else {
                None
            },
            model: if self.model.trim().is_empty() {
                None
            } else {
                Some(self.model.clone())
            },
        }
    }
}

/// Converte o valor JSON de `/api/catalog/commands` em lista de nomes.
pub fn parse_command_names(value: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let push_items = |items: &Vec<Value>, out: &mut Vec<String>| {
        for item in items {
            if let Some(name) = item.as_str().map(|s| s.to_string()).or_else(|| {
                item.get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            }) {
                out.push(name);
            }
        }
    };
    if let Some(arr) = value.as_array() {
        push_items(arr, &mut out);
    } else if let Some(arr) = value.get("commands").and_then(|v| v.as_array()) {
        push_items(arr, &mut out);
    } else if let Some(arr) = value.get("data").and_then(|v| v.as_array()) {
        push_items(arr, &mut out);
    }
    out
}

pub fn parse_models(value: &Value) -> Vec<ModelOption> {
    let mut out = Vec::new();
    let collect = |items: &Vec<Value>, out: &mut Vec<ModelOption>| {
        for item in items {
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .or_else(|| item.as_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                continue;
            }
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&id)
                .to_string();
            let enabled = item
                .get("enabled")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            out.push(ModelOption { id, name, enabled });
        }
    };
    if let Some(arr) = value.as_array() {
        collect(arr, &mut out);
    } else if let Some(arr) = value.get("models").and_then(|v| v.as_array()) {
        collect(arr, &mut out);
    } else if let Some(arr) = value.get("data").and_then(|v| v.as_array()) {
        collect(arr, &mut out);
    }
    out
}

pub fn parse_integrations(value: &Value) -> Vec<IntegrationOption> {
    let mut out = Vec::new();
    let collect = |items: &Vec<Value>, out: &mut Vec<IntegrationOption>| {
        for item in items {
            let id = item
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                continue;
            }
            let name = item
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or(&id)
                .to_string();
            let connected = item
                .get("connected")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            out.push(IntegrationOption {
                id,
                name,
                connected,
            });
        }
    };
    if let Some(arr) = value.as_array() {
        collect(arr, &mut out);
    } else if let Some(arr) = value.get("integrations").and_then(|v| v.as_array()) {
        collect(arr, &mut out);
    } else if let Some(arr) = value.get("data").and_then(|v| v.as_array()) {
        collect(arr, &mut out);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_parsing() {
        assert_eq!(parse_route("/"), Route::Console);
        assert_eq!(parse_route("/history"), Route::History);
        assert_eq!(parse_route("/runs/run-123"), Route::Run("run-123".into()));
        assert_eq!(
            parse_route("/runs/run-123/report"),
            Route::RunReport("run-123".into())
        );
        assert_eq!(parse_route("/runs/../etc"), Route::Console);
    }

    #[test]
    fn preferences_default_safe() {
        assert!(parse_bool_pref(None, true));
        assert!(!parse_bool_pref(None, false));
        assert!(parse_bool_pref(Some("1"), false));
        assert!(!parse_bool_pref(Some("0"), true));
        assert!(parse_bool_pref(Some("garbage"), true));
    }

    #[test]
    fn form_defaults() {
        let m = RunFormModel::default();
        assert_eq!(m.operation, Operation::Repository);
        assert_eq!(m.effort, Effort::Medium);
        assert!(m.show_area());
        assert!(!m.show_reference());
        assert!(!m.requires_network_ack());
        assert!(m.show_effort());
        assert!(!m.can_submit());
    }

    #[test]
    fn form_operation_fields() {
        let mut m = RunFormModel {
            directory: r"C:\Users\João\My Project".into(),
            operation: Operation::Dependencies,
            ..Default::default()
        };
        assert!(m.requires_network_ack());
        assert!(!m.can_submit());
        m.network_ack = true;
        assert!(m.can_submit());
        let req = m.to_request();
        assert_eq!(req.effort, None);
        assert_eq!(req.area, None);
        assert_eq!(req.reference, None);
        assert_eq!(req.selection, None);
        assert_eq!(req.report_directory, None);
        assert_eq!(req.directory, r"C:\Users\João\My Project");
    }

    #[test]
    fn form_patches_requires_report_and_selection() {
        let mut m = RunFormModel {
            directory: r"C:\repo".into(),
            operation: Operation::Patches,
            ..Default::default()
        };
        assert!(!m.can_submit());
        m.report_directory = r"C:\reports\OPENCODE-SECURITY-1".into();
        assert!(m.can_submit());
        m.patch_mode = PatchMode::Ids;
        m.patch_ids = "F1,F2".into();
        assert!(m.can_submit());
        let req = m.to_request();
        assert_eq!(
            req.report_directory.as_deref(),
            Some(r"C:\reports\OPENCODE-SECURITY-1")
        );
        assert_eq!(
            req.selection,
            Some(PatchSelection::Ids(vec!["F1".into(), "F2".into()]))
        );
        assert_eq!(req.effort, Some(Effort::Medium));
        m.patch_ids = "Finding1".into();
        assert!(!m.can_submit());
    }

    #[test]
    fn form_changes_reference_and_effort() {
        let m = RunFormModel {
            directory: r"\\server\share\repo".into(),
            operation: Operation::Changes,
            reference: "main..feature".into(),
            effort: Effort::High,
            ..Default::default()
        };
        let req = m.to_request();
        assert_eq!(req.reference.as_deref(), Some("main..feature"));
        assert_eq!(req.effort, Some(Effort::High));
        assert_eq!(req.area, None);
    }

    #[test]
    fn catalog_parsers() {
        assert_eq!(
            parse_command_names(&serde_json::json!([
                {"name": "opencode-security-scan"},
                {"name": "outro"}
            ])),
            vec!["opencode-security-scan".to_string(), "outro".to_string()]
        );
        let models = parse_models(&serde_json::json!([
            {"id": "m1", "name": "Model 1", "enabled": true},
            {"id": "m2", "name": "Model 2", "enabled": false}
        ]));
        assert_eq!(models.len(), 2);
        assert!(models[0].enabled);
        assert!(!models[1].enabled);
    }
}
