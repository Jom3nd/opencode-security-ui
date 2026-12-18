use leptos::prelude::*;

#[component]
pub fn PatchList(run_id: impl Fn() -> String + Copy + 'static) -> impl IntoView {
    view! {
        <div class="patch-list">
            <h3>"PATCHES"</h3>
            <p class="note">
                "Os patches são gerados por revisão estática de agentes e estão marcados como UNTESTED. Nenhum é aplicado por este aplicativo."
            </p>
            <table>
                <thead>
                    <tr>
                        <th>"ID"</th>
                        <th>"STATUS"</th>
                        <th>"ARQUIVO"</th>
                        <th>"AÇÃO"</th>
                    </tr>
                </thead>
                <tbody>
                    <tr>
                        <td>"—"</td>
                        <td>"—"</td>
                        <td>"Nenhum patch disponível para esta execução."</td>
                        <td>"—"</td>
                    </tr>
                </tbody>
            </table>
        </div>
    }
}
