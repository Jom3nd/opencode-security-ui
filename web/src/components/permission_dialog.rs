//! Diálogo de permissão pendente (`once`, `always` com confirmação dupla, `reject`).

use crate::components::nc::{Alert, Button, Dialog};
use crate::view_model::PendingPermission;
use leptos::prelude::*;

#[component]
pub fn PermissionDialog(
    permission: Signal<Option<PendingPermission>>,
    on_decide: Callback<(String, String)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let confirm_always = RwSignal::new(false);

    let decide = move |decision: &'static str| {
        if let Some(p) = permission.get() {
            confirm_always.set(false);
            on_decide.run((p.request_id, decision.to_string()));
        }
    };

    view! {
        <Dialog
            open=Signal::derive(move || permission.get().is_some())
            title="PERMISSÃO PENDENTE"
            on_close=Callback::new(move |_: ()| {
                confirm_always.set(false);
                on_close.run(());
            })
        >
            {move || permission.get().map(|p| view! {
                <div>
                    <div class="kv-row">
                        <span class="kv-key">"AÇÃO"</span>
                        <span class="kv-val mono">{p.action}</span>
                    </div>
                    <div class="kv-row">
                        <span class="kv-key">"ESCOPO"</span>
                        <span class="kv-val mono">{p.scope}</span>
                    </div>

                    <Show when=move || confirm_always.get()>
                        <div style="margin-top:0.75rem;">
                            <Alert variant="warn">
                                "Confirmar 'SEMPRE' autorizará esta ação automaticamente nas próximas solicitações desta sessão."
                            </Alert>
                        </div>
                    </Show>

                    <div class="dialog-actions" style="margin-top:1rem;">
                        <Button
                            class="danger"
                            on_click=Callback::new(move |_: ()| decide("reject"))
                        >
                            "REJEITAR"
                        </Button>
                        <Button
                            class="primary"
                            on_click=Callback::new(move |_: ()| decide("once"))
                        >
                            "PERMITIR UMA VEZ"
                        </Button>
                        {move || if confirm_always.get() {
                            view! {
                                <Button
                                    class="warn"
                                    on_click=Callback::new(move |_: ()| decide("always"))
                                >
                                    "CONFIRMAR SEMPRE"
                                </Button>
                            }.into_any()
                        } else {
                            view! {
                                <Button
                                    on_click=Callback::new(move |_: ()| confirm_always.set(true))
                                >
                                    "SEMPRE…"
                                </Button>
                            }.into_any()
                        }}
                    </div>
                </div>
            })}
        </Dialog>
    }
}
