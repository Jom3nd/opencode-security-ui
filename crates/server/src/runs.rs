//! Orquestração de execuções: cria sessão OpenCode, despacha comando,
//! acompanha estado real e descobre artefatos (§7.3-7.5).

use crate::AppStateRef;
use crate::artifacts::ArtifactManager;
use crate::error::ServerError;
use crate::opencode::CommandSpecDto;
use crate::report::count_severities;
use opencode_security_shared::run::ServerEvent;
use opencode_security_shared::{CreateRunRequest, Operation, RunRecord, RunState};
use serde_json::Value;
use std::collections::HashSet;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

static RUN_COUNTER: AtomicU64 = AtomicU64::new(0);

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn operation_name(op: Operation) -> &'static str {
    match op {
        Operation::Repository => "repository",
        Operation::Changes => "changes",
        Operation::Dependencies => "dependencies",
        Operation::Patches => "patches",
        Operation::Refresh => "refresh",
    }
}

fn is_terminal(state: RunState) -> bool {
    matches!(
        state,
        RunState::Succeeded | RunState::Failed | RunState::Interrupted | RunState::ReportMissing
    )
}

fn array_data(value: &Value) -> &[Value] {
    if let Some(arr) = value.as_array() {
        return arr;
    }
    value
        .get("data")
        .and_then(|v| v.as_array())
        .map(|v| v.as_slice())
        .unwrap_or(&[])
}

