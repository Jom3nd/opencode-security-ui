//! Tabela de histórico de execuções (apenas metadados).

use crate::components::nc::{Badge, Button};
use crate::state::navigate;
use crate::view_model::{format_timestamp, operation_label, run_state_class, run_state_label};
use leptos::prelude::*;
use opencode_security_shared::RunRecord;

#[component]
pub fn HistoryTable(runs: Signal<Vec<RunRecord>>) -> impl IntoView {
    view! {
        <div class="table-wrap">
            <table class="security-table">
                <thead>
                    <tr>
                        <th>"DATA"</th>
                        <th>"OPERAÇÃO"</th>
                        <th>"REPOSITÓRIO"</th>
                        <th>"ESTADO"</th>
                        <th>"FINDINGS"</th>
                        <th>"AÇÕES"</th>
                    </tr>
                </thead>
                <tbody>
                    {move || runs.get().into_iter().map(|r| {
                        let id_run = r.id.clone();
                        let id_rep = r.id.clone();
                        let has_report = r.report_path.is_some();
                        let state_cls = run_state_class(r.state);
                        let state_lbl = run_state_label(r.state);
                        let op_lbl = operation_label(r.operation);
                        let ts = format_timestamp(r.created_at);
                        let findings = r.findings_by_severity.unwrap_or_else(|| "—".into());
                        view! {
                            <tr>
                                <td class="mono nowrap">{ts}</td>
                                <td><span class="op-tag">{op_lbl}</span></td>
                                <td class="mono repo-cell" title=r.repository_path.clone()>{r.repository_path.clone()}</td>
                                <td><Badge variant=state_cls>{state_lbl}</Badge></td>
                                <td class="mono">{findings}</td>
                                <td>
                                    <div class="inline-actions">
                                        <Button
                                            class="small"
                                            on_click=Callback::new(move |_: ()| {
                                                navigate(&format!("/runs/{id_run}"));
                                            })
                                        >
                                            "ABRIR"
                                        </Button>
                                        {if has_report {
                                            view! {
                                                <Button
                                                    class="small primary"
                                                    on_click=Callback::new(move |_: ()| {
                                                        navigate(&format!("/runs/{id_rep}/report"));
                                                    })
                                                >
                                                    "RELATÓRIO"
                                                </Button>
                                            }.into_any()
                                        } else {
                                            view! { <span></span> }.into_any()
                                        }}
                                    </div>
                                </td>
                            </tr>
                        }
                    }).collect::<Vec<_>>()}
                </tbody>
            </table>
        </div>
    }
}
