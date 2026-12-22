use leptos::prelude::*;

#[component]
pub fn Alert(
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    let v = if variant.is_empty() {
        "info".to_string()
    } else {
        variant
    };
    view! {
        <div class=format!("alert {v} {class}") role="status">
            {children()}
        </div>
    }
}
