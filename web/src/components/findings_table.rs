//! Tabela de findings parseados do arquivo `OPENCODE-SECURITY-RESULTS.jsonl`.

use crate::components::nc::{Badge, Empty};
use crate::view_model::{FindingItem, severity_class};
use leptos::prelude::*;

#[component]
pub fn FindingsTable(findings: Signal<Vec<FindingItem>>) -> impl IntoView {
    view! {
        <div>
            {move || {
                let items = findings.get();
                if items.is_empty() {
                    view! { <Empty>"Nenhum finding encontrado no JSONL desta execução."</Empty> }.into_any()
                } else {
                    view! {
                        <div class="table-wrap">
                            <table class="security-table">
                                <thead>
                                    <tr>
                                        <th>"ID"</th>
                                        <th>"SEVERIDADE"</th>
                                        <th>"TÍTULO"</th>
                                        <th>"LOCALIZAÇÃO"</th>
                                        <th>"CATEGORIA"</th>
                                    </tr>
                                </thead>
                                <tbody>
                                    {items.into_iter().map(|f| {
                                        let sev_cls = severity_class(&f.severity);
                                        let sev_label = f.severity.to_uppercase();
                                        let title = f.title;
                                        let detail = f.detail;
                                        view! {
                                            <tr>
                                                <td class="mono">{f.id}</td>
                                                <td><Badge variant=sev_cls>{sev_label}</Badge></td>
                                                <td>
                                                    <div class="finding-title">{title}</div>
                                                    {if !detail.is_empty() {
                                                        view! { <div class="finding-detail">{detail}</div> }.into_any()
                                                    } else {
                                                        view! { <span></span> }.into_any()
                                                    }}
                                                </td>
                                                <td class="mono">{f.location}</td>
                                                <td class="mono muted">{if f.category.is_empty() { "—".into() } else { f.category }}</td>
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
    }
}
