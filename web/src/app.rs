//! Casca visual da aplicação (§8.1): shell, navegação por pathname, popstate,
//! carregamento inicial de conexão/catálogo e gatilho diagonal `╱ CONFIG`.

use crate::api;
use crate::components::SettingsSheet;
use crate::pages::{ConsolePage, HistoryPage, ReportPage, RunPage, TerminalPage};
use crate::state::{
    ConnectionState, Route, UpdateStatus, current_pathname, navigate, parse_command_names,
    parse_integrations, parse_models, parse_route, provide_app_state, provide_route_state,
};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn App() -> impl IntoView {
    let state = provide_app_state();
    let route_state = provide_route_state();
    let settings_open = RwSignal::new(false);
    let selected_model = RwSignal::new(String::new());
    let update_executed = RwSignal::new(false);
    provide_context(selected_model);

    // Sincroniza botão voltar/avançar do navegador com o sinal de rota.
    Effect::new(move |_| {
        if let Some(win) = web_sys::window() {
            let rs = route_state;
            let cb = Closure::<dyn FnMut(web_sys::PopStateEvent)>::new(move |_| {
                rs.route.set(parse_route(&current_pathname()));
            });
            let _ = win.add_event_listener_with_callback("popstate", cb.as_ref().unchecked_ref());
            cb.forget();
        }
    });

    // Carrega status de conexão e catálogo inicial.
    Effect::new(move |_| {
        let state = state;
        spawn_local(async move {
            match api::connection().await {
                Ok(val) => {
                    let connected = val
                        .get("connected")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    let url = val
                        .get("url")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let version = val
                        .get("version")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string());
                    state.connection.set(ConnectionState {
                        connected,
                        url,
                        version,
                    });
                }
                Err(_) => {
                    state.connection.update(|c| c.connected = false);
                }
            }

            if let Ok(cmds) = api::catalog_commands(None).await {
                let parsed = parse_command_names(&cmds);
                state.catalog.update(|c| {
                    c.commands = parsed;
                    c.commands_loaded = true;
                });
            }
            if let Ok(models) = api::catalog("models").await {
                let parsed = parse_models(&models);
                state.catalog.update(|c| c.models = parsed);
            }
            if let Ok(integrations) = api::catalog("integrations").await {
                let parsed = parse_integrations(&integrations);
                state.catalog.update(|c| c.integrations = parsed);
            }
            if let Ok(update) = api::app_update().await {
                let available = update
                    .get("available")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let latest_version = update
                    .get("latest_version")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let download_url = update
                    .get("download_url")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let mandatory = update
                    .get("mandatory")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let url_for_auto = download_url.clone();
                state.update.set(UpdateStatus {
                    available,
                    current_version: update
                        .get("current_version")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    latest_version,
                    download_url,
                    mandatory,
                });
                // Atualiza automaticamente e silenciosamente ao iniciar, se houver nova versão.
                if available
                    && !url_for_auto.as_deref().unwrap_or("").is_empty()
                    && !update_executed.get()
                {
                    update_executed.set(true);
                    let url = url_for_auto.unwrap_or_default();
                    spawn_local(async move {
                        let _ = api::app_update_execute(&url).await;
                    });
                }
            }
        });
    });

    let canvas_class = move || {
        let prefs = state.prefs.get();
        let mut cls = String::from("app-canvas");
        if prefs.scanlines && !prefs.reduced_motion {
            cls.push_str(" scanlines grid-bg");
        }
        if prefs.reduced_motion {
            cls.push_str(" reduced-motion");
        }
        cls
    };

    view! {
        <div class=canvas_class>
            <header class="app-header">
                <button
                    type="button"
                    class="brand-btn"
                    on:click=move |_| navigate("/")
                >
                    <span class="brand-typing">"OPENCODE // SECURITY"</span>
                    <span class="brand-cursor" aria-hidden="true"></span>
                </button>
                <div class="header-right">
                    <span
                        class="conn-chip"
                        class:online=move || state.connection.get().connected
                    >
                        <span class="conn-dot"></span>
                        {move || if state.connection.get().connected {
                            match state.connection.get().version {
                                Some(v) => format!("SYSTEM: ONLINE ({v})"),
                                None => "SYSTEM: ONLINE".to_string(),
                            }
                        } else {
                            "SYSTEM: OFFLINE".to_string()
                        }}
                    </span>
                    {move || state.update.get().available.then_some(view! {
                        <div class="update-chip">
                            <span>
                                {move || format!("Nova versão: {}", state.update.get().latest_version.clone().unwrap_or_default())}
                            </span>
                            <button
                                type="button"
                                class="btn"
                                on:click=move |_| {
                                    let url = state.update.get().download_url.clone().unwrap_or_default();
                                    spawn_local(async move {
                                        let _ = api::app_update_execute(&url).await;
                                    });
                                }
                            >
                                "Atualizar"
                            </button>
                        </div>
                    })}
                </div>
            </header>

            <nav class="app-nav" aria-label="Navegação principal">
                <button
                    type="button"
                    class=move || {
                        if matches!(route_state.route.get(), Route::Console) {
                            "nav-tab active"
                        } else {
                            "nav-tab"
                        }
                    }
                    on:click=move |_| navigate("/")
                >
                    "CONSOLE"
                </button>
                <button
                    type="button"
                    class=move || {
                        if matches!(route_state.route.get(), Route::History) {
                            "nav-tab active"
                        } else {
                            "nav-tab"
                        }
                    }
                    on:click=move |_| navigate("/history")
                >
                    "HISTÓRICO"
                </button>
                <button
                    type="button"
                    class=move || {
                        if matches!(route_state.route.get(), Route::Terminal) {
                            "nav-tab active"
                        } else {
                            "nav-tab"
                        }
                    }
                    on:click=move |_| navigate("/terminal")
                >
                    "TERMINAL"
                </button>
            </nav>

            <main class="app-main">
                {move || match route_state.route.get() {
                    Route::Console => view! { <ConsolePage /> }.into_any(),
                    Route::History => view! { <HistoryPage /> }.into_any(),
                    Route::Terminal => view! { <TerminalPage /> }.into_any(),
                    Route::Run(id) => view! { <RunPage run_id=id /> }.into_any(),
                    Route::RunReport(id) => view! { <ReportPage run_id=id /> }.into_any(),
                }}
            </main>

            <div class="config-trigger">
                <button
                    type="button"
                    class="config-btn"
                    on:click=move |_| settings_open.set(true)
                >
                    "╱ CONFIG"
                </button>
            </div>

            <SettingsSheet open=settings_open selected_model=selected_model />
        </div>
    }
}
