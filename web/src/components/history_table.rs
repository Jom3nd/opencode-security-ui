use leptos::prelude::*;
use opencode_security_shared::RunRecord;

#[component]
pub fn HistoryTable(runs: Vec<RunRecord>) -> impl IntoView {
    view! {
        <div class="history-table">
            <table>
                <thead>
                    <tr>
                        <th>"DATA"</th>
                        <th>"OPERAÇÃO"</th>
                        <th>"REPOSITÓRIO"</th>
                        <th>"ESTADO"</th>
                        <th>"VERIFICAÇÃO"</th>
                    </tr>
                </thead>
                <tbody>
                    {move || runs.iter().map(|r| view! {
                        <tr>
                            <td>{r.created_at.elapsed().map(|_| "recentemente".to_string()).unwrap_or_else(|_| "—".to_string())}</td>
                            <td>{r.operation.label().to_string()}</td>
                            <td>{r.directory.clone()}</td>
                            <td class="state-badge">{crate::view_model::ConsoleViewModel::run_state_label(r.state)}</td>
                            <td>"—"</td>
                        </tr>
                    }).collect::<Vec<_>>()}
                </tbody>
            </table>
        </div>
    }
}
