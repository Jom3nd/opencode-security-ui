use leptos::prelude::*;

#[component]
pub fn Empty(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=format!("empty {class}")>
            {children()}
        </div>
    }
}
