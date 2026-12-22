//! Persistência do histórico de execuções (§7.6).
//! Armazena apenas metadados — nunca chaves, tokens, logs integrais ou código.
//! Implementado como arquivo JSON (substituto puro-Rust do SQLite, já que não
//! há compilador C disponível no ambiente de build).

use crate::error::ServerError;
use opencode_security_shared::{RunFilter, RunRecord, RunState};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Arquivo único que guarda todos os registros de histórico como um JSON array.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct HistoryFile {
    runs: Vec<RunRecord>,
}

/// Registro de histórico com campos de contagem de findings extraídos dos
/// artefatos (§7.6).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistorySummary {
    pub id: String,
    pub session_id: String,
    pub repository_path: String,
    pub operation: opencode_security_shared::operation::Operation,
    pub state: RunState,
    pub created_at: i64,
    pub updated_at: i64,
    pub report_path: Option<String>,
    pub error: Option<String>,
    pub findings_by_severity: Option<String>,
}

impl From<&RunRecord> for HistorySummary {
    fn from(r: &RunRecord) -> Self {
        Self {
            id: r.id.clone(),
            session_id: r.session_id.clone(),
            repository_path: r.repository_path.clone(),
            operation: r.operation,
            state: r.state,
            created_at: r.created_at,
            updated_at: r.updated_at,
            report_path: r.report_path.clone(),
            error: r.error.clone(),
            findings_by_severity: r.findings_by_severity.clone(),
        }
    }
}

/// Loja de histórico durável em arquivo JSON.
pub struct History {
    path: PathBuf,
    runs: RwLock<Vec<RunRecord>>,
}

impl History {
    pub fn open(path: &Path) -> Result<Self, ServerError> {
        let runs = if path.exists() {
            let data = fs::read_to_string(path)
                .map_err(|e| ServerError::history(format!("ler histórico: {e}")))?;
            let file: HistoryFile = serde_json::from_str(&data)
                .map_err(|e| ServerError::history(format!("interpretar histórico: {e}")))?;
            file.runs
        } else {
            Vec::new()
        };
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| ServerError::history(format!("criar diretório do histórico: {e}")))?;
        }
        Ok(Self {
            path: path.to_path_buf(),
            runs: RwLock::new(runs),
        })
    }

    fn persist(&self) -> Result<(), ServerError> {
        let runs = self
            .runs
            .read()
            .map_err(|_| ServerError::history("lock do histórico"))?;
        let file = HistoryFile { runs: runs.clone() };
        let data = serde_json::to_string_pretty(&file)
            .map_err(|e| ServerError::history(format!("serializar histórico: {e}")))?;
        fs::write(&self.path, data)
            .map_err(|e| ServerError::history(format!("gravar histórico: {e}")))?;
        Ok(())
    }

    pub fn insert_run(&self, record: RunRecord) -> Result<(), ServerError> {
        let mut runs = self
            .runs
            .write()
            .map_err(|_| ServerError::history("lock do histórico"))?;
        runs.push(record);
        drop(runs);
        self.persist()
    }

    pub fn get_run(&self, id: &str) -> Option<RunRecord> {
        self.runs.read().ok()?.iter().find(|r| r.id == id).cloned()
    }

    pub fn find_by_session(&self, session_id: &str) -> Option<RunRecord> {
        self.runs
            .read()
            .ok()?
            .iter()
            .find(|r| r.session_id == session_id)
            .cloned()
    }

    pub fn update_run<F>(&self, id: &str, f: F) -> Result<Option<RunRecord>, ServerError>
    where
        F: FnOnce(&mut RunRecord),
    {
        let mut runs = self
            .runs
            .write()
            .map_err(|_| ServerError::history("lock do histórico"))?;
        let updated = runs.iter_mut().find(|r| r.id == id).map(|r| {
            f(r);
            r.updated_at = now_millis();
            r.clone()
        });
        drop(runs);
        if updated.is_some() {
            self.persist()?;
        }
        Ok(updated)
    }

    pub fn list_runs(
        &self,
        filter: &RunFilter,
    ) -> Result<(Vec<HistorySummary>, Option<String>), ServerError> {
        let runs = self
            .runs
            .read()
            .map_err(|_| ServerError::history("lock do histórico"))?;

        let mut filtered: Vec<&RunRecord> = runs
            .iter()
            .filter(|r| {
                let matches_query = match &filter.query {
                    Some(q) => {
                        let ql = q.to_lowercase();
                        r.repository_path.to_lowercase().contains(&ql)
                            || r.session_id.to_lowercase().contains(&ql)
                            || format!("{:?}", r.operation).to_lowercase().contains(&ql)
                    }
                    None => true,
                };
                let matches_op = filter.operation.is_none_or(|o| o == r.operation);
                let matches_state = filter.state.is_none_or(|s| s == r.state);
                matches_query && matches_op && matches_state
            })
            .collect();

        // Ordena pelo mais recente primeiro.
        filtered.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        let limit = filter.limit.unwrap_or(50);
        let cursor: usize = filter
            .cursor
            .as_deref()
            .and_then(|c| c.parse().ok())
            .unwrap_or(0);
        let total = filtered.len();
        let page = filtered
            .into_iter()
            .skip(cursor)
            .take(limit)
            .collect::<Vec<_>>();
        let summaries: Vec<HistorySummary> =
            page.iter().map(|r| HistorySummary::from(*r)).collect();
        let next_cursor = if cursor + page.len() < total {
            Some((cursor + page.len()).to_string())
        } else {
            None
        };

        Ok((summaries, next_cursor))
    }

    pub fn remove_from_history(&self, id: &str) -> Result<bool, ServerError> {
        let mut runs = self
            .runs
            .write()
            .map_err(|_| ServerError::history("lock do histórico"))?;
        let len_before = runs.len();
        runs.retain(|r| r.id != id);
        let removed = runs.len() < len_before;
        drop(runs);
        if removed {
            self.persist()?;
        }
        Ok(removed)
    }

    /// Reconcilia com o filesystem e OpenCode ao abrir a aplicação (§7.6).
    /// Aqui apenas garante que o arquivo exista; a reconciliação completa é
    /// feita pelo serviço de execuções.
    pub fn reconcile(&self) -> Result<(), ServerError> {
        if !self.path.exists() {
            self.persist()?;
        }
        Ok(())
    }

    pub fn all_runs(&self) -> Vec<RunRecord> {
        self.runs.read().ok().map(|r| r.clone()).unwrap_or_default()
    }
}
