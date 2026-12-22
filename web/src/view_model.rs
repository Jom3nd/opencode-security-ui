//! View-models e parsers puros do frontend (§8.2–8.6).
//! Todas as funções aqui são livres de DOM/WASM para facilitar testes unitários.

use opencode_security_shared::{Effort, Operation, RunState};
use serde_json::Value;

pub fn operation_label(op: Operation) -> &'static str {
    match op {
        Operation::Repository => "REPOSITÓRIO",
        Operation::Changes => "MUDANÇAS",
        Operation::Dependencies => "DEPENDÊNCIAS",
        Operation::Patches => "PATCHES",
        Operation::Refresh => "THREAT INTEL",
    }
}

pub fn operation_description(op: Operation) -> &'static str {
    match op {
        Operation::Repository => "Varredura completa ou área nomeada",
        Operation::Changes => "Branch contra base, ref ou commit",
        Operation::Dependencies => "Lockfiles contra OSV",
        Operation::Patches => "Sugestões de correção (all, high ou IDs)",
        Operation::Refresh => "Atualização assinada por checksum",
    }
}

pub fn parse_operation_filter(s: &str) -> Option<Operation> {
    match s {
        "repository" => Some(Operation::Repository),
        "changes" => Some(Operation::Changes),
        "dependencies" => Some(Operation::Dependencies),
        "patches" => Some(Operation::Patches),
        "refresh" => Some(Operation::Refresh),
        _ => None,
    }
}

pub fn operation_value(op: Operation) -> &'static str {
    match op {
        Operation::Repository => "repository",
        Operation::Changes => "changes",
        Operation::Dependencies => "dependencies",
        Operation::Patches => "patches",
        Operation::Refresh => "refresh",
    }
}

pub fn effort_value(e: Effort) -> &'static str {
    e.as_flag()
}

pub fn parse_effort(s: &str) -> Effort {
    match s {
        "low" => Effort::Low,
        "high" => Effort::High,
        "max" => Effort::Max,
        _ => Effort::Medium,
    }
}

pub fn run_state_label(state: RunState) -> &'static str {
    match state {
        RunState::Connecting => "CONECTANDO",
        RunState::AwaitingInput => "AGUARDANDO ENTRADA",
        RunState::Running => "EXECUTANDO",
        RunState::Succeeded => "CONCLUÍDO",
        RunState::Failed => "FALHOU",
        RunState::Interrupted => "INTERROMPIDO",
        RunState::ReportMissing => "RELATÓRIO AUSENTE",
    }
}

pub fn run_state_class(state: RunState) -> &'static str {
    match state {
        RunState::Connecting => "state-running",
        RunState::AwaitingInput => "state-warn",
        RunState::Running => "state-running",
        RunState::Succeeded => "state-succeeded",
        RunState::Failed => "state-failed",
        RunState::Interrupted => "state-warn",
        RunState::ReportMissing => "state-warn",
    }
}

pub fn run_state_value(state: RunState) -> &'static str {
    match state {
        RunState::Connecting => "connecting",
        RunState::AwaitingInput => "awaiting_input",
        RunState::Running => "running",
        RunState::Succeeded => "succeeded",
        RunState::Failed => "failed",
        RunState::Interrupted => "interrupted",
        RunState::ReportMissing => "report_missing",
    }
}

pub fn is_terminal_state(state: RunState) -> bool {
    matches!(
        state,
        RunState::Succeeded | RunState::Failed | RunState::Interrupted | RunState::ReportMissing
    )
}

/// Linha formatada para o terminal de execução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry {
    pub ts: String,
    pub level: String,
    pub text: String,
}

/// Estatísticas reais observadas nas mensagens da sessão OpenCode.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SessionMetrics {
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub cost_usd: f64,
    pub has_cost: bool,
    pub message_count: usize,
}

