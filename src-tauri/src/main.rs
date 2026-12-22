#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use opencode_security_server::{
    AppState, config::ServerConfig, events::EventHub, history::History, http::build_router,
    opencode::OpenCodeClient,
};
use secrecy::ExposeSecret;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{WebviewUrl, WebviewWindowBuilder};
use url::Url;

fn resolve_dist_dir() -> Option<PathBuf> {
    if let Ok(explicit) = std::env::var("OPENCODE_SECURITY_DIST") {
        let p = PathBuf::from(explicit);
        if p.join("index.html").is_file() {
            return Some(p);
        }
    }

    let mut candidates = Vec::new();
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("web").join("dist"));
        candidates.push(cwd.join("dist"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("dist"));
            candidates.push(dir.join("web").join("dist"));
            candidates.push(dir.join("resources").join("dist"));
        }
    }
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../web/dist"));

    candidates
        .into_iter()
        .find(|p| p.join("index.html").is_file())
}

fn spawn_embedded_server() -> Result<SocketAddr, String> {
    if let Some(dist) = resolve_dist_dir() {
        // Definido antes de iniciar threads do servidor Axum.
        unsafe {
            std::env::set_var("OPENCODE_SECURITY_DIST", dist);
        }
    }

    let mut config = ServerConfig::from_env().map_err(|e| format!("config: {e}"))?;
    // Porta efêmera em loopback evita conflitos com outras instâncias ou com o OpenCode (4096).
    config.bind_addr = SocketAddr::from(([127, 0, 0, 1], 0));

    let history = History::open(&config.database_path).map_err(|e| format!("histórico: {e}"))?;
    history.reconcile().map_err(|e| format!("reconcile: {e}"))?;

    let client = OpenCodeClient::new(
        &config.public_url(),
        config
            .opencode_token
            .clone()
            .map(|t| t.expose_secret().clone()),
    );
    let events = Arc::new(EventHub::new());
    let state = Arc::new(AppState {
        config,
        client,
        history,
        events,
    });

    let std_listener =
        std::net::TcpListener::bind("127.0.0.1:0").map_err(|e| format!("bind loopback: {e}"))?;
    std_listener
        .set_nonblocking(true)
        .map_err(|e| format!("nonblocking: {e}"))?;
    let local_addr = std_listener
        .local_addr()
        .map_err(|e| format!("local_addr: {e}"))?;

    std::thread::Builder::new()
        .name("opencode-security-server".into())
        .spawn(move || {
            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("falha ao iniciar runtime tokio: {e}");
                    return;
                }
            };
            rt.block_on(async move {
                let listener = match tokio::net::TcpListener::from_std(std_listener) {
                    Ok(l) => l,
                    Err(e) => {
                        eprintln!("falha ao converter listener: {e}");
                        return;
                    }
                };
                let router = build_router(state);
                eprintln!("opencode-security-tauri embedded server on http://{local_addr}");
                if let Err(e) = axum::serve(listener, router.into_make_service()).await {
                    eprintln!("servidor embutido encerrado com erro: {e}");
                }
            });
        })
        .map_err(|e| format!("spawn server thread: {e}"))?;

    Ok(local_addr)
}

fn main() {
    let addr = spawn_embedded_server().expect("falha ao iniciar servidor local embutido");
    let app_url: Url = format!("http://{addr}/")
        .parse()
        .expect("URL loopback inválida");

    tauri::Builder::default()
        .setup(move |app| {
            WebviewWindowBuilder::new(app, "main", WebviewUrl::External(app_url.clone()))
                .title("OpenCode Security UI")
                .inner_size(1280.0, 820.0)
                .min_inner_size(900.0, 600.0)
                .center()
                .build()?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao executar aplicação Tauri");
}
