//! Terminal de logs/mensagens reais da sessão OpenCode com auto-scroll e pausa.

use crate::view_model::LogEntry;
use leptos::prelude::*;

#[component]
pub fn TerminalLog(entries: Signal<Vec<LogEntry>>) -> impl IntoView {
    let autoscroll = RwSignal::new(true);

    view! {
        <div class="terminal">
            <div class="terminal-toolbar">
                <span class="terminal-title">"SESSION_LOG // EVENTOS REAIS"</span>
                <label class="toggle-inline">
                    <input
                        type="checkbox"
                        prop:checked=move || autoscroll.get()
                        on:change=move |ev| autoscroll.set(event_target_checked(&ev))
                    />
                    {move || if autoscroll.get() { "AUTO-SCROLL ON" } else { "PAUSADO" }}
                </label>
            </div>
            <div
                class="terminal-body scroll-area"
                prop:scrollTop=move || if autoscroll.get() { 999_999 } else { 0 }
            >
                {move || {
                    let list = entries.get();
                    if list.is_empty() {
                        view! {
                            <div class="terminal-line">
                                <span class="terminal-ts">"--:--"</span>
                                <span class="terminal-msg warn">"Aguardando eventos da sessão OpenCode…"</span>
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div>
                                {list.into_iter().map(|entry| {
                                    let cls = format!("terminal-msg {}", entry.level);
                                    view! {
                                        <div class="terminal-line">
                                            <span class="terminal-ts">{entry.ts}</span>
                                            <span class=cls>{entry.text}</span>
                                        </div>
                                    }
                                }).collect::<Vec<_>>()}
                            </div>
                        }.into_any()
                    }
                }}
            </div>
        </div>
    }
}