/// Extrai mensagens do payload OpenCode (aceita array direto ou `{ data: [...] }` / `{ messages: [...] }`).
pub fn extract_messages_array(value: &Value) -> &[Value] {
    if let Some(arr) = value.as_array() {
        arr.as_slice()
    } else if let Some(arr) = value.get("data").and_then(|v| v.as_array()) {
        arr.as_slice()
    } else if let Some(arr) = value.get("messages").and_then(|v| v.as_array()) {
        arr.as_slice()
    } else {
        &[]
    }
}

/// Converte um payload de mensagens OpenCode em linhas legíveis do terminal e métricas reais.
pub fn parse_messages(value: &Value) -> (Vec<LogEntry>, SessionMetrics) {
    let items = extract_messages_array(value);
    let mut logs = Vec::new();
    let mut metrics = SessionMetrics {
        message_count: items.len(),
        ..Default::default()
    };

    for item in items {
        // Métricas (quando informadas pela API OpenCode v2.5.1)
        let info = item.get("info").unwrap_or(item);
        if let Some(tokens) = info.get("tokens") {
            metrics.input_tokens += tokens.get("input").and_then(|v| v.as_u64()).unwrap_or(0);
            metrics.output_tokens += tokens.get("output").and_then(|v| v.as_u64()).unwrap_or(0);
        }
        if let Some(cost) = info.get("cost").and_then(|v| v.as_f64()) {
            metrics.cost_usd += cost;
            metrics.has_cost = true;
        }

        let role = info
            .get("role")
            .and_then(|v| v.as_str())
            .unwrap_or("system");
        let ts = info
            .get("time")
            .and_then(|t| t.get("created"))
            .and_then(|v| v.as_i64())
            .map(format_short_time)
            .or_else(|| {
                item.get("timestamp")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "--:--".to_string());

        let mut text_parts: Vec<String> = Vec::new();
        if let Some(parts) = item.get("parts").and_then(|v| v.as_array()) {
            for p in parts {
                let kind = p.get("type").and_then(|v| v.as_str()).unwrap_or("");
                match kind {
                    "text" => {
                        if let Some(t) = p.get("text").and_then(|v| v.as_str()) {
                            if !t.trim().is_empty() {
                                text_parts.push(t.to_string());
                            }
                        }
                    }
                    "tool" | "tool-invocation" => {
                        let tool = p
                            .get("tool")
                            .or_else(|| p.get("name"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("tool");
                        let status = p
                            .get("state")
                            .and_then(|s| s.get("status"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("");
                        if status.is_empty() {
                            text_parts.push(format!("[tool: {tool}]"));
                        } else {
                            text_parts.push(format!("[tool: {tool} ({status})]"));
                        }
                    }
                    "reasoning" => {
                        if let Some(t) = p.get("text").and_then(|v| v.as_str()) {
                            let trimmed = t.trim();
                            if !trimmed.is_empty() {
                                text_parts
                                    .push(format!("[raciocínio] {}", truncate_chars(trimmed, 240)));
                            }
                        }
                    }
                    _ => {}
                }
            }
        } else if let Some(t) = item.get("text").and_then(|v| v.as_str()) {
            if !t.trim().is_empty() {
                text_parts.push(t.to_string());
            }
        } else if let Some(c) = item.get("content").and_then(|v| v.as_str()) {
            if !c.trim().is_empty() {
                text_parts.push(c.to_string());
            }
        }

        if let Some(err) = info.get("error") {
            let msg = err
                .get("message")
                .or_else(|| err.get("data").and_then(|d| d.get("message")))
                .and_then(|v| v.as_str())
                .unwrap_or("erro na sessão");
            logs.push(LogEntry {
                ts: ts.clone(),
                level: "error".to_string(),
                text: msg.to_string(),
            });
        }

        if !text_parts.is_empty() {
            let level = if role == "user" {
                "ok"
            } else if role == "system" {
                "warn"
            } else {
                "info"
            };
            logs.push(LogEntry {
                ts,
                level: level.to_string(),
                text: text_parts.join("\n"),
            });
        }
    }

    (logs, metrics)
}

fn truncate_chars(s: &str, max: usize) -> String {
    let mut chars = s.chars();
    let collected: String = chars.by_ref().take(max).collect();
    if chars.next().is_some() {
        format!("{collected}…")
    } else {
        collected
    }
}

/// Formata timestamp Unix (segundos ou milissegundos) de forma compacta sem libs extras.
pub fn format_timestamp(raw: i64) -> String {
    let secs = if raw > 10_000_000_000 {
        raw / 1000
    } else {
        raw
    };
    if secs <= 0 {
        return "—".to_string();
    }
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}:{second:02} UTC")
}

pub fn format_short_time(raw: i64) -> String {
    let secs = if raw > 10_000_000_000 {
        raw / 1000
    } else {
        raw
    };
    if secs <= 0 {
        return "--:--".to_string();
    }
    let tod = secs.rem_euclid(86_400);
    let hour = tod / 3600;
    let minute = (tod % 3600) / 60;
    let second = tod % 60;
    format!("{hour:02}:{minute:02}:{second:02}")
}

/// Algoritmo de Howard Hinnant para converter dias desde 1970-01-01 em (ano, mês, dia).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year, m as u32, d as u32)
}

/// Finding parseado do arquivo `OPENCODE-SECURITY-RESULTS.jsonl`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FindingItem {
    pub id: String,
    pub severity: String,
    pub title: String,
    pub location: String,
    pub category: String,
    pub detail: String,
}

pub fn severity_class(sev: &str) -> &'static str {
    match sev.to_ascii_lowercase().as_str() {
        "critical" | "crítica" | "critica" => "sev-critical",
        "high" | "alta" => "sev-high",
        "medium" | "média" | "media" => "sev-medium",
        _ => "sev-low",
    }
}

pub fn parse_findings_jsonl(raw: &str) -> Vec<FindingItem> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = v
            .get("id")
            .or_else(|| v.get("finding_id"))
            .and_then(|x| x.as_str())
            .unwrap_or("—")
            .to_string();
        let severity = v
            .get("severity")
            .or_else(|| v.get("level"))
            .and_then(|x| x.as_str())
            .unwrap_or("low")
            .to_string();
        let title = v
            .get("title")
            .or_else(|| v.get("name"))
            .or_else(|| v.get("message"))
            .and_then(|x| x.as_str())
            .unwrap_or("Sem título")
            .to_string();
        let file = v
            .get("file")
            .or_else(|| v.get("path"))
            .or_else(|| v.get("location"))
            .and_then(|x| x.as_str())
            .unwrap_or("");
        let line_no = v
            .get("line")
            .or_else(|| v.get("start_line"))
            .and_then(|x| x.as_u64());
        let location = match (file.is_empty(), line_no) {
            (false, Some(l)) => format!("{file}:{l}"),
            (false, None) => file.to_string(),
            (true, _) => "—".to_string(),
        };
        let category = v
            .get("category")
            .or_else(|| v.get("rule_id"))
            .or_else(|| v.get("cwe"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        let detail = v
            .get("description")
            .or_else(|| v.get("summary"))
            .or_else(|| v.get("recommendation"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        out.push(FindingItem {
            id,
            severity,
            title,
            location,
            category,
            detail,
        });
    }
    out
}

/// Resumo de verificação do `review-stamp.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StampStatus {
    pub verified: bool,
    pub label: String,
    pub detail: String,
}

pub fn parse_stamp_status(raw: Option<&str>) -> StampStatus {
    let Some(text) = raw.filter(|s| !s.trim().is_empty()) else {
        return StampStatus {
            verified: false,
            label: "NÃO VERIFICADO".to_string(),
            detail: "Nenhum review-stamp.json disponível para este relatório.".to_string(),
        };
    };
    let Ok(v) = serde_json::from_str::<Value>(text) else {
        return StampStatus {
            verified: false,
            label: "STAMP INVÁLIDO".to_string(),
            detail: "Não foi possível interpretar o arquivo de verificação.".to_string(),
        };
    };
    let status = v
        .get("status")
        .or_else(|| v.get("verification"))
        .and_then(|x| x.as_str())
        .unwrap_or("");
    let explicit_ok = v.get("verified").and_then(|x| x.as_bool());
    let verified = matches!(explicit_ok, Some(true))
        || matches!(
            status.to_ascii_lowercase().as_str(),
            "verified" | "valid" | "ok" | "pass" | "passed"
        );
    let commit = v
        .get("commit")
        .or_else(|| v.get("head"))
        .or_else(|| v.get("revision"))
        .and_then(|x| x.as_str())
        .unwrap_or("");
    let detail = if !commit.is_empty() {
        format!("Revisão: {commit}")
    } else if !status.is_empty() {
        format!("Status no stamp: {status}")
    } else {
        "Stamp carregado sem campo explícito de verificação.".to_string()
    };
    StampStatus {
        verified,
        label: if verified {
            "VERIFICADO".to_string()
        } else {
            "NÃO VERIFICADO".to_string()
        },
        detail,
    }
}

/// Patch sugerido parseado do `patches.jsonl` (sempre marcado como `UNTESTED`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PatchItem {
    pub id: String,
    pub status: String,
    pub file: String,
    pub summary: String,
}

pub fn parse_patches_jsonl(raw: &str) -> Vec<PatchItem> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(v) = serde_json::from_str::<Value>(trimmed) else {
            continue;
        };
        let id = v
            .get("id")
            .or_else(|| v.get("finding_id"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        if id.is_empty() {
            continue;
        }
        let file = v
            .get("patch_file")
            .or_else(|| v.get("file"))
            .and_then(|x| x.as_str())
            .unwrap_or(&id)
            .to_string();
        let summary = v
            .get("summary")
            .or_else(|| v.get("title"))
            .or_else(|| v.get("description"))
            .and_then(|x| x.as_str())
            .unwrap_or("")
            .to_string();
        out.push(PatchItem {
            id,
            status: "UNTESTED".to_string(),
            file,
            summary,
        });
    }
    out
}

/// Entrada de diretório retornada por `POST /api/fs/list`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirEntry {
    pub name: String,
    pub path: String,
}

