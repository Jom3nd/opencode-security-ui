//! PÃ¡gina Terminal â€” modal central com xterm.js, diretÃ³rio, modelo e controles.

use crate::api;
use crate::components::nc::{Alert, Button, Dialog, Input, Select};
use crate::state::{use_app_state, use_route_state};
use crate::terminal_bridge::{clear, dispose, focus, mount, start, stop};
use crate::view_model::{parent_directory, parse_fs_entries};
use gloo_timers::callback::Timeout;
use leptos::prelude::*;
use std::rc::Rc;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn TerminalPage() -> impl IntoView {
    let state = use_app_state();
    let route_state = use_route_state();
    let selected_model =
        use_context::<RwSignal<String>>().unwrap_or_else(|| RwSignal::new(String::new()));

    // Modal state
    let modal_open = RwSignal::new(true);
    let closing = RwSignal::new(false);

    // Terminal state
    let directory = RwSignal::new(String::new());
    let shell_label = RwSignal::new(String::new());
    let opencode_available = RwSignal::new(false);

    // Status
    let status = RwSignal::new("stopped".to_string()); // stopped | starting | running | error
    let status_mode = RwSignal::new("shell".to_string());
    let status_msg = RwSignal::new(String::new());
    let error_msg = RwSignal::new(None::<String>);

    // Directory picker state
    let picker_open = RwSignal::new(false);
    let picker_path = RwSignal::new(String::new());
    let picker_entries = RwSignal::new(Vec::<crate::view_model::DirEntry>::new());
    let picker_loading = RwSignal::new(false);
    let picker_error = RwSignal::new(None::<String>);

    // Status closure for bridge
    let status_closure = Rc::new(Closure::<dyn FnMut(String)>::new(move |json: String| {
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&json) {
            let s = val
                .get("state")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if !s.is_empty() {
                status.set(s.clone());
            }
            if let Some(m) = val.get("mode").and_then(|v| v.as_str()) {
                status_mode.set(m.to_string());
            }
            if let Some(m) = val.get("message").and_then(|v| v.as_str()) {
                status_msg.set(m.to_string());
                if s == "error" {
                    error_msg.set(Some(m.to_string()));
                }
            }
        }
    }));

    // Carrega info do terminal ao montar
    Effect::new(move |_| {
        spawn_local(async move {
            match api::terminal_info().await {
                Ok(info) => {
                    let shell = info.get("shell").and_then(|v| v.as_str()).unwrap_or("");
                    let dir = info
                        .get("default_directory")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let avail = info
                        .get("opencode_available")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    shell_label.set(shell.to_string());
                    directory.set(dir.to_string());
                    opencode_available.set(avail);
                    picker_path.set(dir.to_string());
                }
                Err(e) => {
                    error_msg.set(Some(format!("Falha ao carregar info do terminal: {e}")));
                    status.set("error".to_string());
                }
            }
        });
    });

    // Monta o terminal e inicia shell automaticamente
    Effect::new(move |_| {
        if !directory.get().is_empty() {
            let _ = mount("terminal-host", &status_closure);
            let _ = start(&serde_json::json!({
                "mode": "shell",
                "directory": directory.get(),
                "model": "",
                "cols": 0,
                "rows": 0
            }));
        }
    });

    // Cleanup ao desmontar
    on_cleanup(move || {
        let _ = dispose();
    });

    // Fecha modal e navega de volta
    let close_modal = move |_| {
        closing.set(true);
        let route_state = route_state;
        Timeout::new(200, move || {
            route_state.route.set(crate::state::Route::Console);
        })
        .forget();
    };

    let load_dir = move |path: String| {
        picker_loading.set(true);
        picker_error.set(None);
        picker_path.set(path.clone());
        spawn_local(async move {
            match api::fs_list(&path).await {
                Ok(val) => {
                    let entries = parse_fs_entries(&val, &path);
                    picker_entries.set(entries);
                }
                Err(e) => {
                    picker_entries.set(Vec::new());
                    picker_error.set(Some(e));
                }
            }
            picker_loading.set(false);
        });
    };

    let open_picker = move |_| {
        let initial = if !directory.get().is_empty() {
            directory.get()
        } else {
            picker_path.get()
        };
        picker_open.set(true);
        load_dir(initial);
    };

    let select_dir = move |path: String| {
        directory.set(path.clone());
        picker_path.set(path);
        picker_open.set(false);
    };

    let go_up = move |_| {
        if let Some(parent) = parent_directory(&picker_path.get()) {
            load_dir(parent);
        }
    };

    let start_session = move |mode: &str| {
        let dir = directory.get();
        if dir.trim().is_empty() {
            error_msg.set(Some("Selecione um diretÃ³rio".to_string()));
            return;
        }
        error_msg.set(None);
        let model = if mode == "opencode" {
            selected_model.get()
        } else {
            String::new()
        };
        let options = serde_json::json!({
            "mode": mode,
            "directory": dir,
            "model": model,
            "cols": 0,
            "rows": 0
        });
        let _ = start(&options);
    };

    let handle_stop = move |_| {
        let _ = stop();
    };

    let handle_clear = move |_| {
        let _ = clear();
    };

    let handle_focus = move |_| {
        let _ = focus();
    };

    // Status badge class
    let status_class = Signal::derive(move || match status.get().as_ref() {
        "starting" => "terminal-modal-status starting",
        "running" => "terminal-modal-status running",
        "error" => "terminal-modal-status error",
        _ => "terminal-modal-status stopped",
    });

    let status_text = Signal::derive(move || match status.get().as_ref() {
        "starting" => format!("INICIANDO {}", status_mode.get().to_uppercase()),
        "running" => format!("{} ATIVO", status_mode.get().to_uppercase()),
        "error" => format!("ERRO: {}", status_msg.get()),
        _ => "PARADO".to_string(),
    });

    view! {
        <Show when=move || modal_open.get() fallback=|| ()>
            <div class=move || format!("terminal-modal-overlay{}", if closing.get() { " closing" } else { "" })>
                <div class=move || format!("terminal-modal{}", if closing.get() { " closing" } else { "" })>
                    <header class="terminal-modal-header">
                        <h2 class="terminal-modal-title">"TERMINAL"</h2>
                        <span class=move || status_class.get()>{move || status_text.get()}</span>
                        <button
                            type="button"
                            class="terminal-modal-close"
                            on:click=close_modal
                            aria-label="Fechar terminal"
                        >
                            <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                                <line x1="18" y1="6" x2="6" y2="18"></line>
                                <line x1="6" y1="6" x2="18" y2="18"></line>
                            </svg>
                        </button>
                    </header>

                    <div class="terminal-modal-toolbar">
                        <div class="terminal-toolbar-group">
                            <span class="terminal-toolbar-label">"DiretÃ³rio"</span>
                            <div class="picker-bar" style="display: flex; gap: 0.45rem;">
                                <Input
                                    class="terminal-toolbar-input"
                                    value=directory
                                    on_input=Callback::new(move |val: String| directory.set(val))
                                    placeholder="Caminho absoluto"
                                />
                                <Button class="secondary sm" on:click=open_picker>
                                    "PROCURAR"
                                </Button>
                            </div>
                        </div>

                        <div class="terminal-toolbar-group">
                            <span class="terminal-toolbar-label">"Modelo"</span>
                            <Select
                                class="terminal-toolbar-select"
                                value=Signal::derive(move || selected_model.get())
                                on_change=Callback::new(move |v: String| selected_model.set(v))
                            >
                                <option value="">"PadrÃ£o do OpenCode"</option>
                                {move || state.catalog.get().models.into_iter().map(|m| {
                                    view! {
                                        <option value=m.id>{m.name}</option>
                                    }
                                }).collect::<Vec<_>>()}
                            </Select>
                        </div>

                        <div class="terminal-toolbar-actions">
                            <Button
                                class="primary sm"
                                on:click=move |_| {
                                    if opencode_available.get() {
                                        start_session("opencode");
                                    }
                                }
                            >
                                "INICIAR OPENCODE"
                            </Button>
                            <Button class="secondary sm" on:click=move |_| start_session("shell")>
                                "SHELL"
                            </Button>
                            <Button class="secondary sm" on:click=handle_stop>
                                "PARAR"
                            </Button>
                            <Button class="ghost sm" on:click=handle_clear>
                                "LIMPAR"
                            </Button>
                            <Button class="ghost sm" on:click=handle_focus>
                                "FOCO"
                            </Button>
                        </div>
                    </div>

                    <div class="terminal-modal-host">
                        <div id="terminal-host" class="terminal-host"></div>
                    </div>

                    {move || error_msg.get().map(|msg| view! {
                        <Alert variant="error">{msg}</Alert>
                    })}

                    <Dialog open=picker_open on_close=Callback::new(move |_| picker_open.set(false))>
                        <div class="dialog-header">
                            <h3>"Selecionar DiretÃ³rio"</h3>
                            <Button class="ghost sm" on:click=close_modal>"âœ•"</Button>
                        </div>
                        <div class="picker-bar">
                            <Input
                                class="picker-bar-input"
                                value=picker_path
                                on_input=Callback::new(move |val: String| {
                                    if val.ends_with('/') || val.ends_with('\\') {
                                        load_dir(val);
                                    }
                                })
                                placeholder="Digite o caminho e pressione Enter"
                            />
                        </div>
                        <div class="picker-actions" style="display: flex; gap: 0.5rem; margin-top: 0.5rem;">
                            <Button class="secondary sm" on:click=go_up>
                                "ACIMA"
                            </Button>
                            <Button class="primary sm" on:click=move |_| select_dir(picker_path.get())>
                                "SELECIONAR ESTA PASTA"
                            </Button>
                        </div>
                        <div class="picker-list" style="max-height: 300px; overflow-y: auto; border: 1px solid var(--panel-border); border-radius: 4px; margin-top: 0.75rem;">
                            {move || picker_loading.get().then(|| view! {
                                <div class="center-pad" style="padding: 1rem;">
                                    <crate::components::nc::Spinner />
                                    <span style="margin-left: 0.5rem;">"Carregando..."</span>
                                </div>
                            })}
                            {move || picker_error.get().map(|e| view! {
                                <div class="alert error" style="margin: 0.5rem;">{e}</div>
                            })}
                            {move || picker_entries.get().into_iter().map(|entry| {
                                let is_dir = entry.path.ends_with('/') || entry.path.ends_with('\\');
                                let path = entry.path.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="picker-item"
                                        on:click=move |_| {
                                            if is_dir {
                                                let new_path = if is_dir { path.clone() } else { format!("{path}/") };
                                                load_dir(new_path);
                                            } else {
                                                select_dir(path.clone());
                                            }
                                        }
                                    >
                                        {entry.name}
                                    </button>
                                }
                            }).collect::<Vec<_>>()}
                        </div>
                    </Dialog>
                </div>
            </div>
        </Show>
    }
}



