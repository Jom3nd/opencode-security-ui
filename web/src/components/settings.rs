//! Sheet de configurações: conexão, chaves de integração, modelo e preferências visuais.

use crate::api;
use crate::components::nc::{Alert, Button, Input, Label, Select, Separator, Sheet};
use crate::state::{save_preferences, use_app_state};
use leptos::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn SettingsSheet(open: RwSignal<bool>, selected_model: RwSignal<String>) -> impl IntoView {
    let state = use_app_state();
    let integration_id = RwSignal::new(String::new());
    let key_value = RwSignal::new(String::new());
    let reveal = RwSignal::new(false);
    let saving = RwSignal::new(false);
    let status_msg = RwSignal::new(None::<(String, String)>);

    let on_connect_key = Callback::new(move |_: ()| {
        let id = integration_id.get().trim().to_string();
        let key = key_value.get().trim().to_string();
        if id.is_empty() || key.is_empty() {
            status_msg.set(Some((
                "warn".into(),
                "Informe a integração e a chave.".into(),
            )));
            return;
        }
        saving.set(true);
        status_msg.set(None);
        spawn_local(async move {
            let res = api::connect_key(&id, &key).await;
            // Limpa a chave da memória reativa imediatamente após o envio.
            key_value.set(String::new());
            reveal.set(false);
            saving.set(false);
            match res {
                Ok(_) => status_msg.set(Some((
                    "info".into(),
                    "Chave encaminhada ao OpenCode e descartada pela UI.".into(),
                ))),
                Err(e) => status_msg.set(Some(("error".into(), format!("Falha: {e}")))),
            }
        });
    });

    let toggle_scanlines = move |ev: web_sys::Event| {
        let checked = event_target_checked(&ev);
        state.prefs.update(|p| {
            p.scanlines = checked;
            save_preferences(p);
        });
    };

    let toggle_reduced_motion = move |ev: web_sys::Event| {
        let checked = event_target_checked(&ev);
        state.prefs.update(|p| {
            p.reduced_motion = checked;
            save_preferences(p);
        });
    };

    view! {
        <Sheet
            open=Signal::derive(move || open.get())
            on_close=Callback::new(move |_: ()| open.set(false))
            title="CONFIGURAÇÕES"
        >
            <section class="settings-section">
                <h3 class="section-subtitle">"CONEXÃO"</h3>
                <div class="kv-row">
                    <span class="kv-key">"STATUS"</span>
                    <span class=move || {
                        if state.connection.get().connected { "kv-val ok" } else { "kv-val err" }
                    }>
                        {move || if state.connection.get().connected { "ONLINE" } else { "OFFLINE" }}
                    </span>
                </div>
                <div class="kv-row">
                    <span class="kv-key">"URL"</span>
                    <span class="kv-val mono">
                        {move || {
                            let url = state.connection.get().url;
                            if url.is_empty() { "—".to_string() } else { url }
                        }}
                    </span>
                </div>
                <div class="kv-row">
                    <span class="kv-key">"VERSÃO"</span>
                    <span class="kv-val mono">
                        {move || state.connection.get().version.unwrap_or_else(|| "—".into())}
                    </span>
                </div>
            </section>

            <Separator />

            <section class="settings-section">
                <h3 class="section-subtitle">"CHAVES DE INTEGRAÇÃO"</h3>
                <p class="note-text">
                    "As chaves são encaminhadas diretamente ao OpenCode e nunca salvas por esta aplicação."
                </p>
                <div class="form-group">
                    <Label>"Integração"</Label>
                    <Input
                        value=Signal::derive(move || integration_id.get())
                        placeholder="ex.: openai, anthropic"
                        on_input=Callback::new(move |v| integration_id.set(v))
                    />
                    {move || {
                        let list = state.catalog.get().integrations;
                        if list.is_empty() {
                            view! { <div></div> }.into_any()
                        } else {
                            view! {
                                <div class="chip-row">
                                    {list.into_iter().map(|item| {
                                        let id = item.id.clone();
                                        let connected = item.connected;
                                        view! {
                                            <button
                                                type="button"
                                                class=if connected { "chip ok" } else { "chip" }
                                                on:click=move |_| integration_id.set(id.clone())
                                            >
                                                {item.name}
                                            </button>
                                        }
                                    }).collect::<Vec<_>>()}
                                </div>
                            }.into_any()
                        }
                    }}
                </div>
                <div class="form-group">
                    <Label>"Chave"</Label>
                    <div class="inline-row">
                        <Input
                            value=Signal::derive(move || key_value.get())
                            placeholder="••••••••"
                            input_type="password"
                            on_input=Callback::new(move |v| key_value.set(v))
                        />
                    </div>
                </div>
                <Button
                    class="primary"
                    disabled=saving.get()
                    on_click=on_connect_key
                >
                    {move || if saving.get() { "CONECTANDO…" } else { "CONECTAR CHAVE" }}
                </Button>
                {move || status_msg.get().map(|(variant, msg)| view! {
                    <div style="margin-top:0.75rem;">
                        <Alert variant=variant>{msg}</Alert>
                    </div>
                })}
            </section>

            <Separator />

            <section class="settings-section">
                <h3 class="section-subtitle">"MODELO PADRÃO"</h3>
                <div class="form-group">
                    <Label>"Modelo"</Label>
                    <Select
                        value=Signal::derive(move || selected_model.get())
                        on_change=Callback::new(move |v| selected_model.set(v))
                    >
                        <option value="">"Padrão do OpenCode"</option>
                        {move || state.catalog.get().models.into_iter().map(|m| {
                            let label = if m.enabled {
                                m.name.clone()
                            } else {
                                format!("{} (desativado)", m.name)
                            };
                            view! {
                                <option value=m.id>{label}</option>
                            }
                        }).collect::<Vec<_>>()}
                    </Select>
                </div>
            </section>

            <Separator />

            <section class="settings-section">
                <h3 class="section-subtitle">"APARÊNCIA"</h3>
                <label class="toggle-item">
                    <input
                        type="checkbox"
                        prop:checked=move || state.prefs.get().scanlines
                        on:change=toggle_scanlines
                    />
                    "SCANLINES E GRADE"
                </label>
                <label class="toggle-item">
                    <input
                        type="checkbox"
                        prop:checked=move || state.prefs.get().reduced_motion
                        on:change=toggle_reduced_motion
                    />
                    "MOVIMENTO REDUZIDO"
                </label>
            </section>
        </Sheet>
    }
}
