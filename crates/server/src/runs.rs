use crate::error::{Result, ServerError};
use crate::history::History;
use crate::opencode::OpenCodeClient;
use opencode_security_shared::{
    ArtifactKind, CreateRunRequest, Operation, PatchSelection, RunRecord, RunState,
};
use std::sync::Arc;

pub struct RunService {
    history: Arc<tokio::sync::Mutex<History>>,
    pub opencode: Arc<OpenCodeClient>,
    event_tx: tokio::sync::broadcast::Sender<crate::events::ServerEvent>,
}

impl RunService {
    pub fn new(history: Arc<tokio::sync::Mutex<History>>, opencode: OpenCodeClient) -> Result<Self> {
        let (tx, _) = tokio::sync::broadcast::channel(256);
        Ok(Self {
            history,
            opencode: Arc::new(opencode),
            event_tx: tx,
        })
    }

    pub fn event_tx(&self) -> tokio::sync::broadcast::Sender<crate::events::ServerEvent> {
        self.event_tx.clone()
    }

    pub async fn create_run(&self, req: CreateRunRequest) -> Result<RunRecord> {
        req.validate_directory()?;
        let spec = req.command_spec()?;

        let mut hist = self.history.lock().await;
        let mut run: RunRecord = req.into();
        run.state = RunState::Connecting;
        hist.insert_run(&run)?;

        let session = self.opencode.create_session(&run.directory, &run.title, &run.id).await?;
        run.session_id = Some(session.id.clone());
        run.state = RunState::Running;
        hist.update_run(&run.id, RunState::Running, None, None, None)?;

        let opencode = self.opencode.clone();
        let run_id = run.id.clone();
        let tx = self.event_tx.clone();
        let directory = run.directory.clone();
        tokio::spawn(async move {
            let _ = opencode.run_command(&session.id, &spec.name, &spec.text).await;
            let _ = tx.send(crate::events::ServerEvent::RunFinished { run_id });
        });

        Ok(run)
    }

    pub async fn cancel_run(&self, id: &str) -> Result<RunRecord> {
        let mut hist = self.history.lock().await;
        let run = hist.get_run(id)?.ok_or_else(|| ServerError::NotFound(id.into()))?;
        let sid = run.session_id.ok_or_else(|| ServerError::NotFound(id.into()))?;
        self.opencode.interrupt(&sid).await?;
        hist.update_run(id, RunState::Interrupted, None, None, None)?;
        Ok(hist.get_run(id)?.unwrap())
    }

    pub async fn sync_run(&self, id: &str) -> Result<RunRecord> {
        let hist = self.history.lock().await;
        hist.get_run(id)?.ok_or_else(|| ServerError::NotFound(id.into()))
    }

    pub async fn list_runs(&self, filter: &opencode_security_shared::RunFilter) -> Result<Vec<RunRecord>> {
        let hist = self.history.lock().await;
        hist.list_runs(filter)
    }

    pub async fn artifact_names(&self, _run_id: &str, _kind: ArtifactKind) -> Result<Vec<String>> {
        Ok(vec![])
    }

    pub async fn read_artifact(&self, _run_id: &str, _kind: ArtifactKind, _name: Option<&str>) -> Result<String> {
        Err(ServerError::NotFound("artefato não disponível".into()))
    }
}
