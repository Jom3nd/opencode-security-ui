use leptos::prelude::*;

#[component]
pub fn Toast(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=format!("toast {class}") role="status" aria-live="polite">
            {children()}
        </div>
    }
}
