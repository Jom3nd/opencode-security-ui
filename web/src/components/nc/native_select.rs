use leptos::prelude::*;

#[component]
pub fn NativeSelect(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] value: MaybeProp<String>,
    #[prop(optional)] on_change: Option<Callback<String>>,
    #[prop(optional)] disabled: MaybeProp<bool>,
    children: Children,
) -> impl IntoView {
    view! {
        <select
            class=format!("input native-select {class}")
            disabled=move || disabled.get().unwrap_or(false)
            prop:value=move || value.get().unwrap_or_default()
            on:change=move |ev| {
                if let Some(cb) = &on_change {
                    cb.run(event_target_value(&ev));
                }
            }
        >
            {children()}
        </select>
    }
}
