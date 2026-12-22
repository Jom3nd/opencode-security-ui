use leptos::prelude::*;

#[component]
pub fn Button(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] disabled: bool,
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] title: String,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=format!("btn {class}")
            disabled=disabled
            title=title
            on:click=move |_| {
                if let Some(cb) = &on_click {
                    cb.run(());
                }
            }
        >
            {children()}
        </button>
    }
}
