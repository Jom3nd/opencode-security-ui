use leptos::prelude::*;

#[component]
pub fn Drawer(
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let is_open = move || open.get().unwrap_or(false);
    let class = StoredValue::new(class);
    let children = StoredValue::new_local(children);
    view! {
        <Show when=is_open>
            <div class="drawer-overlay">
                <div class="drawer-backdrop" on:click=move |_| {
                    if let Some(cb) = &on_close {
                        cb.run(());
                    }
                }></div>
                <div class=format!("drawer {}", class.get_value())>
                    <button
                        type="button"
                        class="btn ghost small"
                        on:click=move |_| {
                            if let Some(cb) = &on_close {
                                cb.run(());
                            }
                        }
                    >
                        "FECHAR"
                    </button>
                    {children.with_value(|c| c())}
                </div>
            </div>
        </Show>
    }
}
