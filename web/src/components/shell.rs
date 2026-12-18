use leptos::prelude::*;
use crate::components::status::ConnectionStatus;
use crate::components::settings::SettingsSheet;

#[component]
pub fn AppShell(children: Children) -> impl IntoView {
    view! {
        <div class="app-shell">
            <header class="shell-header">
                <div class="brand">
                    <span class="brand-mark">"OPENCODE"</span>
                    <span class="brand-div">//</span>
                    <span class="brand-name">"SECURITY"</span>
                </div>
                <ConnectionStatus />
                <nav class="shell-nav">
                    <a class="nav-link active" href="/">"CONSOLE"</a>
                    <a class="nav-link" href="/history">"HISTÓRICO"</a>
                </nav>
                <button class="config-trigger" title="Configurações">
                    <span class="diag-label">"╱ CONFIG"</span>
                </button>
                <SettingsSheet />
            </header>
            <main class="shell-main">
                {children()}
            </main>
        </div>
    }
}
