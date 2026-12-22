use leptos::prelude::*;

#[component]
pub fn Code(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <code class=format!("code {class}")>
            {children()}
        </code>
    }
}
