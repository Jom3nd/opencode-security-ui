use leptos::prelude::*;

#[component]
pub fn Spinner(#[prop(optional, into)] class: String) -> impl IntoView {
    view! {
        <div class=format!("spinner {class}") role="status" aria-label="carregando"></div>
    }
}
