use leptos::prelude::*;

#[component]
pub fn Dialog(
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional, into)] title: String,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let is_open = move || open.get().unwrap_or(false);
    let title = StoredValue::new(title);
    let class = StoredValue::new(class);
    let children = StoredValue::new_local(children);
    view! {
        <Show when=is_open>
            <div class="dialog-overlay" role="dialog" aria-modal="true" aria-label=title.get_value()>
                <div class="dialog-backdrop" on:click=move |_| {
                    if let Some(cb) = &on_close {
                        cb.run(());
                    }
                }></div>
                <div class=format!("dialog {}", class.get_value())>
                    <div class="dialog-header">
                        <h3>{title.get_value()}</h3>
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
                    </div>
                    {children.with_value(|c| c())}
                </div>
            </div>
        </Show>
    }
}
