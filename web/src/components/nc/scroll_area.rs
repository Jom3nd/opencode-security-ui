use leptos::prelude::*;

#[component]
pub fn ScrollArea(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=format!("scroll-area {class}")>
            {children()}
        </div>
    }
}
