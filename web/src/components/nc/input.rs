use leptos::prelude::*;

#[component]
pub fn Input(
    #[prop(optional, into)] id: String,
    #[prop(optional, into)] class: String,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional, into)] input_type: String,
    #[prop(optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    let ty = if input_type.is_empty() {
        "text".to_string()
    } else {
        input_type
    };
    view! {
        <input
            class=format!("input {class}")
            id=id
            type=ty
            placeholder=placeholder
            disabled=move || disabled.get().unwrap_or(false)
            prop:value=move || value.get()
            on:input=move |ev| {
                if let Some(cb) = &on_input {
                    cb.run(event_target_value(&ev));
                }
            }
        />
    }
}
