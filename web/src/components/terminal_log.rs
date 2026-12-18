use leptos::prelude::*;

#[component]
pub fn TerminalLog(run_id: impl Fn() -> String + Copy + 'static) -> impl IntoView {
    let entries = RwSignal::new(vec!["> aguardando eventos da sessão…".to_string()]);
    let autoscroll = RwSignal::new(true);

    let append = move |line: String| {
        entries.update(|e| {
            e.push(line);
            if e.len() > 500 {
                e.remove(0);
            }
        });
    };

    view! {
        <div class="terminal-card">
            <div class="terminal-header">
                <span>"SESSION_LOG"</span>
                <label>
                    <input
                        type="checkbox"
                        prop:checked=autoscroll
                    />
                    "auto-scroll"
                </label>
            </div>
            <div class="terminal-body" prop:scrollTop=move || if autoscroll.get() { 99999 } else { 0 }>
                {move || entries.get().iter().map(|l| view! { <div class="log-line">{l}</div> }).collect::<Vec<_>>()}
            </div>
        </div>
    }
}
