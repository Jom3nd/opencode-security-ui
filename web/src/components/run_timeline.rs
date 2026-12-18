use leptos::prelude::*;

#[component]
pub fn RunTimeline() -> impl IntoView {
    let steps = ["conectar", "enviar comando", "aguardar execução", "colher relatório"];

    view! {
        <div class="timeline">
            {steps.into_iter().map(|s| view! {
                <div class="timeline-step">
                    <div class="step-marker">"●"</div>
                    <div class="step-label">{s}</div>
                </div>
            }).collect::<Vec<_>>()}
        </div>
    }
}