pub fn parse_fs_entries(value: &Value, current_path: &str) -> Vec<DirEntry> {
    let arr = value
        .as_array()
        .or_else(|| value.get("data").and_then(|v| v.as_array()))
        .or_else(|| value.get("entries").and_then(|v| v.as_array()));
    let Some(items) = arr else {
        return Vec::new();
    };
    let sep = if current_path.contains('\\') {
        '\\'
    } else {
        '/'
    };
    let base = current_path.trim_end_matches(['/', '\\']);
    let mut out = Vec::new();
    for item in items {
        let kind = item
            .get("type")
            .or_else(|| item.get("kind"))
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let is_dir = kind.eq_ignore_ascii_case("directory")
            || kind.eq_ignore_ascii_case("dir")
            || item
                .get("is_dir")
                .and_then(|v| v.as_bool())
                .unwrap_or(false)
            || item
                .get("isDirectory")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
        if !kind.is_empty() && !is_dir {
            continue;
        }
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() || name == "." || name == ".." {
            continue;
        }
        let path = item
            .get("path")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| {
                if base.is_empty() {
                    format!("{sep}{name}")
                } else {
                    format!("{base}{sep}{name}")
                }
            });
        out.push(DirEntry { name, path });
    }
    out
}

/// Calcula o diretório pai preservando separadores Windows/POSIX.
pub fn parent_directory(path: &str) -> Option<String> {
    let trimmed = path.trim_end_matches(['/', '\\']);
    if trimmed.is_empty() {
        return None;
    }
    // Raiz de unidade Windows (ex.: "C:")
    if trimmed.len() == 2
        && trimmed.as_bytes()[0].is_ascii_alphabetic()
        && trimmed.as_bytes()[1] == b':'
    {
        return None;
    }
    let idx = trimmed.rfind(['/', '\\'])?;
    if idx == 0 {
        return Some("/".to_string());
    }
    let parent = &trimmed[..idx];
    if parent.len() == 2
        && parent.as_bytes()[0].is_ascii_alphabetic()
        && parent.as_bytes()[1] == b':'
    {
        Some(format!("{parent}\\"))
    } else {
        Some(parent.to_string())
    }
}