fn command_names(value: &Value) -> Vec<String> {
    array_data(value)
        .iter()
        .filter_map(|item| {
            item.as_str().map(|s| s.to_string()).or_else(|| {
                item.get("name")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
        })
        .collect()
}

fn messages_text(messages: &Value) -> String {
    serde_json::to_string(messages).unwrap_or_default()
}

fn session_outcome(session: Option<&Value>, messages: &Value) -> Option<(String, Option<String>)> {
    if let Some(session) = session {
        let data = session.get("data").unwrap_or(session);
        if let Some(outcome) = data.get("outcome").and_then(|v| v.as_str()) {
            return Some((outcome.to_string(), None));
        }
    }
    // Mensagem `idle` carrega o desfecho autoritativo da execução.
    let mut result = None;
    for msg in array_data(messages) {
        if msg.get("type").and_then(|v| v.as_str()) == Some("idle") {
            let outcome = msg
                .get("outcome")
                .and_then(|v| v.as_str())
                .unwrap_or("succeeded")
                .to_string();
            let err = msg
                .get("error")
                .and_then(|e| {
                    e.get("message")
                        .or_else(|| e.get("data").and_then(|d| d.get("message")))
                        .and_then(|m| m.as_str())
                })
                .map(|s| s.to_string());
            result = Some((outcome, err));
        }
    }
    result
}

fn initial_before_dirs(record: &RunRecord) -> Vec<String> {
    if matches!(
        record.operation,
        Operation::Repository | Operation::Changes | Operation::Dependencies
    ) {
        ArtifactManager::snapshot_report_dirs(Path::new(&record.repository_path))
    } else {
        Vec::new()
    }
}

fn validate_absolute_dir(path: &str, label: &str) -> Result<(), ServerError> {
    if path.trim().is_empty() || !Path::new(path).is_absolute() {
        return Err(ServerError::bad_request(format!(
            "{label} deve ser um caminho absoluto"
        )));
    }
    Ok(())
}

fn emit_log(state: &AppStateRef, message: &str, level: Option<&str>) {
    state.events.publish(ServerEvent::Log {
        message: message.to_string(),
        level: level.map(|s| s.to_string()),
    });
}

/// Estado transitório do monitor para não repetir eventos de formulário/permissão.
#[derive(Default)]
struct Seen {
    forms: HashSet<String>,
    permissions: HashSet<String>,
}

/// Serviço de execuções.
pub struct RunService;

impl RunService {
    /// Cria uma sessão OpenCode por execução, persiste o registro e despacha
    /// o comando correspondente. Retorna o `RunRecord` atualizado.
    pub async fn create_run(
        state: AppStateRef,
        req: CreateRunRequest,
    ) -> Result<RunRecord, ServerError> {
        validate_absolute_dir(&req.directory, "diretório do repositório")?;
        let spec = req
            .command_spec()
            .map_err(|e| ServerError::bad_request(e.message))?;

        if matches!(req.operation, Operation::Patches) {
            let report_dir = req.report_directory.as_deref().ok_or_else(|| {
                ServerError::bad_request("relatório de origem é obrigatório para patches")
            })?;
            validate_absolute_dir(report_dir, "diretório do relatório")?;
            if !Path::new(report_dir).is_dir() {
                return Err(ServerError::bad_request(
                    "diretório do relatório selecionado não existe",
                ));
            }
        }

        // Verifica presença do comando necessário no catálogo do OpenCode.
        let commands = state.client.list_commands_at(&req.directory).await?;
        let available = command_names(&commands);
        if !available.iter().any(|n| n == spec.name) {
            return Err(ServerError::bad_request(format!(
                "pré-requisito ausente: comando {} não está instalado no OpenCode",
                spec.name
            )));
        }

        let run_id = format!(
            "run-{}-{}",
            now_millis(),
            RUN_COUNTER.fetch_add(1, Ordering::SeqCst)
        );
        let metadata = serde_json::json!({
            "source": "opencode-security-ui",
            "runID": run_id,
            "operation": operation_name(req.operation),
            "effort": spec.effort.map(|e| serde_json::to_value(e).unwrap_or(Value::Null)),
            "model": req.model,
        });
        let title = format!(
            "opencode-security {} ({run_id})",
            operation_name(req.operation)
        );

        let session_id = state
            .client
            .create_session(&req.directory, &title, &metadata)
            .await?;

        let now = now_millis();
        let record = RunRecord {
            id: run_id.clone(),
            session_id: session_id.clone(),
            repository_path: req.directory.clone(),
            operation: req.operation,
            arguments: Some(spec.text.clone()),
            effort: spec.effort,
            model: req.model.clone(),
            created_at: now,
            updated_at: now,
            state: RunState::Connecting,
            report_path: None,
            source_report_path: req.report_directory.clone(),
            error: None,
            findings_by_severity: None,
        };
        let before_dirs = initial_before_dirs(&record);
        state.history.insert_run(record.clone())?;
        state.events.publish(ServerEvent::Connected {
            session_id: session_id.clone(),
        });

        let dto = CommandSpecDto {
            name: spec.name.to_string(),
            text: spec.text.clone(),
        };
        if let Err(err) = state.client.run_command(&session_id, &dto).await {
            let message = err.to_string();
            let _ = state.history.update_run(&run_id, |r| {
                r.state = RunState::Failed;
                r.error = Some(message.clone());
            });
            state.events.publish(ServerEvent::Failed { error: message });
            let updated = state.history.get_run(&run_id).unwrap_or(record);
            return Ok(updated);
        }

        state.history.update_run(&run_id, |r| {
            r.state = RunState::Running;
        })?;
        state.events.publish(ServerEvent::StateChanged {
            state: RunState::Running,
        });

        // Monitor em background: ressincroniza até estado terminal.
        let mon_state = Arc::clone(&state);
        let mon_run_id = run_id.clone();
        tokio::spawn(async move {
            monitor_run(mon_state, mon_run_id, before_dirs).await;
        });

        Ok(state.history.get_run(&run_id).unwrap_or(record))
    }

    /// Interrompe a sessão da execução (rota /cancel recebe o ID interno do run).
    pub async fn cancel_run(state: AppStateRef, run_id: &str) -> Result<RunRecord, ServerError> {
        let record = state
            .history
            .get_run(run_id)
            .ok_or_else(|| ServerError::not_found("run não encontrado"))?;
        state.client.interrupt(&record.session_id).await?;
        state.history.update_run(run_id, |r| {
            r.state = RunState::Interrupted;
            r.error = Some("interrompido pelo usuário".to_string());
        })?;
        state.events.publish(ServerEvent::Interrupted);
        let updated = state
            .history
            .get_run(run_id)
            .ok_or_else(|| ServerError::not_found("run não encontrado"))?;
        Ok(updated)
    }

    /// Ressincroniza uma execução com o OpenCode sob demanda (detalhe do run).
    /// Falhas de upstream não apagam o registro persistido.
    pub async fn sync_run(state: AppStateRef, run_id: &str) -> Result<RunRecord, ServerError> {
        let record = state
            .history
            .get_run(run_id)
            .ok_or_else(|| ServerError::not_found("run não encontrado"))?;
        if is_terminal(record.state) {
            return Ok(record);
        }
        let before = initial_before_dirs(&record);
        let mut seen = Seen::default();
        match sync_once(&state, &record, &before, &mut seen).await {
            Ok(_) => Ok(state.history.get_run(run_id).unwrap_or(record)),
            Err(_) => Ok(record),
        }
    }
}

async fn monitor_run(state: AppStateRef, run_id: String, before: Vec<String>) {
    let mut seen = Seen::default();
    loop {
        let Some(record) = state.history.get_run(&run_id) else {
            break;
        };
        if is_terminal(record.state) {
            break;
        }
        match sync_once(&state, &record, &before, &mut seen).await {
            Ok(true) => break,
            Ok(false) => {}
            Err(err) => {
                emit_log(
                    &state,
                    &format!("falha temporária ao sincronizar sessão: {err}"),
                    Some("warn"),
                );
            }
        }
        tokio::time::sleep(Duration::from_millis(600)).await;
    }
}

/// Executa uma rodada de sincronização. Retorna `true` se o run atingiu
/// estado terminal.
async fn sync_once(
    state: &AppStateRef,
    record: &RunRecord,
    before: &[String],
    seen: &mut Seen,
) -> Result<bool, ServerError> {
    let session_id = record.session_id.as_str();

    let forms = state
        .client
        .list_forms(session_id)
        .await
        .unwrap_or_else(|_| serde_json::json!({"data": []}));
    let permissions = state
        .client
        .list_permissions(session_id)
        .await
        .unwrap_or_else(|_| serde_json::json!({"data": []}));
    let messages = state.client.list_messages(session_id).await?;
    let session = state.client.get_session(session_id).await.ok();

    let mut pending = false;
    for form in array_data(&forms) {
        let id = form
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if id.is_empty() {
            continue;
        }
        pending = true;
        if seen.forms.insert(id.clone()) {
            state.events.publish(ServerEvent::FormPending {
                form_id: id,
                fields: form.get("fields").cloned().unwrap_or(Value::Null),
            });
        }
    }
    for perm in array_data(&permissions) {
        let id = perm
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if id.is_empty() {
            continue;
        }
        pending = true;
        if seen.permissions.insert(id.clone()) {
            let action = perm
                .get("action")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let scope = perm
                .get("resources")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default();
            state.events.publish(ServerEvent::PermissionPending {
                request_id: id,
                action,
                scope,
            });
        }
    }

    if let Some((outcome, err_msg)) = session_outcome(session.as_ref(), &messages) {
        let text = messages_text(&messages);
        let updated = finalize(state, record, &outcome, err_msg, before, &text)?;
        emit_terminal(state, &updated);
        return Ok(true);
    }

    let next_state = if pending {
        RunState::AwaitingInput
    } else {
        RunState::Running
    };
    if record.state != next_state {
        state.history.update_run(&record.id, |r| {
            r.state = next_state;
        })?;
        state
            .events
            .publish(ServerEvent::StateChanged { state: next_state });
    }
    Ok(false)
}

fn finalize(
    state: &AppStateRef,
    record: &RunRecord,
    outcome: &str,
    err_msg: Option<String>,
    before: &[String],
    messages_text: &str,
) -> Result<RunRecord, ServerError> {
    let normalized = outcome.to_lowercase();
    match normalized.as_str() {
        "failed" | "error" => {
            let message = err_msg.unwrap_or_else(|| "execução falhou no OpenCode".to_string());
            state.history.update_run(&record.id, |r| {
                r.state = RunState::Failed;
                r.error = Some(message);
            })?;
        }
        "interrupted" | "cancelled" | "canceled" => {
            state.history.update_run(&record.id, |r| {
                r.state = RunState::Interrupted;
                r.error = Some("execução interrompida".to_string());
            })?;
        }
        _ => {
            // Sucesso segundo o OpenCode; artefatos são tratados por operação.
            match record.operation {
                Operation::Refresh => {
                    state.history.update_run(&record.id, |r| {
                        r.state = RunState::Succeeded;
                        r.error = None;
                    })?;
                }
                Operation::Patches => {
                    let source = record.source_report_path.clone();
                    state.history.update_run(&record.id, |r| {
                        r.state = RunState::Succeeded;
                        r.report_path = source.clone();
                        r.source_report_path = source;
                        r.error = None;
                    })?;
                }
                Operation::Repository | Operation::Changes | Operation::Dependencies => {
                    let repo = Path::new(&record.repository_path);
                    let found = ArtifactManager::choose_new_report(repo, before, messages_text);
                    match found {
                        Some(dir) => {
                            let counts = dir
                                .join("OPENCODE-SECURITY-RESULTS.jsonl")
                                .to_str()
                                .and_then(|p| std::fs::read_to_string(p).ok())
                                .and_then(|c| count_severities(&c));
                            let report = dir.to_string_lossy().to_string();
                            state.history.update_run(&record.id, |r| {
                                r.state = RunState::Succeeded;
                                r.report_path = Some(report.clone());
                                r.error = None;
                                r.findings_by_severity = counts.clone();
                            })?;
                        }
                        None => {
                            state.history.update_run(&record.id, |r| {
                                r.state = RunState::ReportMissing;
                                r.error = Some(
                                    "diretório OPENCODE-SECURITY-<timestamp> novo não localizado de forma única"
                                        .to_string(),
                                );
                            })?;
                        }
                    }
                }
            }
        }
    }
    state
        .history
        .get_run(&record.id)
        .ok_or_else(|| ServerError::not_found("run não encontrado"))
}

fn emit_terminal(state: &AppStateRef, record: &RunRecord) {
    match record.state {
        RunState::Failed => state.events.publish(ServerEvent::Failed {
            error: record
                .error
                .clone()
                .unwrap_or_else(|| "execução falhou".to_string()),
        }),
        RunState::Interrupted => state.events.publish(ServerEvent::Interrupted),
        other => state.events.publish(ServerEvent::Completed {
            state: other,
            report_path: record.report_path.clone(),
        }),
    }
}
