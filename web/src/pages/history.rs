//! Página Histórico — filtros por busca/operação/estado, paginação por cursor,
//! skeletons e estado vazio (§8.4).

use crate::api;
use crate::components::HistoryTable;
use crate::components::nc::{Alert, Button, Empty, Input, Label, Select, Skeleton};
use leptos::prelude::*;
use opencode_security_shared::RunRecord;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn HistoryPage() -> impl IntoView {
    let runs = RwSignal::new(Vec::<RunRecord>::new());
    let next_cursor = RwSignal::new(None::<String>);
    let loading = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    let query = RwSignal::new(String::new());
    let operation = RwSignal::new(String::new());
    let state_filter = RwSignal::new(String::new());

    let fetch_page = move |cursor: Option<String>, append: bool| {
        loading.set(true);
        error.set(None);
        let q = query.get();
        let op = operation.get();
        let st = state_filter.get();
        spawn_local(async move {
            let res = api::list_runs(
                if q.trim().is_empty() {
                    None
                } else {
                    Some(q.trim())
                },
                if op.is_empty() {
                    None
                } else {
                    Some(op.as_str())
                },
                if st.is_empty() {
                    None
                } else {
                    Some(st.as_str())
                },
                cursor.as_deref(),
                Some(25),
            )
            .await;
            match res {
                Ok(page) => {
                    if append {
                        runs.update(|list| list.extend(page.runs));
                    } else {
                        runs.set(page.runs);
                    }
                    next_cursor.set(page.next_cursor);
                }
                Err(e) => error.set(Some(e)),
            }
            loading.set(false);
        });
    };

    Effect::new(move |_| {
        fetch_page(None, false);
    });

    view! {
        <section class="card">
            <div class="page-head">
                <h2 class="section-title">"HISTÓRICO"</h2>
                <Button class="small" on_click=Callback::new(move |_: ()| fetch_page(None, false))>
                    "ATUALIZAR"
                </Button>
            </div>

            <div class="filter-bar">
                <div class="form-group" style="margin:0;">
                    <Label>"Buscar por repositório"</Label>
                    <Input
                        value=Signal::derive(move || query.get())
                        placeholder="ex.: meu-repo"
                        on_input=Callback::new(move |v| query.set(v))
                    />
                </div>
                <div class="form-group" style="margin:0;">
                    <Label>"Operação"</Label>
                    <Select
                        value=Signal::derive(move || operation.get())
                        on_change=Callback::new(move |v| {
                            operation.set(v);
                            fetch_page(None, false);
                        })
                    >
                        <option value="">"Todas"</option>
                        <option value="repository">"Repositório"</option>
                        <option value="changes">"Mudanças"</option>
                        <option value="dependencies">"Dependências"</option>
                        <option value="patches">"Patches"</option>
                        <option value="refresh">"Threat Intel"</option>
                    </Select>
                </div>
                <div class="form-group" style="margin:0;">
                    <Label>"Estado"</Label>
                    <Select
                        value=Signal::derive(move || state_filter.get())
                        on_change=Callback::new(move |v| {
                            state_filter.set(v);
                            fetch_page(None, false);
                        })
                    >
                        <option value="">"Todos"</option>
                        <option value="connecting">"Conectando"</option>
                        <option value="running">"Executando"</option>
                        <option value="awaiting_input">"Aguardando entrada"</option>
                        <option value="succeeded">"Concluído"</option>
                        <option value="failed">"Falhou"</option>
                        <option value="interrupted">"Interrompido"</option>
                        <option value="report_missing">"Relatório ausente"</option>
                    </Select>
                </div>
                <div class="filter-action">
                    <Button class="primary" on_click=Callback::new(move |_: ()| fetch_page(None, false))>
                        "FILTRAR"
                    </Button>
                </div>
            </div>

            {move || error.get().map(|e| view! {
                <div style="margin-bottom:0.75rem;">
                    <Alert variant="error">{e}</Alert>
                </div>
            })}

            {move || if loading.get() && runs.get().is_empty() {
                view! {
                    <div class="skeleton-stack">
                        <Skeleton class="sk-row" />
                        <Skeleton class="sk-row" />
                        <Skeleton class="sk-row" />
                    </div>
                }.into_any()
            } else if runs.get().is_empty() {
                view! { <Empty>"Nenhuma execução encontrada. Execute uma operação no Console."</Empty> }.into_any()
            } else {
                view! {
                    <div>
                        <HistoryTable runs=Signal::derive(move || runs.get()) />
                        {move || next_cursor.get().map(|cursor| view! {
                            <div class="center-pad">
                                <Button
                                    disabled=loading.get()
                                    on_click=Callback::new(move |_: ()| fetch_page(Some(cursor.clone()), true))
                                >
                                    {if loading.get() { "CARREGANDO…" } else { "CARREGAR MAIS" }}
                                </Button>
                            </div>
                        })}
                    </div>
                }.into_any()
            }}
        </section>
    }
}
