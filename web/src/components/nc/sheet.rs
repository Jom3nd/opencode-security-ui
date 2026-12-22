use leptos::prelude::*;

#[component]
pub fn Sheet(
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] on_close: Option<Callback<()>>,
    #[prop(optional, into)] title: String,
    #[prop(optional, into)] class: String,
    children: ChildrenFn,
) -> impl IntoView {
    let is_open = move || open.get().unwrap_or(false);
    let title = StoredValue::new(title);
    let class = StoredValue::new(class);
    let children = StoredValue::new_local(children);
    view! {
        <Show when=is_open>
            <div class="sheet-overlay" role="dialog" aria-modal="true" aria-label=title.get_value()>
                <div class="sheet-backdrop" on:click=move |_| {
                    if let Some(cb) = &on_close {
                        cb.run(());
                    }
                }></div>
                <aside class=format!("sheet-panel {}", class.get_value())>
                    <div class="sheet-header">
                        <h2>{title.get_value()}</h2>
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
                    <div class="sheet-body">
                        {children.with_value(|c| c())}
                    </div>
                </aside>
            </div>
        </Show>
    }
}