/// Formulário pendente vindo do OpenCode.
#[derive(Debug, Clone, PartialEq)]
pub struct PendingForm {
    pub form_id: String,
    pub title: String,
    pub fields: Vec<FormFieldDef>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormFieldDef {
    pub name: String,
    pub label: String,
    pub placeholder: String,
    pub required: bool,
}

pub fn parse_pending_forms(value: &Value) -> Vec<PendingForm> {
    let arr = value
        .as_array()
        .or_else(|| value.get("data").and_then(|v| v.as_array()))
        .or_else(|| value.get("forms").and_then(|v| v.as_array()));
    let Some(items) = arr else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let form_id = item
            .get("id")
            .or_else(|| item.get("formID"))
            .or_else(|| item.get("form_id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if form_id.is_empty() {
            continue;
        }
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or("Entrada solicitada pelo OpenCode")
            .to_string();
        let mut fields = Vec::new();
        if let Some(fs) = item.get("fields").and_then(|v| v.as_array()) {
            for f in fs {
                let name = f
                    .get("name")
                    .or_else(|| f.get("id"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("value")
                    .to_string();
                let label = f
                    .get("label")
                    .or_else(|| f.get("title"))
                    .and_then(|v| v.as_str())
                    .unwrap_or(&name)
                    .to_string();
                let placeholder = f
                    .get("placeholder")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let required = f.get("required").and_then(|v| v.as_bool()).unwrap_or(false);
                fields.push(FormFieldDef {
                    name,
                    label,
                    placeholder,
                    required,
                });
            }
        }
        if fields.is_empty() {
            fields.push(FormFieldDef {
                name: "response".to_string(),
                label: "Resposta".to_string(),
                placeholder: "Digite sua resposta".to_string(),
                required: true,
            });
        }
        out.push(PendingForm {
            form_id,
            title,
            fields,
        });
    }
    out
}

/// Solicitação de permissão pendente vinda do OpenCode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PendingPermission {
    pub request_id: String,
    pub action: String,
    pub scope: String,
}

pub fn parse_pending_permissions(value: &Value) -> Vec<PendingPermission> {
    let arr = value
        .as_array()
        .or_else(|| value.get("data").and_then(|v| v.as_array()))
        .or_else(|| value.get("permissions").and_then(|v| v.as_array()));
    let Some(items) = arr else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for item in items {
        let request_id = item
            .get("id")
            .or_else(|| item.get("requestID"))
            .or_else(|| item.get("request_id"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if request_id.is_empty() {
            continue;
        }
        let action = item
            .get("permission")
            .or_else(|| item.get("action"))
            .or_else(|| item.get("type"))
            .and_then(|v| v.as_str())
            .unwrap_or("operação")
            .to_string();
        let scope = item
            .get("patterns")
            .and_then(|v| v.as_array())
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .or_else(|| {
                item.get("scope")
                    .or_else(|| item.get("title"))
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
            })
            .unwrap_or_else(|| "escopo não informado".to_string());
        out.push(PendingPermission {
            request_id,
            action,
            scope,
        });
    }
    out
}

/// Etapa observada na timeline de uma execução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineStep {
    pub label: String,
    pub status: &'static str, // "done" | "active" | "pending" | "error"
}

pub fn timeline_for_state(state: RunState) -> Vec<TimelineStep> {
    let statuses: [&'static str; 4] = match state {
        RunState::Connecting => ["active", "pending", "pending", "pending"],
        RunState::Running => ["done", "active", "pending", "pending"],
        RunState::AwaitingInput => ["done", "done", "active", "pending"],
        RunState::Succeeded => ["done", "done", "done", "done"],
        RunState::Failed => ["done", "error", "pending", "pending"],
        RunState::Interrupted => ["done", "error", "pending", "pending"],
        RunState::ReportMissing => ["done", "done", "done", "error"],
    };
    ["Conexão", "Execução OpenCode", "Interação", "Relatório"]
        .into_iter()
        .zip(statuses)
        .map(|(label, status)| TimelineStep {
            label: label.to_string(),
            status,
        })
        .collect()
}

/// Retorna os comandos ausentes dentre os 5 públicos esperados.
pub fn missing_commands(installed: &[String]) -> Vec<&'static str> {
    let required = [
        Operation::Repository.command_name(),
        Operation::Changes.command_name(),
        Operation::Dependencies.command_name(),
        Operation::Patches.command_name(),
        Operation::Refresh.command_name(),
    ];
    required
        .into_iter()
        .filter(|req| {
            !installed
                .iter()
                .any(|x| x == req || x.trim_start_matches('/') == *req)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_messages_and_metrics() {
        let payload = serde_json::json!({
            "data": [
                {
                    "info": { "role": "assistant", "time": { "created": 1700000000 }, "tokens": { "input": 100, "output": 50 }, "cost": 0.02 },
                    "parts": [{ "type": "text", "text": "Analisando..." }, { "type": "tool", "tool": "grep", "state": { "status": "completed" } }]
                }
            ]
        });
        let (logs, metrics) = parse_messages(&payload);
        assert_eq!(logs.len(), 1);
        assert!(logs[0].text.contains("Analisando..."));
        assert!(logs[0].text.contains("grep"));
        assert_eq!(metrics.input_tokens, 100);
        assert_eq!(metrics.output_tokens, 50);
        assert!(metrics.has_cost);
    }

    #[test]
    fn parses_findings_and_stamp() {
        let jsonl = "{\"id\":\"F1\",\"severity\":\"high\",\"title\":\"SQLi\",\"file\":\"src/db.rs\",\"line\":42}\n\n{\"id\":\"F2\",\"severity\":\"low\",\"title\":\"Info\"}";
        let findings = parse_findings_jsonl(jsonl);
        assert_eq!(findings.len(), 2);
        assert_eq!(findings[0].location, "src/db.rs:42");
        assert_eq!(severity_class(&findings[0].severity), "sev-high");

        let ok = parse_stamp_status(Some(r#"{"verified":true,"commit":"abc123"}"#));
        assert!(ok.verified);
        assert_eq!(ok.label, "VERIFICADO");

        let missing = parse_stamp_status(None);
        assert!(!missing.verified);
    }

    #[test]
    fn parses_patches_always_untested() {
        let raw = r#"{"id":"F1","file":"F1.patch","summary":"Escape query"}"#;
        let items = parse_patches_jsonl(raw);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].status, "UNTESTED");
    }

    #[test]
    fn parent_directory_windows_and_posix() {
        assert_eq!(
            parent_directory(r"C:\Users\repo"),
            Some(r"C:\Users".to_string())
        );
        assert_eq!(parent_directory(r"C:\repo"), Some(r"C:\".to_string()));
        assert_eq!(parent_directory(r"C:\"), None);
        assert_eq!(
            parent_directory("/home/user/repo"),
            Some("/home/user".to_string())
        );
        assert_eq!(parent_directory("/repo"), Some("/".to_string()));
    }

    #[test]
    fn missing_commands_detection() {
        let installed = vec![
            "opencode-security-scan".to_string(),
            "/opencode-security-changes".to_string(),
        ];
        let miss = missing_commands(&installed);
        assert_eq!(miss.len(), 3);
        assert!(!miss.contains(&"opencode-security-scan"));
        assert!(!miss.contains(&"opencode-security-changes"));
    }

    #[test]
    fn parses_forms_and_permissions() {
        let forms = parse_pending_forms(&serde_json::json!([
            { "id": "f1", "title": "Confirmar escopo", "fields": [{ "name": "scope", "label": "Escopo", "required": true }] }
        ]));
        assert_eq!(forms.len(), 1);
        assert_eq!(forms[0].fields[0].name, "scope");

        let perms = parse_pending_permissions(&serde_json::json!([
            { "id": "p1", "permission": "bash", "patterns": ["git status"] }
        ]));
        assert_eq!(perms.len(), 1);
        assert_eq!(perms[0].action, "bash");
        assert_eq!(perms[0].scope, "git status");
    }
}
