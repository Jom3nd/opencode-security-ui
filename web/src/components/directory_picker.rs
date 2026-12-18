use leptos::prelude::*;

#[component]
pub fn DirectoryPicker() -> impl IntoView {
    view! {
        <div class="directory-picker">
            <p class="hint">
                "Selecione o repositório no servidor local. O aplicativo não faz upload do código."
            </p>
            <button class="btn ghost small">"NOVEAR PASTAS…"</button>
        </div>
    }
}
