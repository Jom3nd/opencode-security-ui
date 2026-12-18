use leptos::prelude::*;
use leptos_router::*;
use crate::state::AppState;
use crate::api::ApiClient;
use crate::components::report_view::ReportView;
use crate::components::patch_list::PatchList;

#[component]
pub fn ReportPage() -> impl IntoView {
    let params = use_params_map();
    let state = expect_context::<RwSignal<AppState>>();
    let api = expect_context::<ApiClient>();

    let run_id = move || params.with(|p| p.get("id").cloned().unwrap_or_default());

    view! {
        <div class="report-page">
            <h1 class="page-title">"RELATÓRIO"</h1>
            <span class="run-id">{move || run_id.get()}</span>
            <ReportView run_id=run_id />
            <PatchList run_id=run_id />
        </div>
    }
}
