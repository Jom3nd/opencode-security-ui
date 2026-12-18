use leptos::prelude::*;
use crate::state::AppState;
use crate::api::ApiClient;

#[component]
pub fn SettingsSheet() -> impl IntoView {
    let state = expect_context::<RwSignal<AppState>>();
    let api = expect_context::<ApiClient>();

    let open = RwSignal::new(false);
    let key_value = RwSignal::new(String::new());
    let reveal = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let message = RwSignal::new(String::new());

    let integration_id = RwSignal::new(String::new());

    let save_key = move |_| {
        let key = key_value.get();
        let id = integration_id.get();
        if key.is_empty() || id.is_empty() {
            message.set("Informe a integração e a chave".into());
            return;
        }
        saving.set(true);
        let api = api.clone();
        let state = state;
        spawn_local(async move {
            let res = api.connect_key(&id, &key).await;
            saving.set(false);
            key_value.set(String::new());
            match res {
                Ok(_) => message.set("Chave registrada na sessão do OpenCode".into()),
                Err(e) => message.set(format!("Falha: {}", e)),
            }
        });
    };

    view! {
        <div class="settings-overlay" class:hidden=move || !open.get()>
            <div class="settings-backdrop" on:click=move |_| open.set(false)></div>
            <div class="settings-panel">
                <button class="settings-close" on:click=move |_| open.set(false)>
                    "FECHAR"
                </button>
                <h2>"CONFIGURAÇÕES"</h2>
                <p class="note">
                    "Chaves são enviadas ao OpenCode e não são salvas por este aplicativo."
                </p>
                <div class="field">
                    <label>"Integração"</label>
                    <input
                        type="text"
                        prop:value=integration_id
                        on:input=move |ev| integration_id.set(event_target_value(&ev))
                        placeholder="ex.: openai"
                    />
                </div>
                <div class="field">
                    <label>"Chave"</label>
                    <div class="password-wrap">
                        <input
                            type=move || if reveal.get() { "text" } else { "password" }
                            prop:value=key_value
                            on:input=move |ev| key_value.set(event_target_value(&ev))
                            placeholder="••••••••"
                        />
                        <button
                            type="button"
                            class="reveal"
                            on:click=move |_| reveal.set(!reveal.get())
                        >
                            {move || if reveal.get() { "OCULTAR" } else { "MOSTRAR" }}
                        </button>
                    </div>
                </div>
                <button
                    class="btn primary"
                    disabled=saving
                    on:click=save_key
                >
                    {move || if saving.get() { "SALVANDO…" } else { "CONECTAR CHAVE" }}
                </button>
                <p class="hint">{move || message.get()}</p>
                <div class="divider"></div>
                <div class="field">
                    <label>"Modelo padrão"</label>
                    <select disabled=true>
                        <option>"(aguardando catálogo do OpenCode)"</option>
                    </select>
                </div>
                <div class="field">
                    <label>"Aparência"</label>
                    <div class="toggle-row">
                        <label>
                            <input
                                type="checkbox"
                                prop:checked=move || state.get().visual.get().scanlines
                                on:change=move |ev| {
                                    let v = event_target_checked(&ev);
                                    state.update(|s| s.visual.update(|vs| vs.scanlines = v));
                                }
                            />
                            "SCANLINES"
                        </label>
                        <label>
                            <input
                                type="checkbox"
                                prop:checked=move || state.get().visual.get().reduced_motion
                                on:change=move |ev| {
                                    let v = event_target_checked(&ev);
                                    state.update(|s| s.visual.update(|vs| vs.reduced_motion = v));
                                }
                            />
                            "MOVIMENTO REDUZIDO"
                        </label>
                    </div>
                </div>
            </div>
        </div>
    }
}
