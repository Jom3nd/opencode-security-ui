//! Página Relatório — banner de verificação do stamp, metadados, findings do JSONL,
//! Markdown sanitizado, downloads e patches `UNTESTED` somente leitura (§8.5).

use crate::api;
use crate::components::nc::{Alert, Badge, Button, Dialog, Spinner, Tab, TabPanel, Tabs};
use crate::components::{FindingsTable, PatchList, ReportView};
use crate::state::navigate;
use crate::view_model::{
    FindingItem, PatchItem, format_timestamp, operation_label, parse_findings_jsonl,
    parse_patches_jsonl, parse_stamp_status, run_state_class, run_state_label,
};
use leptos::prelude::*;
use opencode_security_shared::RunRecord;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn ReportPage(run_id: String) -> impl IntoView {
    let run = RwSignal::new(None::<RunRecord>);
    let findings = RwSignal::new(Vec::<FindingItem>::new());
    let patches = RwSignal::new(Vec::<PatchItem>::new());
    let stamp = RwSignal::new(parse_stamp_status(None));
    let markdown_html = RwSignal::new(String::new());
    let markdown_raw = RwSignal::new(String::new());
    let active_tab = RwSignal::new("report".to_string());
    let loading = RwSignal::new(true);
    let error = RwSignal::new(None::<String>);

    // Modal para visualizar diff de um patch específico
    let diff_open = RwSignal::new(false);
    let diff_title = RwSignal::new(String::new());
    let diff_content = RwSignal::new(String::new());

    let rid_load = run_id.clone();
    Effect::new(move |_| {
        let rid = rid_load.clone();
        loading.set(true);
        spawn_local(async move {
            match api::get_run(&rid).await {
                Ok(rec) => run.set(Some(rec)),
                Err(e) => error.set(Some(e)),
            }
            if let Ok(s_raw) = api::get_report(&rid, "stamp", None, false).await {
                stamp.set(parse_stamp_status(Some(&s_raw)));
            }
            if let Ok(html) = api::get_report_html(&rid).await {
                markdown_html.set(html);
            }
            if let Ok(raw) = api::get_report(&rid, "markdown", None, false).await {
                markdown_raw.set(raw);
            }
            if let Ok(jsonl) = api::get_report(&rid, "jsonl", None, false).await {
                findings.set(parse_findings_jsonl(&jsonl));
            }
            if let Ok(p_jsonl) = api::get_report(&rid, "patches-jsonl", None, false).await {
                patches.set(parse_patches_jsonl(&p_jsonl));
            }
            loading.set(false);
        });
    });

    let rid_patch = run_id.clone();
    let on_view_patch = Callback::new(move |patch_id: String| {
        let rid = rid_patch.clone();
        diff_title.set(format!("PATCH {patch_id} (UNTESTED)"));
        diff_content.set("Carregando diff…".into());
        diff_open.set(true);
        spawn_local(async move {
            match api::get_report(&rid, "patch", Some(&patch_id), false).await {
                Ok(content) => diff_content.set(content),
                Err(e) => diff_content.set(format!("Erro ao carregar patch: {e}")),
            }
        });
    });

    let rid_back = run_id.clone();
    let rid_signal = Signal::derive(move || run_id.clone());

    view! {
        <div class="stack">
            <section class="card">
                <div class="page-head">
                    <div>
                        <h2 class="section-title">"RELATÓRIO"</h2>
                        <div class="mono muted">{format!("RUN // {}", rid_signal.get())}</div>
                    </div>
                    <div class="inline-actions">
                        <Button class="small" on_click=Callback::new(move |_: ()| navigate(&format!("/runs/{rid_back}")))>
                            "VER EXECUÇÃO"
                        </Button>
                        <Button class="small" on_click=Callback::new(move |_: ()| navigate("/history"))>
                            "HISTÓRICO"
                        </Button>
                    </div>
                </div>

                {move || error.get().map(|e| view! {
                    <div style="margin-bottom:0.75rem;">
                        <Alert variant="error">{e}</Alert>
                    </div>
                })}

                {move || run.get().map(|r| view! {
                    <div class="meta-grid" style="margin-bottom:1rem;">
                        <div class="meta-item">
                            <span class="kv-key">"OPERAÇÃO"</span>
                            <span class="kv-val">{operation_label(r.operation)}</span>
                        </div>
                        <div class="meta-item">
                            <span class="kv-key">"ESTADO"</span>
                            <span class="kv-val"><Badge variant=run_state_class(r.state)>{run_state_label(r.state)}</Badge></span>
                        </div>
                        <div class="meta-item">
                            <span class="kv-key">"REPOSITÓRIO"</span>
                            <span class="kv-val mono">{r.repository_path}</span>
                        </div>
                        <div class="meta-item">
                            <span class="kv-key">"CRIADO EM"</span>
                            <span class="kv-val mono">{format_timestamp(r.created_at)}</span>
                        </div>
                        <div class="meta-item">
                            <span class="kv-key">"FINDINGS"</span>
                            <span class="kv-val mono">{move || findings.get().len()}</span>
                        </div>
                        <div class="meta-item">
                            <span class="kv-key">"DIRETÓRIO"</span>
                            <span class="kv-val mono">{r.report_path.unwrap_or_else(|| "—".into())}</span>
                        </div>
                    </div>
                })}

                {move || if loading.get() {
                    view! { <div class="center-pad"><Spinner /></div> }.into_any()
                } else {
                    view! {
                        <div>
                            <div class="tab-bar">
                                <Tab
                                    active=Signal::derive(move || active_tab.get() == "report")
                                    on_click=Callback::new(move |_: ()| active_tab.set("report".into()))
                                >
                                    "RELATÓRIO"
                                </Tab>
                                <Tab
                                    active=Signal::derive(move || active_tab.get() == "findings")
                                    on_click=Callback::new(move |_: ()| active_tab.set("findings".into()))
                                >
                                    {move || format!("FINDINGS ({})", findings.get().len())}
                                </Tab>
                                <Tab
                                    active=Signal::derive(move || active_tab.get() == "patches")
                                    on_click=Callback::new(move |_: ()| active_tab.set("patches".into()))
                                >
                                    {move || format!("PATCHES ({})", patches.get().len())}
                                </Tab>
                            </div>

                            <Tabs>
                                <TabPanel active=Signal::derive(move || active_tab.get() == "report")>
                                    <ReportView
                                        run_id=rid_signal
                                        stamp=Signal::derive(move || stamp.get())
                                        markdown_html=Signal::derive(move || markdown_html.get())
                                        markdown_raw=Signal::derive(move || markdown_raw.get())
                                    />
                                </TabPanel>
                                <TabPanel active=Signal::derive(move || active_tab.get() == "findings")>
                                    <FindingsTable findings=Signal::derive(move || findings.get()) />
                                </TabPanel>
                                <TabPanel active=Signal::derive(move || active_tab.get() == "patches")>
                                    <PatchList
                                        run_id=rid_signal
                                        patches=Signal::derive(move || patches.get())
                                        on_view_patch=on_view_patch
                                    />
                                </TabPanel>
                            </Tabs>
                        </div>
                    }.into_any()
                }}
            </section>

            <Dialog
                open=Signal::derive(move || diff_open.get())
                title="VISUALIZAÇÃO DO PATCH (SOMENTE LEITURA)"
                on_close=Callback::new(move |_: ()| diff_open.set(false))
            >
                <div class="mono muted" style="margin-bottom:0.5rem;">{move || diff_title.get()}</div>
                <pre class="diff-view scroll-area">{move || diff_content.get()}</pre>
            </Dialog>
        </div>
    }
}
