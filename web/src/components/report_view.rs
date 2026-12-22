//! Visualização de relatório: banner de verificação do stamp, Markdown sanitizado e downloads.

use crate::api;
use crate::components::nc::Alert;
use crate::view_model::StampStatus;
use leptos::prelude::*;

#[component]
pub fn ReportView(
    run_id: Signal<String>,
    stamp: Signal<StampStatus>,
    markdown_html: Signal<String>,
    markdown_raw: Signal<String>,
) -> impl IntoView {
    view! {
        <div class="report-view">
            {move || {
                let s = stamp.get();
                let variant = if s.verified { "info" } else { "warn" };
                view! {
                    <Alert variant=variant>
                        <strong>{format!("VERIFICAÇÃO: {} — ", s.label)}</strong>
                        {s.detail}
                    </Alert>
                }
            }}

            <div class="report-downloads">
                {move || {
                    let rid = run_id.get();
                    if rid.is_empty() {
                        view! { <div></div> }.into_any()
                    } else {
                        let md_url = api::report_download_url(&rid, "markdown", None);
                        let jsonl_url = api::report_download_url(&rid, "jsonl", None);
                        let sarif_url = api::report_download_url(&rid, "sarif", None);
                        let stamp_url = api::report_download_url(&rid, "stamp", None);
                        view! {
                            <div class="inline-actions">
                                <a class="btn" href=md_url target="_blank" rel="noopener">"BAIXAR MARKDOWN"</a>
                                <a class="btn" href=jsonl_url target="_blank" rel="noopener">"BAIXAR JSONL"</a>
                                <a class="btn" href=sarif_url target="_blank" rel="noopener">"BAIXAR SARIF"</a>
                                <a class="btn" href=stamp_url target="_blank" rel="noopener">"BAIXAR STAMP"</a>
                            </div>
                        }.into_any()
                    }
                }}
            </div>

            <div class="report-markdown card">
                {move || {
                    let html = markdown_html.get();
                    let raw = markdown_raw.get();
                    if !html.is_empty() {
                        // HTML foi sanitizado no servidor com Ammonia (default-src 'none').
                        view! { <div class="markdown-body" inner_html=html></div> }.into_any()
                    } else if !raw.is_empty() {
                        view! { <pre class="markdown-raw">{raw}</pre> }.into_any()
                    } else {
                        view! { <p class="note-text">"Nenhum conteúdo Markdown disponível para esta execução."</p> }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
