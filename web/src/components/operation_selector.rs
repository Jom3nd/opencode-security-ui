use leptos::prelude::*;
use opencode_security_shared::Operation;

#[component]
pub fn OperationSelector(operation: RwSignal<Operation>) -> impl IntoView {
    let ops = [
        (Operation::Repository, "Varredura completa ou área nomeada"),
        (Operation::Changes, "Branch contra base, ref ou commit"),
        (Operation::Dependencies, "Lockfiles contra OSV"),
        (Operation::Patches, "Gerar patches de um relatório"),
        (Operation::Refresh, "Atualizar pacote de threat intel"),
    ];

    view! {
        <div class="operation-selector">
            {ops.into_iter().map(|(op, desc)| {
                let selected = move || operation.get() == op;
                let o = op;
                view! {
                    <button
                        class="op-card"
                        class:selected=selected
                        on:click=move |_| operation.set(o)
                    >
                        <div class="op-code">{move || o.label().to_string()}</div>
                        <div class="op-desc">{desc}</div>
                    </button>
                }
            }).collect::<Vec<_>>()}
        </div>
    }
}
