use leptos::prelude::*;

#[component]
pub fn Textarea(
    #[prop(optional, into)] id: String,
    #[prop(optional, into)] class: String,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] placeholder: String,
    #[prop(optional)] disabled: MaybeProp<bool>,
    #[prop(optional)] on_input: Option<Callback<String>>,
) -> impl IntoView {
    view! {
        <textarea
            class=format!("input {class}")
            id=id
            placeholder=placeholder
            disabled=move || disabled.get().unwrap_or(false)
            prop:value=move || value.get()
            on:input=move |ev| {
                if let Some(cb) = &on_input {
                    cb.run(event_target_value(&ev));
                }
            }
        ></textarea>
    }
}
