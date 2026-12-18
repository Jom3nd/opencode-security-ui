use leptos::prelude::*;
use crate::state::{AppState, RunFormModel};
use crate::api::ApiClient;
use crate::components::operation_selector::OperationSelector;
use crate::components::run_form::RunForm;
use crate::components::directory_picker::DirectoryPicker;
use crate::components::prerequisites::Prerequisites;

#[component]
pub fn ConsolePage() -> impl IntoView {
    let state = expect_context::<RwSignal<AppState>>();
    let api = expect_context::<ApiClient>();

    let model = RwSignal::new(RunFormModel::default());
    let operation = RwSignal::new(opencode_security_shared::Operation::Repository);

    let submit = move |_| {
        let m = model.get();
        let vm = crate::view_model::ConsoleViewModel::new(state, api.clone());
        vm.submit_run(m);
    };

    view! {
        <div class="console-page">
            <h1 class="page-title">"OPENCODE // SECURITY"</h1>
            <p class="lead">
                "Escolha a revisão de segurança, informe o alvo e execute. Nada é aplicado automaticamente."
            </p>

            <OperationSelector operation=operation />

            <div class="console-card">
                <RunForm model=model operation=operation />
                <DirectoryPicker />
                <Prerequisites />
            </div>

            <button class="btn primary large" on:click=submit>
                "EXECUTAR SCAN_"
            </button>

            {move || state.get().error.get().map(|e| view! {
                <div class="error-banner">{format!("ERRO: {}", e)}</div>
            })}
        </div>
    }
}
