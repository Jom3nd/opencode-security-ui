use leptos::prelude::*;

#[component]
pub fn Prerequisites() -> impl IntoView {
    view! {
        <div class="prerequisites">
            <h3>"PRÉ-REQUISITOS"</h3>
            <ul class="check-list">
                <li class="ok">"OpenCode v2.5.1 instalado e acessível"</li>
                <li class="ok">"Python 3.9+ no PATH"</li>
                <li class="warn">"skill opencode-security instalado no repositório alvo"</li>
                <li class="warn">"osv-scanner opcional para dependências offline"</li>
            </ul>
            <p class="note">
                "Este aplicativo não instala nem configura o OpenCode automaticamente."
            </p>
        </div>
    }
}
