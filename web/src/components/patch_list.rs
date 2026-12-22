//! Lista de patches sugeridos (sempre UNTESTED, somente leitura/download).

use crate::api;
use crate::components::nc::{Alert, Badge, Button, Empty};
use crate::view_model::PatchItem;
use leptos::prelude::*;

#[component]
pub fn PatchList(
    run_id: Signal<String>,
    patches: Signal<Vec<PatchItem>>,
    on_view_patch: Callback<String>,
) -> impl IntoView {
    view! {
        <div>
            <Alert variant="warn">
                "Patches são gerados por revisão estática de agentes e estão sempre marcados como UNTESTED. Esta aplicação nunca aplica patches automaticamente."
            </Alert>
            <div style="margin-top:0.75rem;">
                {move || {
                    let items = patches.get();
                    if items.is_empty() {
                        view! { <Empty>"Nenhum patch disponível para esta execução."</Empty> }.into_any()
                    } else {
                        let rid = run_id.get();
                        view! {
                            <div class="table-wrap">
                                <table class="security-table">
                                    <thead>
                                        <tr>
                                            <th>"ID"</th>
                                            <th>"STATUS"</th>
                                            <th>"ARQUIVO"</th>
                                            <th>"RESUMO"</th>
                                            <th>"AÇÕES"</th>
                                        </tr>
                                    </thead>
                                    <tbody>
                                        {items.into_iter().map(|p| {
                                            let id_view = p.id.clone();
                                            let dl_patch = api::report_download_url(&rid, "patch", Some(&p.id));
                                            let dl_note = api::report_download_url(&rid, "patch-note", Some(&p.id));
                                            view! {
                                                <tr>
                                                    <td class="mono">{p.id}</td>
                                                    <td><Badge variant="sev-medium">{p.status}</Badge></td>
                                                    <td class="mono">{p.file}</td>
                                                    <td>{if p.summary.is_empty() { "—".into() } else { p.summary }}</td>
                                                    <td>
                                                        <div class="inline-actions">
                                                            <Button
                                                                class="small"
                                                                on_click=Callback::new(move |_: ()| on_view_patch.run(id_view.clone()))
                                                            >
                                                                "VER DIFF"
                                                            </Button>
                                                            <a class="btn small" href=dl_patch target="_blank" rel="noopener">"PATCH"</a>
                                                            <a class="btn small" href=dl_note target="_blank" rel="noopener">"NOTA"</a>
                                                        </div>
                                                    </td>
                                                </tr>
                                            }
                                        }).collect::<Vec<_>>()}
                                    </tbody>
                                </table>
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
