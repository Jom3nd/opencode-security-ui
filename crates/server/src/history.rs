use crate::error::{Result, ServerError};
use opencode_security_shared::{
    ArtifactKind, CreateRunRequest, Effort, Operation, PatchSelection, RunFilter, RunRecord, RunState,
};
use rusqlite::{params, Connection};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct History {
    conn: Connection,
}

impl History {
    pub fn open(path: &Path) -> Result<Self> {
        let conn = Connection::open(path)?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS runs (
               id TEXT PRIMARY KEY,
               session_id TEXT,
               title TEXT NOT NULL,
               directory TEXT NOT NULL,
               operation TEXT NOT NULL,
               area TEXT,
               reference TEXT,
               effort TEXT,
               patch_selection TEXT,
               report_directory TEXT,
               source_report_directory TEXT,
               model TEXT,
               state TEXT NOT NULL,
               error TEXT,
               created_at INTEGER NOT NULL,
               updated_at INTEGER NOT NULL,
               report_path TEXT,
               findings_by_severity TEXT
             );
             CREATE INDEX IF NOT EXISTS idx_runs_updated ON runs(updated_at);
             CREATE INDEX IF NOT EXISTS idx_runs_operation ON runs(operation);
             CREATE INDEX IF NOT EXISTS idx_runs_state ON runs(state);
             ",
        )?;
        Ok(Self { conn })
    }

    pub fn insert_run(&mut self, run: &RunRecord) -> Result<()> {
        self.conn.execute(
            "INSERT INTO runs (id, session_id, title, directory, operation, area, reference, effort, patch_selection, report_directory, source_report_directory, model, state, error, created_at, updated_at, report_path, findings_by_severity)
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18)",
            params![
                run.id,
                run.session_id,
                run.title,
                run.directory,
                serde_json::to_string(&run.operation).unwrap(),
                run.area,
                run.reference,
                run.effort.map(|e| serde_json::to_string(&e).unwrap()),
                serde_json::to_string(&run.patch_selection).unwrap(),
                run.report_directory,
                run.source_report_directory,
                run.model,
                serde_json::to_string(&run.state).unwrap(),
                run.error,
                run.created_at.duration_since(UNIX_EPOCH).unwrap().as_secs(),
                run.updated_at.duration_since(UNIX_EPOCH).unwrap().as_secs(),
                run.report_path,
                run.findings_by_severity,
            ],
        )?;
        Ok(())
    }

    pub fn update_run(&mut self, id: &str, state: RunState, error: Option<String>, report_path: Option<String>, findings: Option<serde_json::Value>) -> Result<()> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
        self.conn.execute(
            "UPDATE runs SET state=?2, error=?3, updated_at=?4, report_path=?5, findings_by_severity=?6 WHERE id=?1",
            params![id, serde_json::to_string(&state).unwrap(), error, now, report_path, findings],
        )?;
        Ok(())
    }

    pub fn get_run(&self, id: &str) -> Result<Option<RunRecord>> {
        let mut stmt = self.conn.prepare("SELECT * FROM runs WHERE id=?1")?;
        let mut rows = stmt.query_map(params![id], |row| {
            Ok(run_from_row(row)?)
        })?;
        match rows.next()? {
            Some(r) => Ok(Some(r?)),
            None => Ok(None),
        }
    }

    pub fn list_runs(&self, filter: &RunFilter) -> Result<Vec<RunRecord>> {
        let mut sql = "SELECT * FROM runs WHERE 1=1".to_string();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();
        if let Some(q) = &filter.query {
            sql.push_str(" AND (directory LIKE ? OR title LIKE ?)");
            let like = format!("%{}%", q);
            params.push(Box::new(like.clone()));
            params.push(Box::new(like));
        }
        if let Some(op) = filter.operation {
            sql.push_str(" AND operation=?");
            params.push(Box::new(serde_json::to_string(&op).unwrap()));
        }
        if let Some(st) = filter.state {
            sql.push_str(" AND state=?");
            params.push(Box::new(serde_json::to_string(&st).unwrap()));
        }
        sql.push_str(" ORDER BY updated_at DESC");
        if let Some(l) = filter.limit {
            sql.push_str(" LIMIT ?");
            params.push(Box::new(l as i64));
        }

        let params_ref: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_ref.as_slice(), |row| run_from_row(row))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r?);
        }
        Ok(out)
    }

    pub fn remove_from_history(&mut self, id: &str) -> Result<()> {
        self.conn.execute("DELETE FROM runs WHERE id=?1", params![id])?;
        Ok(())
    }
}

fn run_from_row(row: &rusqlite::Row<'_>) -> Result<RunRecord> {
    let id: String = row.get("id")?;
    let session_id: Option<String> = row.get("session_id")?;
    let title: String = row.get("title")?;
    let directory: String = row.get("directory")?;
    let operation: Operation = serde_json::from_str(&row.get::<_, String>("operation")?)?;
    let area: Option<String> = row.get("area")?;
    let reference: Option<String> = row.get("reference")?;
    let effort: Option<Effort> = row
        .get::<_, Option<String>>("effort")?
        .map(|s| serde_json::from_str(&s).unwrap_or(Effort::Medium));
    let patch_selection: Option<PatchSelection> = row
        .get::<_, Option<String>>("patch_selection")?
        .map(|s| serde_json::from_str(&s).unwrap_or(PatchSelection::All));
    let report_directory: Option<String> = row.get("report_directory")?;
    let source_report_directory: Option<String> = row.get("source_report_directory")?;
    let model: Option<String> = row.get("model")?;
    let state: RunState = serde_json::from_str(&row.get::<_, String>("state")?)?;
    let error: Option<String> = row.get("error")?;
    let created_secs: i64 = row.get("created_at")?;
    let updated_secs: i64 = row.get("updated_at")?;
    let report_path: Option<String> = row.get("report_path")?;
    let findings: Option<serde_json::Value> = row.get("findings_by_severity")?;

    Ok(RunRecord {
        id,
        session_id,
        title,
        directory,
        operation,
        area,
        reference,
        effort,
        patch_selection,
        report_directory,
        source_report_directory,
        model,
        state,
        error,
        created_at: UNIX_EPOCH + std::time::Duration::from_secs(created_secs as u64),
        updated_at: UNIX_EPOCH + std::time::Duration::from_secs(updated_secs as u64),
        report_path,
        findings_by_severity: findings,
    })
}

impl From<CreateRunRequest> for RunRecord {
    fn from(req: CreateRunRequest) -> Self {
        let now = SystemTime::now();
        RunRecord {
            id: uuid::Uuid::new_v4().to_string(),
            session_id: None,
            title: format!("{} — {}", req.operation.label(), req.directory),
            directory: req.directory.clone(),
            operation: req.operation,
            area: req.area.clone(),
            reference: req.reference.clone(),
            effort: req.effort,
            patch_selection: req.patch_selection.clone(),
            report_directory: req.report_directory.clone(),
            source_report_directory: req.report_directory.clone(),
            model: req.model.clone(),
            state: RunState::Draft,
            error: None,
            created_at: now,
            updated_at: now,
            report_path: None,
            findings_by_severity: None,
        }
    }
}
