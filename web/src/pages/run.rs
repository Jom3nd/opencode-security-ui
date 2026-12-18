use leptos::prelude::*;
use leptos_router::*;
use crate::state::AppState;
use crate::api::ApiClient;
use crate::components::terminal_log::TerminalLog;
use crate::components::run_timeline::RunTimeline;
use crate::components::permission_dialog::PermissionDialog;
use crate::components::dynamic_form::DynamicForm;

#[component]
pub fn RunPage() -> impl IntoView {
    let params = use_params_map();
    let state = expect_context::<RwSignal<AppState>>();
    let api = expect_context::<ApiClient>();

    let run_id = move || params.with(|p| p.get("id").cloned().unwrap_or_default());

    view! {
        <div class="run-page">
            <h1 class="page-title">"EXECUÇÃO"</h1>
            <div class="run-header">
                <span class="run-id">{move || run_id.get()}</span>
                <span class="run-state">
                    {move || state.get().current_run.get().map(|r| crate::view_model::ConsoleViewModel::run_state_label(r.state)).unwrap_or("—")}
                </span>
                <button
                    class="btn danger"
                    on:click=move |_| {
                        let id = run_id.get();
                        let api = api.clone();
                        spawn_local(async move {
                            let _ = api.cancel_run(&id).await;
                        });
                    }
                >
                    "INTERROMPER"
                </button>
            </div>
            <RunTimeline />
            <TerminalLog run_id=run_id />
            <PermissionDialog />
            <DynamicForm />
        </div>
    }
}
