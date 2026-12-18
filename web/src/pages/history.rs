use leptos::prelude::*;
use crate::state::AppState;
use crate::api::ApiClient;
use crate::components::history_table::HistoryTable;

#[component]
pub fn HistoryPage() -> impl IntoView {
    let state = expect_context::<RwSignal<AppState>>();
    let api = expect_context::<ApiClient>();

    let vm = crate::view_model::ConsoleViewModel::new(state, api.clone());

    view! {
        <div class="history-page">
            <h1 class="page-title">"HISTÓRICO"</h1>
            <button
                class="btn secondary"
                on:click=move |_| vm.load_runs(Default::default())
            >
                "ATUALIZAR"
            </button>
            <HistoryTable runs=state.get().runs />
        </div>
    }
}
