use crate::error::{Result, ServerError};
use crate::history::History;
use crate::runs::RunService;
use opencode_security_shared::{RunFilter, RunRecord};
use tokio::sync::broadcast;

#[derive(Debug, Clone)]
pub enum ServerEvent {
    RunCreated { run_id: String },
    RunFinished { run_id: String },
    PermissionRequested { run_id: String, request_id: String },
    FormRequested { run_id: String, form_id: String },
}

pub struct EventHub {
    tx: broadcast::Sender<ServerEvent>,
}

impl EventHub {
    pub fn new(capacity: usize) -> (Self, broadcast::Receiver<ServerEvent>) {
        let (tx, rx) = broadcast::channel(capacity);
        (Self { tx }, rx)
    }

    pub fn publisher(&self) -> broadcast::Sender<ServerEvent> {
        self.tx.clone()
    }

    pub async fn run(mut self, mut rx: broadcast::Receiver<ServerEvent>) {
        while let Ok(evt) = rx.recv().await {
            tracing::info!("evento: {:?}", evt);
        }
    }
}

pub async fn reconcile_run(
    service: &RunService,
    history: &mut History,
    id: &str,
) -> Result<RunRecord> {
    let run = history.get_run(id)?.ok_or_else(|| ServerError::NotFound(id.into()))?;
    Ok(run)
}
