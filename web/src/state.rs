use leptos::prelude::*;
use opencode_security_shared::{
    CreateRunRequest, Effort, Operation, PatchSelection, RunFilter, RunRecord, RunState,
};
use serde_json::Value;
use std::time::SystemTime;

#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub online: RwSignal<bool>,
    pub current_run: RwSignal<Option<RunRecord>>,
    pub runs: RwSignal<Vec<RunRecord>>,
    pub loading: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    pub pending_permission: RwSignal<Option<(String, String, String)>>, // (run_id, request_id, message)
    pub pending_form: RwSignal<Option<(String, String, Vec<Value>)>>, // (run_id, form_id, fields)
    pub visual: RwSignal<VisualPreferences>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct VisualPreferences {
    pub scanlines: bool,
    pub reduced_motion: bool,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            online: RwSignal::new(false),
            current_run: RwSignal::new(None),
            runs: RwSignal::new(Vec::new()),
            loading: RwSignal::new(false),
            error: RwSignal::new(None),
            pending_permission: RwSignal::new(None),
            pending_form: RwSignal::new(None),
            visual: RwSignal::new(VisualPreferences {
                scanlines: true,
                reduced_motion: web_sys::window()
                    .map(|w| w.match_media("(prefers-reduced-motion: reduce)").ok().flatten().map(|m| m.matches()).unwrap_or(false))
                    .unwrap_or(false),
            }),
        }
    }

    pub fn set_error(&self, msg: Option<String>) {
        self.error.set(msg);
    }
}

#[derive(Debug, Clone)]
pub struct RunFormModel {
    pub directory: String,
    pub operation: Operation,
    pub area: String,
    pub reference: String,
    pub effort: Effort,
    pub patch_report: String,
    pub patch_selection: PatchSelection,
    pub model: String,
}

impl Default for RunFormModel {
    fn default() -> Self {
        Self {
            directory: String::new(),
            operation: Operation::Repository,
            area: String::new(),
            reference: String::new(),
            effort: Effort::Medium,
            patch_report: String::new(),
            patch_selection: PatchSelection::All,
            model: String::new(),
        }
    }
}

impl RunFormModel {
    pub fn to_request(&self) -> Result<CreateRunRequest, String> {
        let req = CreateRunRequest {
            directory: self.directory.clone(),
            operation: self.operation,
            area: if self.area.is_empty() { None } else { Some(self.area.clone()) },
            reference: if self.reference.is_empty() { None } else { Some(self.reference.clone()) },
            effort: Some(self.effort),
            patch_selection: match self.operation {
                Operation::Patches => {
                    if self.patch_report.is_empty() {
                        return Err("Selecione um relatório de origem para patches".into());
                    }
                    Some(self.patch_selection.clone())
                }
                _ => None,
            },
            report_directory: if self.patch_report.is_empty() {
                None
            } else {
                Some(self.patch_report.clone())
            },
            model: if self.model.is_empty() { None } else { Some(self.model.clone()) },
        };
        req.validate_directory().map_err(|e| e.to_string())?;
        Ok(req)
    }
}
