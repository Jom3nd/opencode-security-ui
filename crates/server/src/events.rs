//! Hub de eventos ao vivo (§7.7).
//! Redistribui eventos de execução aos clientes via broadcast Tokio.

use opencode_security_shared::run::ServerEvent;
use std::sync::Arc;
use tokio::sync::broadcast;

/// Hub central de eventos de execução.
#[derive(Debug, Clone)]
pub struct EventHub {
    tx: broadcast::Sender<ServerEvent>,
}

impl Default for EventHub {
    fn default() -> Self {
        Self::new()
    }
}

impl EventHub {
    pub fn new() -> Self {
        let (tx, _) = broadcast::channel(1024);
        Self { tx }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<ServerEvent> {
        self.tx.subscribe()
    }

    pub fn publish(&self, event: ServerEvent) {
        let _ = self.tx.send(event);
    }

    /// Mantém o hub vivo até receber sinal de encerramento.
    pub async fn run(self: Arc<Self>, notified: tokio::sync::watch::Receiver<bool>) {
        let mut stream = notified.clone();
        while stream.changed().await.is_ok() {
            if *stream.borrow() {
                break;
            }
        }
    }
}
