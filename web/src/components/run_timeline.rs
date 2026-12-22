//! Timeline de etapas baseada exclusivamente nos estados observados do servidor.

use crate::view_model::timeline_for_state;
use leptos::prelude::*;
use opencode_security_shared::RunState;

#[component]
pub fn RunTimeline(state: Signal<RunState>) -> impl IntoView {
    view! {
        <div class="timeline" aria-label="Linha do tempo da execução">
            {move || timeline_for_state(state.get()).into_iter().map(|step| {
                let cls = format!("timeline-step {}", step.status);
                let marker = match step.status {
                    "done" => "✓",
                    "active" => "●",
                    "error" => "!",
                    _ => "○",
                };
                view! {
                    <div class=cls>
                        <span class="step-marker">{marker}</span>
                        <span class="step-label">{step.label}</span>
                    </div>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}
