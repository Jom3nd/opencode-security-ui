use leptos::prelude::*;

#[component]
pub fn Label(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] r#for: String,
    children: Children,
) -> impl IntoView {
    view! {
        <label class=format!("label {class}") for=r#for>
            {children()}
        </label>
    }
}
