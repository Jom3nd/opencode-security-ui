use leptos::prelude::*;

#[component]
pub fn Tabs(#[prop(optional, into)] class: String, children: Children) -> impl IntoView {
    view! {
        <div class=format!("tabs {class}")>
            {children()}
        </div>
    }
}

#[component]
pub fn Tab(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] active: MaybeProp<bool>,
    #[prop(optional)] on_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=move || {
                if active.get().unwrap_or(false) {
                    format!("tab-btn active {class}")
                } else {
                    format!("tab-btn {class}")
                }
            }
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

#[component]
pub fn TabPanel(
    #[prop(optional, into)] class: String,
    #[prop(optional, into)] active: MaybeProp<bool>,
    children: ChildrenFn,
) -> impl IntoView {
    let class = StoredValue::new(class);
    let children = StoredValue::new_local(children);
    view! {
        <Show when=move || active.get().unwrap_or(true)>
            <div class=format!("tab-panel {}", class.get_value())>
                {children.with_value(|c| c())}
            </div>
        </Show>
    }
}
