use leptos::prelude::*;
use crate::state::AppState;

#[component]
pub fn ConnectionStatus() -> impl IntoView {
    let state = expect_context::<RwSignal<AppState>>();
    let online = move || state.get().online.get();

    view! {
        <div class="status-pill" class:online=online>
            <span class="dot"></span>
            <span class="text">
                {move || if online() { "SYSTEM: ONLINE" } else { "SYSTEM: OFFLINE" }}
            </span>
        </div>
    }
}
