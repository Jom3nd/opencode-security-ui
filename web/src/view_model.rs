use crate::state::{AppState, RunFormModel, VisualPreferences};
use crate::api::ApiClient;
use leptos::prelude::*;
use opencode_security_shared::{RunFilter, RunState};

pub struct ConsoleViewModel {
    state: RwSignal<AppState>,
    api: ApiClient,
}

impl ConsoleViewModel {
    pub fn new(state: RwSignal<AppState>, api: ApiClient) -> Self {
        Self { state, api }
    }

    pub fn state(&self) -> RwSignal<AppState> {
        self.state
    }

    pub fn api(&self) -> &ApiClient {
        &self.api
    }

    pub fn submit_run(&self, model: RunFormModel) {
        let api = self.api.clone();
        let state = self.state;
        spawn_local(async move {
            state.update(|s| { s.loading.set(true); s.error.set(None); });
            match model.to_request() {
                Ok(req) => match api.create_run(&req).await {
                    Ok(resp) => {
                        state.update(|s| {
                            s.loading.set(false);
                            s.current_run.set(Some(resp.run.clone()));
                            s.runs.update(|runs| runs.insert(0, resp.run));
                        });
                    }
                    Err(e) => {
                        state.update(|s| {
                            s.loading.set(false);
                            s.error.set(Some(e.to_string()));
                        });
                    }
                },
                Err(e) => {
                    state.update(|s| {
                        s.loading.set(false);
                        s.error.set(Some(e));
                    });
                }
            }
        });
    }

    pub fn load_runs(&self, filter: RunFilter) {
        let api = self.api.clone();
        let state = self.state;
        spawn_local(async move {
            state.update(|s| { s.loading.set(true); });
            match api.list_runs(&filter).await {
                Ok(resp) => {
                    state.update(|s| {
                        s.loading.set(false);
                        s.runs.set(resp.runs);
                    });
                }
                Err(e) => {
                    state.update(|s| {
                        s.loading.set(false);
                        s.error.set(Some(e.to_string()));
                    });
                }
            }
        });
    }

    pub fn toggle_visual(&self, scanlines: bool, reduced_motion: bool) {
        self.state.update(|s| {
            s.visual.update(|v| {
                v.scanlines = scanlines;
                v.reduced_motion = reduced_motion;
            });
        });
    }

    pub fn run_state_label(state: RunState) -> &'static str {
        match state {
            RunState::Draft => "RASCUNHO",
            RunState::Connecting => "CONECTANDO",
            RunState::AwaitingInput => "AGUARDANDO ENTRADA",
            RunState::Running => "EXECUTANDO",
            RunState::Succeeded => "CONCLUÍDO",
            RunState::Failed => "FALHA",
            RunState::Interrupted => "INTERRUPIDO",
            RunState::ReportMissing => "SEM RELATÓRIO",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use opencode_security_shared::{CreateRunRequest, Operation, PatchSelection};

    #[test]
    fn form_model_preserves_windows_directory() {
        let model = RunFormModel {
            directory: r#"C:\Users\João\My Project"#.to_string(),
            operation: Operation::Repository,
            area: "area".to_string(),
            reference: String::new(),
            effort: opencode_security_shared::Effort::Medium,
            patch_report: String::new(),
            patch_selection: PatchSelection::All,
            model: String::new(),
        };
        let req = model.to_request().unwrap();
        assert_eq!(req.directory, r#"C:\Users\João\My Project"#);
        assert_eq!(req.area.as_deref(), Some("area"));
    }

    #[test]
    fn patch_requires_report_before_selection() {
        let model = RunFormModel {
            directory: "/repo".to_string(),
            operation: Operation::Patches,
            area: String::new(),
            reference: String::new(),
            effort: opencode_security_shared::Effort::Medium,
            patch_report: String::new(),
            patch_selection: PatchSelection::All,
            model: String::new(),
        };
        assert!(model.to_request().is_err());

        let model = RunFormModel {
            directory: "/repo".to_string(),
            operation: Operation::Patches,
            area: String::new(),
            reference: String::new(),
            effort: opencode_security_shared::Effort::Medium,
            patch_report: "OPENCODE-SECURITY-20260101".to_string(),
            patch_selection: PatchSelection::Ids(vec!["F1".into()]),
            model: String::new(),
        };
        let req = model.to_request().unwrap();
        assert_eq!(req.report_directory.as_deref(), Some("OPENCODE-SECURITY-20260101"));
        assert!(matches!(req.patch_selection, Some(PatchSelection::Ids(_))));
    }

    #[test]
    fn create_run_request_command_spec() {
        let req = CreateRunRequest {
            directory: "/repo".to_string(),
            operation: Operation::Repository,
            area: Some("lib".to_string()),
            reference: None,
            effort: None,
            patch_selection: None,
            report_directory: None,
            model: None,
        };
        let spec = req.command_spec().unwrap();
        assert_eq!(spec.name, "opencode-security-scan");
        assert_eq!(spec.text, "lib");
        assert_eq!(spec.effort, Some(opencode_security_shared::Effort::Medium));
    }
}
