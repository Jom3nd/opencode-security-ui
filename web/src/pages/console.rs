//! Página Console — 5 cards de operação, formulário dinâmico, directory picker
//! (`POST /api/fs/list`), avisos de rede, seleção de relatório para patches,
//! pré-requisitos e estado offline (§8.2).

use crate::api;
use crate::components::nc::{
    Alert, Badge, Button, Dialog, Empty, Input, Label, RadioItem, Select, Separator, Spinner,
};
use crate::state::{PatchMode, RunFormModel, navigate, parse_command_names, use_app_state};
use crate::view_model::{
    DirEntry, effort_value, missing_commands, operation_description, operation_label,
    parent_directory, parse_effort, parse_fs_entries,
};
use leptos::prelude::*;
use opencode_security_shared::Operation;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn ConsolePage() -> impl IntoView {
    let state = use_app_state();
    let default_model =
        use_context::<RwSignal<String>>().unwrap_or_else(|| RwSignal::new(String::new()));
    let form = RwSignal::new(RunFormModel::default());
    let submit_loading = RwSignal::new(false);
    let submit_error = RwSignal::new(None::<String>);

    // Directory picker modal state
    let picker_open = RwSignal::new(false);
    let picker_target_report = RwSignal::new(false);
    let picker_path = RwSignal::new(String::new());
    let picker_entries = RwSignal::new(Vec::<DirEntry>::new());
    let picker_loading = RwSignal::new(false);
    let picker_error = RwSignal::new(None::<String>);

    // Sincroniza modelo padrão vindo do SettingsSheet quando o usuário ainda não sobrescreveu.
    Effect::new(move |_| {
        let m = default_model.get();
        form.update(|f| {
            if f.model.is_empty() && !m.is_empty() {
                f.model = m;
            }
        });
    });

    let load_dir = move |path: String| {
        picker_loading.set(true);
        picker_error.set(None);
        picker_path.set(path.clone());
        spawn_local(async move {
            match api::fs_list(&path).await {
                Ok(val) => {
                    let entries = parse_fs_entries(&val, &path);
                    picker_entries.set(entries);
                }
                Err(e) => {
                    picker_entries.set(Vec::new());
                    picker_error.set(Some(e));
                }
            }
            picker_loading.set(false);
        });
    };

    let open_picker = move |for_report: bool| {
        picker_target_report.set(for_report);
        let initial = if for_report {
            let r = form.get().report_directory;
            if !r.trim().is_empty() {
                r
            } else {
                form.get().directory
            }
        } else {
            form.get().directory
        };
        picker_open.set(true);
        load_dir(initial);
    };

    let check_commands_for_dir = move |dir: String| {
        if dir.trim().is_empty() {
            return;
        }
        let state = state;
        spawn_local(async move {
            if let Ok(val) = api::catalog_commands(Some(&dir)).await {
                let parsed = parse_command_names(&val);
                state.catalog.update(|c| {
                    c.commands = parsed;
                    c.commands_loaded = true;
                });
            }
        });
    };

    let on_submit = move |_: web_sys::MouseEvent| {
        let current = form.get();
        if !current.can_submit() {
            submit_error.set(Some(
                "Preencha os campos obrigatórios e confirme os avisos necessários.".into(),
            ));
            return;
        }
        submit_error.set(None);
        submit_loading.set(true);
        let req = current.to_request();
        spawn_local(async move {
            match api::create_run(&req).await {
                Ok(run) => {
                    submit_loading.set(false);
                    navigate(&format!("/runs/{}", run.id));
                }
                Err(e) => {
                    submit_error.set(Some(e));
                    submit_loading.set(false);
                }
            }
        });
    };

    let ops = [
        Operation::Repository,
        Operation::Changes,
        Operation::Dependencies,
        Operation::Patches,
        Operation::Refresh,
    ];

    let missing_cmds = Signal::derive(move || {
        let cat = state.catalog.get();
        if !cat.commands_loaded {
            Vec::new()
        } else {
            missing_commands(&cat.commands)
        }
    });

    view! {
        <div class="stack">
            <Show when=move || !state.connection.get().connected>
                <Alert variant="error">
                    <strong>"OPENCODE OFFLINE — "</strong>
                    "Não foi possível conectar ao servidor OpenCode local. Inicie o OpenCode e recarregue esta página."
                </Alert>
            </Show>

            <Show when=move || state.connection.get().connected && !missing_cmds.get().is_empty()>
                <Alert variant="warn">
                    <div>
                        <strong>"PRÉ-REQUISITOS AUSENTES — "</strong>
                        "Os seguintes comandos não foram encontrados no catálogo do OpenCode:"
                    </div>
                    <div class="chip-row" style="margin-top:0.5rem;">
                        {move || missing_cmds.get().into_iter().map(|c| view! {
                            <Badge variant="sev-medium">{c}</Badge>
                        }).collect::<Vec<_>>()}
                    </div>
                </Alert>
            </Show>

            <section class="card">
                <h2 class="section-title">"OPERAÇÕES"</h2>
                <div class="op-grid">
                    {ops.into_iter().map(|op| {
                        let label = operation_label(op);
                        let desc = operation_description(op);
                        let cmd = op.command_name();
                        view! {
                            <button
                                type="button"
                                class=move || {
                                    if form.get().operation == op {
                                        "op-card active"
                                    } else {
                                        "op-card"
                                    }
                                }
                                on:click=move |_| {
                                    form.update(|f| {
                                        f.operation = op;
                                        f.network_ack = false;
                                    });
                                    submit_error.set(None);
                                }
                            >
                                <div class="op-card-title">{label}</div>
                                <div class="op-card-desc">{desc}</div>
                                <div class="op-card-cmd">{format!("/{cmd}")}</div>
                            </button>
                        }
                    }).collect::<Vec<_>>()}
                </div>

                <Separator />

                <div class="form-group">
                    <Label>"Diretório do repositório *"</Label>
                    <div class="inline-row">
                        <Input
                            value=Signal::derive(move || form.get().directory)
                            placeholder="C:\\caminho\\para\\repo ou /caminho/para/repo"
                            on_input=Callback::new(move |v| form.update(|f| f.directory = v))
                        />
                        <Button on_click=Callback::new(move |_: ()| open_picker(false))>
                            "PROCURAR"
                        </Button>
                        <Button
                            on_click=Callback::new(move |_: ()| {
                                check_commands_for_dir(form.get().directory);
                            })
                        >
                            "VERIFICAR"
                        </Button>
                    </div>
                </div>

                {move || if form.get().show_area() {
                    view! {
                        <div class="form-group">
                            <Label>"Área / subdiretório (opcional)"</Label>
                            <Input
                                value=Signal::derive(move || form.get().area)
                                placeholder="ex.: src/auth"
                                on_input=Callback::new(move |v| form.update(|f| f.area = v))
                            />
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }}

                {move || if form.get().show_reference() {
                    view! {
                        <div class="form-group">
                            <Label>"Referência Git (opcional)"</Label>
                            <Input
                                value=Signal::derive(move || form.get().reference)
                                placeholder="ex.: main..feature ou abc123"
                                on_input=Callback::new(move |v| form.update(|f| f.reference = v))
                            />
                        </div>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }}

                {move || if form.get().show_patch_fields() {
                    view! {
                        <div class="form-group">
                            <Label>"Diretório do relatório de origem *"</Label>
                            <div class="inline-row">
                                <Input
                                    value=Signal::derive(move || form.get().report_directory)
                                    placeholder="C:\\...\\OPENCODE-SECURITY-..."
                                    on_input=Callback::new(move |v| form.update(|f| f.report_directory = v))
                                />
                                <Button on_click=Callback::new(move |_: ()| open_picker(true))>
                                    "PROCURAR"
                                </Button>
                            </div>
                        </div>
                        <div class="form-group">
                            <Label>"Seleção de patches"</Label>
                            <div class="radio-group">
                                <RadioItem
                                    value="all"
                                    checked=Signal::derive(move || form.get().patch_mode == PatchMode::All)
                                    on_select=Callback::new(move |_| form.update(|f| f.patch_mode = PatchMode::All))
                                >
                                    "all"
                                </RadioItem>
                                <RadioItem
                                    value="high"
                                    checked=Signal::derive(move || form.get().patch_mode == PatchMode::High)
                                    on_select=Callback::new(move |_| form.update(|f| f.patch_mode = PatchMode::High))
                                >
                                    "high"
                                </RadioItem>
                                <RadioItem
                                    value="ids"
                                    checked=Signal::derive(move || form.get().patch_mode == PatchMode::Ids)
                                    on_select=Callback::new(move |_| form.update(|f| f.patch_mode = PatchMode::Ids))
                                >
                                    "IDs específicos"
                                </RadioItem>
                            </div>
                        </div>
                        <Show when=move || form.get().patch_mode == PatchMode::Ids>
                            <div class="form-group">
                                <Label>"IDs dos findings (formato F1,F2)"</Label>
                                <Input
                                    value=Signal::derive(move || form.get().patch_ids)
                                    placeholder="F1,F23"
                                    on_input=Callback::new(move |v| form.update(|f| f.patch_ids = v))
                                />
                            </div>
                        </Show>
                    }.into_any()
                } else {
                    view! { <div></div> }.into_any()
                }}

                <div class="form-row">
                    {move || if form.get().show_effort() {
                        view! {
                            <div class="form-group">
                                <Label>"Esforço"</Label>
                                <Select
                                    value=Signal::derive(move || effort_value(form.get().effort).to_string())
                                    on_change=Callback::new(move |v: String| {
                                        let eff = parse_effort(&v);
                                        form.update(|f| f.effort = eff);
                                    })
                                >
                                    <option value="low">"low"</option>
                                    <option value="medium">"medium"</option>
                                    <option value="high">"high"</option>
                                    <option value="max">"max"</option>
                                </Select>
                            </div>
                        }.into_any()
                    } else {
                        view! { <div></div> }.into_any()
                    }}

                    <div class="form-group">
                        <Label>"Modelo (opcional)"</Label>
                        <Input
                            value=Signal::derive(move || form.get().model)
                            placeholder="padrão do OpenCode"
                            on_input=Callback::new(move |v| form.update(|f| f.model = v))
                        />
                    </div>
                </div>

                <Show when=move || form.get().requires_network_ack()>
                    <div class="form-group">
                        <Alert variant="warn">
                            <label class="toggle-item" style="margin:0;">
                                <input
                                    type="checkbox"
                                    prop:checked=move || form.get().network_ack
                                    on:change=move |ev| {
                                        let checked = event_target_checked(&ev);
                                        form.update(|f| f.network_ack = checked);
                                    }
                                />
                                "Ciente de que esta operação pode acessar a rede externa (OSV / threat intel)."
                            </label>
                        </Alert>
                    </div>
                </Show>

                {move || submit_error.get().map(|err| view! {
                    <div class="form-group">
                        <Alert variant="error" class="validation-error">{err}</Alert>
                    </div>
                })}

                <div class="form-actions-bar">
                    <button
                        type="button"
                        class=move || {
                            if submit_loading.get() {
                                "btn primary loading"
                            } else {
                                "btn primary"
                            }
                        }
                        disabled=submit_loading.get() || !state.connection.get().connected
                        on:click=on_submit
                    >
                        {move || {
                            if submit_loading.get() {
                                "EXECUTANDO..."
                            } else {
                                "EXECUTAR OPERAÇÃO_"
                            }
                        }}
                    </button>
                </div>
            </section>

            <Dialog
                open=Signal::derive(move || picker_open.get())
                title="SELECIONAR DIRETÓRIO"
                on_close=Callback::new(move |_: ()| picker_open.set(false))
            >
                <div class="picker-bar">
                    <Input
                        value=Signal::derive(move || picker_path.get())
                        placeholder="Caminho absoluto"
                        on_input=Callback::new(move |v| picker_path.set(v))
                    />
                    <Button on_click=Callback::new(move |_: ()| load_dir(picker_path.get()))>
                        "IR"
                    </Button>
                    <Button
                        on_click=Callback::new(move |_: ()| {
                            if let Some(parent) = parent_directory(&picker_path.get()) {
                                load_dir(parent);
                            }
                        })
                    >
                        "ACIMA"
                    </Button>
                </div>

                {move || picker_error.get().map(|e| view! {
                    <div style="margin-top:0.5rem;">
                        <Alert variant="error">{e}</Alert>
                    </div>
                })}

                <div class="picker-list scroll-area">
                    {move || if picker_loading.get() {
                        view! { <div class="center-pad"><Spinner /></div> }.into_any()
                    } else if picker_entries.get().is_empty() {
                        view! { <Empty>"Nenhum subdiretório encontrado."</Empty> }.into_any()
                    } else {
                        view! {
                            <div>
                                {picker_entries.get().into_iter().map(|entry| {
                                    let p = entry.path.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="picker-item"
                                            on:click=move |_| load_dir(p.clone())
                                        >
                                            <span class="mono">{format!("[DIR] {}", entry.name)}</span>
                                        </button>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                        }.into_any()
                    }}
                </div>

                <div class="dialog-actions" style="margin-top:1rem;">
                    <Button on_click=Callback::new(move |_: ()| picker_open.set(false))>"CANCELAR"</Button>
                    <Button
                        class="primary"
                        on_click=Callback::new(move |_: ()| {
                            let chosen = picker_path.get();
                            if !chosen.trim().is_empty() {
                                if picker_target_report.get() {
                                    form.update(|f| f.report_directory = chosen);
                                } else {
                                    form.update(|f| f.directory = chosen.clone());
                                    check_commands_for_dir(chosen);
                                }
                            }
                            picker_open.set(false);
                        })
                    >
                        "SELECIONAR ESTA PASTA"
                    </Button>
                </div>
            </Dialog>
        </div>
    }
}
