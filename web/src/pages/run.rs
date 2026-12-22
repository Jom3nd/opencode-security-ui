//! Página de execução ao vivo: timeline observada, terminal com auto-scroll/pausa,
//! custo/tokens reais, `INTERROMPER` com confirmação, formulários/permissões e SSE (§8.3).

use crate::api;
use crate::components::nc::{Alert, Badge, Button, Dialog, Spinner};
use crate::components::{DynamicForm, PermissionDialog, RunTimeline, TerminalLog};
use crate::state::navigate;
use crate::view_model::{
    LogEntry, PendingForm, PendingPermission, SessionMetrics, is_terminal_state, operation_label,
    parse_messages, parse_pending_forms, parse_pending_permissions, run_state_class,
    run_state_label,
};
use leptos::prelude::*;
use opencode_security_shared::{RunRecord, RunState};
use serde_json::Value;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn RunPage(run_id: String) -> impl IntoView {
    let run = RwSignal::new(None::<RunRecord>);
    let logs = RwSignal::new(Vec::<LogEntry>::new());
    let metrics = RwSignal::new(SessionMetrics::default());
    let forms = RwSignal::new(Vec::<PendingForm>::new());
    let permissions = RwSignal::new(Vec::<PendingPermission>::new());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);
    let confirm_cancel = RwSignal::new(false);
    let canceling = RwSignal::new(false);
    let sse_connected = RwSignal::new(false);

    let id_for_sync = run_id.clone();
    let sync_all = move |silent: bool| {
        let rid = id_for_sync.clone();
        if !silent {
            loading.set(true);
        }
        spawn_local(async move {
            match api::get_run(&rid).await {
                Ok(rec) => {
                    error.set(None);
                    run.set(Some(rec));
                }
                Err(e) => error.set(Some(e)),
            }
            if let Ok(msgs) = api::get_messages(&rid).await {
                let (parsed_logs, parsed_metrics) = parse_messages(&msgs);
                logs.set(parsed_logs);
                metrics.set(parsed_metrics);
            }
            if let Ok(f_val) = api::get_forms(&rid).await {
                forms.set(parse_pending_forms(&f_val));
            }
            if let Ok(p_val) = api::get_permissions(&rid).await {
                permissions.set(parse_pending_permissions(&p_val));
            }
            loading.set(false);
        });
    };

    // Carga inicial + assinatura SSE com ressincronização.
    let id_for_sse = run_id.clone();
    let sync_for_sse = sync_all.clone();
    Effect::new(move |_| {
        sync_for_sse(false);
        let sync_cb = sync_for_sse.clone();
        let es = api::subscribe_events(move |_ev: Value| {
            sse_connected.set(true);
            sync_cb(true);
        });
        if es.is_some() {
            sse_connected.set(true);
        }
        on_cleanup(move || {
            if let Some(source) = es {
                source.close();
            }
        });
        let _ = &id_for_sse;
    });

    let id_for_cancel = run_id.clone();
    let do_cancel = Callback::new(move |_: ()| {
        let rid = id_for_cancel.clone();
        canceling.set(true);
        confirm_cancel.set(false);
        spawn_local(async move {
            match api::cancel_run(&rid).await {
                Ok(_) => {}
                Err(e) => error.set(Some(format!("Erro ao interromper: {e}"))),
            }
            if let Ok(rec) = api::get_run(&rid).await {
                run.set(Some(rec));
            }
            canceling.set(false);
        });
    });

    let id_for_form = run_id.clone();
    let sync_after_form = sync_all.clone();
    let on_form_submit = Callback::new(move |(form_id, body): (String, Value)| {
        let rid = id_for_form.clone();
        let sync_cb = sync_after_form.clone();
        spawn_local(async move {
            match api::reply_form(&rid, &form_id, &body).await {
                Ok(_) => sync_cb(true),
                Err(e) => error.set(Some(format!("Erro ao responder formulário: {e}"))),
            }
        });
    });

    let id_for_perm = run_id.clone();
    let sync_after_perm = sync_all.clone();
    let on_perm_decide = Callback::new(move |(request_id, decision): (String, String)| {
        let rid = id_for_perm.clone();
        let sync_cb = sync_after_perm.clone();
        spawn_local(async move {
            let body = serde_json::json!({ "decision": decision });
            match api::reply_permission(&rid, &request_id, &body).await {
                Ok(_) => sync_cb(true),
                Err(e) => error.set(Some(format!("Erro ao responder permissão: {e}"))),
            }
        });
    });

    let active_form = Signal::derive(move || forms.get().into_iter().next());
    let active_perm = Signal::derive(move || permissions.get().into_iter().next());
    let current_state =
        Signal::derive(move || run.get().map(|r| r.state).unwrap_or(RunState::Connecting));
    let id_for_report = StoredValue::new(run_id.clone());

    view! {
        <div class="stack">
            <section class="card">
                <div class="page-head">
                    <div>
                        <h2 class="section-title">"EXECUÇÃO AO VIVO"</h2>
                        <div class="mono muted">{format!("RUN // {run_id}")}</div>
                    </div>
                    <div class="inline-actions">
                        <Badge variant=run_state_class(current_state.get())>
                            {move || run_state_label(current_state.get())}
                        </Badge>
                        <Button class="small" on_click=Callback::new(move |_: ()| sync_all(true))>
                            "ATUALIZAR"
                        </Button>
                        <Show when=move || !is_terminal_state(current_state.get())>
                            <Button
                                class="small danger"
                                disabled=canceling.get()
                                on_click=Callback::new(move |_: ()| confirm_cancel.set(true))
                            >
                                "INTERROMPER"
                            </Button>
                        </Show>
                        <Show when=move || run.get().and_then(|r| r.report_path).is_some()>
                            <Button
                                class="small primary"
                                on_click=Callback::new(move |_: ()| {
                                    navigate(&format!("/runs/{}/report", id_for_report.get_value()));
                                })
                            >
                                "VER RELATÓRIO"
                            </Button>
                        </Show>
                    </div>
                </div>

                {move || error.get().map(|e| view! {
                    <div style="margin-bottom:0.75rem;">
                        <Alert variant="error">{e}</Alert>
                    </div>
                })}

                {move || if loading.get() && run.get().is_none() {
                    view! { <div class="center-pad"><Spinner /></div> }.into_any()
                } else {
                    view! {
                        <div>
                            <RunTimeline state=current_state />

                            {move || run.get().map(|r| view! {
                                <div class="meta-grid">
                                    <div class="meta-item">
                                        <span class="kv-key">"OPERAÇÃO"</span>
                                        <span class="kv-val">{operation_label(r.operation)}</span>
                                    </div>
                                    <div class="meta-item">
                                        <span class="kv-key">"REPOSITÓRIO"</span>
                                        <span class="kv-val mono">{r.repository_path}</span>
                                    </div>
                                    <div class="meta-item">
                                        <span class="kv-key">"TOKENS (IN / OUT)"</span>
                                        <span class="kv-val mono">
                                            {move || {
                                                let m = metrics.get();
                                                format!("{} / {}", m.input_tokens, m.output_tokens)
                                            }}
                                        </span>
                                    </div>
                                    <div class="meta-item">
                                        <span class="kv-key">"CUSTO OBSERVADO"</span>
                                        <span class="kv-val mono">
                                            {move || {
                                                let m = metrics.get();
                                                if m.has_cost {
                                                    format!("${:.4}", m.cost_usd)
                                                } else {
                                                    "—".to_string()
                                                }
                                            }}
                                        </span>
                                    </div>
                                    <div class="meta-item">
                                        <span class="kv-key">"STREAM SSE"</span>
                                        <span class="kv-val">
                                            {move || if sse_connected.get() { "ATIVO" } else { "DESCONECTADO" }}
                                        </span>
                                    </div>
                                    <div class="meta-item">
                                        <span class="kv-key">"MENSAGENS"</span>
                                        <span class="kv-val mono">{move || metrics.get().message_count}</span>
                                    </div>
                                </div>

                                {r.error.map(|err| view! {
                                    <div style="margin-top:0.75rem;">
                                        <Alert variant="error">{err}</Alert>
                                    </div>
                                })}
                            })}

                            <div style="margin-top:1rem;">
                                <TerminalLog entries=Signal::derive(move || logs.get()) />
                            </div>
                        </div>
                    }.into_any()
                }}
            </section>

            <Dialog
                open=Signal::derive(move || confirm_cancel.get())
                title="INTERROMPER EXECUÇÃO"
                on_close=Callback::new(move |_: ()| confirm_cancel.set(false))
            >
                <p class="note-text">
                    "Deseja enviar um sinal de interrupção para esta sessão OpenCode?"
                </p>
                <div class="dialog-actions">
                    <Button on_click=Callback::new(move |_: ()| confirm_cancel.set(false))>
                        "VOLTAR"
                    </Button>
                    <Button class="danger" on_click=do_cancel>
                        "CONFIRMAR INTERRUPÇÃO"
                    </Button>
                </div>
            </Dialog>

            <DynamicForm
                form=active_form
                on_submit=on_form_submit
                on_close=Callback::new(move |_: ()| forms.set(Vec::new()))
            />

            <PermissionDialog
                permission=active_perm
                on_decide=on_perm_decide
                on_close=Callback::new(move |_: ()| permissions.set(Vec::new()))
            />
        </div>
    }
}
