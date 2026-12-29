//! Endpoints de terminal: info e WebSocket PTY (same-origin).

use crate::terminal::{
    StartRequest, TerminalMode, default_directory, opencode_available, origin_allowed,
    parse_start_message, shell_spec, spawn_opencode, spawn_shell,
};
use axum::{
    Json,
    extract::ws::{Message, WebSocket, WebSocketUpgrade},
    http::StatusCode,
    response::IntoResponse,
};
use futures_util::{SinkExt, StreamExt};
use tokio::sync::mpsc;
use tracing::{error, info, warn};

/// `GET /api/terminal/info` — retorna shell padrão, diretório inicial e se opencode está disponível.
pub async fn info() -> impl IntoResponse {
    let (shell, args) = shell_spec();
    let shell_label = if args.is_empty() {
        shell
    } else {
        format!("{} {}", shell, args.join(" "))
    };
    Json(serde_json::json!({
        "shell": shell_label,
        "default_directory": default_directory().to_string_lossy(),
        "opencode_available": opencode_available(),
    }))
}

/// `GET /api/terminal/ws` — upgrade WebSocket same-origin; primeira mensagem deve ser JSON `start`.
pub async fn ws(ws: WebSocketUpgrade, headers: axum::http::HeaderMap) -> impl IntoResponse {
    let origin = headers
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .map(str::trim);
    let host = headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .map(str::trim);

    if !origin_allowed(origin, host) {
        warn!(
            "WebSocket terminal rejeitado: origin={:?} host={:?}",
            origin, host
        );
        return (StatusCode::FORBIDDEN, "origin não permitida").into_response();
    }

    ws.max_message_size(256 * 1024).on_upgrade(handle_socket)
}

async fn handle_socket(mut socket: WebSocket) {
    // Espera primeira mensagem JSON do tipo "start"
    let Some(msg) = socket.next().await else {
        return;
    };
    let start: StartRequest = match msg {
        Ok(Message::Text(text)) => match parse_start_message(&text) {
            Ok(req) => req,
            Err(e) => {
                let _ = socket
                    .send(Message::Text(
                        serde_json::json!({ "type": "error", "message": e })
                            .to_string()
                            .into(),
                    ))
                    .await;
                return;
            }
        },
        _ => {
            let _ = socket
                .send(Message::Text(
                    serde_json::json!({ "type": "error", "message": "primeira mensagem deve ser texto JSON start" }).to_string().into(),
                ))
                .await;
            return;
        }
    };

    // Spawn PTY conforme modo
    let session_result = match start.mode {
        TerminalMode::Shell => {
            info!("spawn shell no diretório: {}", start.directory.display());
            spawn_shell(&start.directory, start.cols, start.rows)
        }
        TerminalMode::Opencode => {
            info!("spawn opencode no diretório: {}", start.directory.display());
            spawn_opencode(
                &start.directory,
                start.model.as_deref(),
                start.cols,
                start.rows,
            )
        }
    };

    let mut session = match session_result {
        Ok(s) => {
            info!("PTY iniciado com sucesso, modo={}", start.mode.as_str());
            s
        }
        Err(e) => {
            error!("falha ao iniciar PTY (modo={}): {}", start.mode.as_str(), e);
            let _ = socket
                .send(Message::Text(
                    serde_json::json!({ "type": "error", "message": e })
                        .to_string()
                        .into(),
                ))
                .await;
            return;
        }
    };

    let _ = socket
        .send(Message::Text(
            serde_json::json!({ "type": "started", "mode": start.mode.as_str() })
                .to_string()
                .into(),
        ))
        .await;

    // Canal para saída do PTY -> WebSocket (binário)
    let (tx, mut rx) = mpsc::unbounded_channel::<Vec<u8>>();

    // Thread leitora do PTY (leitura bloqueante fora do runtime tokio)
    if let Some(mut reader) = session.take_reader() {
        std::thread::spawn(move || {
            let mut buf = vec![0u8; 8192];
            loop {
                match reader.read(&mut buf) {
                    Ok(0) => {
                        eprintln!("[terminal] PTY EOF");
                        break;
                    }
                    Ok(n) => {
                        let chunk = buf[..n].to_vec();
                        if tx.send(chunk).is_err() {
                            break;
                        }
                    }
                    Err(e) => {
                        eprintln!("[terminal] erro lendo PTY: {e}");
                        break;
                    }
                }
            }
        });
    } else {
        eprintln!("[terminal] PTY sem reader");
    }

    let (mut sink, mut stream) = socket.split();

    // Task: envia chunks do PTY para o WebSocket
    let pty_to_ws = tokio::spawn(async move {
        while let Some(chunk) = rx.recv().await {
            if let Err(e) = sink.send(Message::Binary(chunk.into())).await {
                eprintln!("[terminal] erro enviando ao WebSocket: {e}");
                break;
            }
        }
        eprintln!("[terminal] task PTY->WS encerrada");
    });

    // Loop principal: processa mensagens do cliente
    while let Some(msg) = stream.next().await {
        match msg {
            Ok(Message::Text(text)) => {
                if let Ok(json) = serde_json::from_str::<serde_json::Value>(&text) {
                    if let Some(t) = json.get("type").and_then(|v| v.as_str()) {
                        match t {
                            "input" => {
                                if let Some(data) = json.get("data").and_then(|v| v.as_str()) {
                                    let _ = session.write(data.as_bytes());
                                }
                            }
                            "resize" => {
                                if let (Some(cols), Some(rows)) = (
                                    json.get("cols").and_then(|v| v.as_u64()),
                                    json.get("rows").and_then(|v| v.as_u64()),
                                ) {
                                    let _ = session.resize(cols as usize, rows as usize);
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
            Ok(Message::Binary(_)) => {
                // Ignorado; cliente só envia texto
            }
            Ok(Message::Close(_)) => break,
            Ok(_) => {}
            Err(e) => {
                warn!("erro WebSocket terminal: {}", e);
                break;
            }
        }
    }

    // Limpeza
    session.kill();
    pty_to_ws.abort();
    info!("sessão terminal encerrada (mode={})", start.mode.as_str());
}
