use leptos::prelude::*;

#[component]
pub fn Tooltip(
    #[prop(optional, into)] content: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <span class=format!("tooltip {class}") title=content>
            {children()}
        </span>
    }
}
