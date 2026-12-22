use leptos::prelude::*;

#[component]
pub fn RadioGroup(
    #[prop(optional, into)] class: String,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    view! {
        <div class=format!("radio-group {class}") role="radiogroup">
            {children.map(|c| c())}
        </div>
    }
}

#[component]
pub fn RadioItem(
    #[prop(into)] value: String,
    #[prop(into)] checked: Signal<bool>,
    #[prop(optional, into)] name: String,
    #[prop(optional)] on_select: Option<Callback<String>>,
    children: Children,
) -> impl IntoView {
    let v = value.clone();
    view! {
        <label class="radio-item">
            <input
                type="radio"
                name=name
                value=value
                prop:checked=move || checked.get()
                on:change=move |_| {
                    if let Some(cb) = &on_select {
                        cb.run(v.clone());
                    }
                }
            />
            {children()}
        </label>
    }
}
