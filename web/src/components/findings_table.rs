use leptos::prelude::*;

#[component]
pub fn FindingsTable() -> impl IntoView {
    view! {
        <div class="findings-table">
            <table>
                <thead>
                    <tr>
                        <th>"ID"</th>
                        <th>"SEVERIDADE"</th>
                        <th>"TÍTULO"</th>
                        <th>"LOCALIZAÇÃO"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <td>"—"</td>
                        <td>"—"</td>
                        <td>"Nenhum finding carregado ainda."</td>
                        <td>"—"</td>
                    </tr>
                </tbody>
            </table>
        </div>
    }
}
