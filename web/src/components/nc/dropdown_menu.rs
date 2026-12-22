use leptos::prelude::*;

#[component]
pub fn DropdownMenu(
    #[prop(optional)] trigger: Option<Children>,
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let is_open = move || open.get().unwrap_or(false);
    let class = StoredValue::new(class);
    let children = StoredValue::new_local(children);
    view! {
        <div class="dropdown-wrapper">
            {trigger.map(|c| c())}
            <Show when=is_open>
                <div class=format!("dropdown-menu {}", class.get_value())>
                    {children.with_value(|c| c())}
                </div>
            </Show>
        </div>
    }
}

#[component]
pub fn DropdownItem(
    #[prop(optional)] on_click: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            type="button"
            class=format!("dropdown-item {class}")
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
