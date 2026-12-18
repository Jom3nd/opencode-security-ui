use leptos::prelude::*;

#[component]
pub fn ReportView(run_id: impl Fn() -> String + Copy + 'static) -> impl IntoView {
    view! {
        <div class="report-view">
            <div class="verification-banner warn">
                <strong>"VERIFICAÇÃO:"</strong> "não confirmada nos artefatos disponíveis"
            </div>
            <div class="markdown-doc">
                <p>"O relatório Markdown será renderizado aqui após a leitura do artefato do servidor."</p>
            </div>
            <div class="downloads">
                <a class="btn ghost" href="#" download>"BAIXAR MARKDOWN"</a>
                <a class="btn ghost" href="#" download>"BAIXAR JSONL"</a>
                <a class="btn ghost" href="#" download>"BAIXAR SARIF"</a>
            </div>
        </div>
    }
}
