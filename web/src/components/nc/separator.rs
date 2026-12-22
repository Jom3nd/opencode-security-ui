use leptos::prelude::*;

#[component]
pub fn Separator(#[prop(optional, into)] class: String) -> impl IntoView {
    view! { <hr class=format!("separator {class}") /> }
}
