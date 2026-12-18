use leptos::prelude::*;

#[component]
pub fn DynamicForm() -> impl IntoView {
    view! {
        <div class="form-overlay hidden">
            <div class="form-dialog">
                <h3>"ENTRADA NECESSÁRIA"</h3>
                <p>"Preencha o campo solicitado pelo OpenCode."</p>
                <input type="text" placeholder="resposta" />
                <div class="form-actions">
                    <button class="btn">"ENVIAR"</button>
                    <button class="btn ghost">"CANCELAR"</button>
                </div>
            </div>
        </div>
    }
}
