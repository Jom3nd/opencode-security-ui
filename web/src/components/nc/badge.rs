use leptos::prelude::*;

#[component]
pub fn Badge(
    #[prop(optional, into)] variant: String,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <span class=format!("badge {variant} {class}")>
            {children()}
        </span>
    }
}
