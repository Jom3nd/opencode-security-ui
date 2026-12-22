use leptos::prelude::*;

#[component]
pub fn Skeleton(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] width: String,
    #[prop(optional, into)] height: String,
) -> impl IntoView {
    let w = if width.is_empty() {
        "100%".to_string()
    } else {
        width
    };
    let h = if height.is_empty() {
        "1rem".to_string()
    } else {
        height
    };
    view! {
        <div class=format!("skeleton {class}") style=format!("width: {w}; height: {h};") aria-hidden="true"></div>
    }
}
