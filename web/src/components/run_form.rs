use leptos::prelude::*;
use crate::state::RunFormModel;
use opencode_security_shared::{Operation, Effort};

#[component]
pub fn RunForm(model: RwSignal<RunFormModel>, operation: RwSignal<Operation>) -> impl IntoView {
    let show_patch_fields = move || operation.get() == Operation::Patches;

    view! {
        <div class="run-form">
            <div class="field">
                <label>"Repositório (caminho absoluto)"</label>
                <input
                    type="text"
                    prop:value=move || model.get().directory
                    on:input=move |ev| model.update(|m| m.directory = event_target_value(&ev))
                    placeholder="C:\projetos\meu-repositorio ou /home/user/repo"
                />
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Área (opcional)"</label>
                <input
                    type="text"
                    prop:value=move || model.get().area
                    on:input=move |ev| model.update(|m| m.area = event_target_value(&ev))
                    placeholder="src, crates, lib"
                />
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Referência / commit (mudanças)"</label>
                <input
                    type="text"
                    prop:value=move || model.get().reference
                    on:input=move |ev| model.update(|m| m.reference = event_target_value(&ev))
                    placeholder="main..feature ou <sha>"
                />
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Esforço"</label>
                <div class="effort-group">
                    {[
                        (Effort::Low, "LOW"),
                        (Effort::Medium, "MEDIUM"),
                        (Effort::High, "HIGH"),
                        (Effort::Max, "MAX"),
                    ].into_iter().map(|(eff, label)| {
                        let sel = move || model.get().effort == eff;
                        let e = eff;
                        view! {
                            <label class="effort-chip" class:selected=sel>
                                <input
                                    type="radio"
                                    name="effort"
                                    value=label
                                    checked=sel
                                    on:change=move |_| model.update(|m| m.effort = e)
                                />
                                {label}
                            </label>
                        }
                    }).collect::<Vec<_>>()
                }
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Modelo (opcional)"</label>
                <input
                    type="text"
                    prop:value=move || model.get().model
                    on:input=move |ev| model.update(|m| m.model = event_target_value(&ev))
                    placeholder="modelo do OpenCode"
                />
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Relatório de origem para patches"</label>
                <input
                    type="text"
                    prop:value=move || model.get().patch_report
                    on:input=move |ev| model.update(|m| m.patch_report = event_target_value(&ev))
                    placeholder="OPENCODE-SECURITY-20260101-..."
                />
            </div>

            <div class="field" class:hidden=move || !show_patch_fields()>
                <label>"Seleção de patches"</label>
                <div class="patch-sel">
                    <label>
                        <input
                            type="radio"
                            name="patch_sel"
                            value="all"
                            checked=move || matches!(model.get().patch_selection, opencode_security_shared::PatchSelection::All)
                            on:change=move |_| model.update(|m| m.patch_selection = opencode_security_shared::PatchSelection::All)
                        />
                        "all"
                    </label>
                    <label>
                        <input
                            type="radio"
                            name="patch_sel"
                            value="high"
                            checked=move || matches!(model.get().patch_selection, opencode_security_shared::PatchSelection::High)
                            on:change=move |_| model.update(|m| m.patch_selection = opencode_security_shared::PatchSelection::High)
                        />
                        "high"
                    </label>
                    <label>
                        <input
                            type="radio"
                            name="patch_sel"
                            value="ids"
                            checked=move || matches!(model.get().patch_selection, opencode_security_shared::PatchSelection::Ids(_))
                            on:change=move |_| model.update(|m| m.patch_selection = opencode_security_shared::PatchSelection::Ids(vec![]))
                        />
                        "F1,F3"
                    </label>
                </div>
            </div>
        </div>
    }
}
