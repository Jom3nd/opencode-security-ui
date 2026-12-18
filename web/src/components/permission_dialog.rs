use leptos::prelude::*;

#[component]
pub fn PermissionDialog() -> impl IntoView {
    let open = RwSignal::new(false);
    let message = RwSignal::new(String::new());

    view! {
        <div class="dialog-overlay" class:hidden=move || !open.get()>
            <div class="dialog">
                <h3>"PERMISSÃO PENDENTE"</h3>
                <p>{move || message.get()}</p>
                <div class="dialog-actions">
                    <button class="btn" on:click=move |_| { open.set(false); }>
                        "REJEITAR"
                    </button>
                    <button class="btn primary" on:click=move |_| { open.set(false); }>
                        "PERMITIR (UMA VEZ)"
                    </button>
                    <button class="btn warn" on:click=move |_| { open.set(false); }>
                        "SEMPRE (CONFIRMAR)"
                    </button>
                </div>
            </div>
        </div>
    }
}
