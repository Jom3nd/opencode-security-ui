use leptos::prelude::*;

#[component]
pub fn Progress(
    #[prop(optional)] value: f64,
    #[prop(optional)] max: f64,
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] label: String,
) -> impl IntoView {
    let m = if max <= 0.0 { 100.0 } else { max };
    view! {
        <progress class=format!("progress {class}") value=value max=m aria-label=label></progress>
    }
}
