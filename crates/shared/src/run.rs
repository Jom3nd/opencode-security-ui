//! Modelo de execução, estados, filtros e tipos de artefato (§7.5, §7.6, §7.4).

use serde::{Deserialize, Serialize};

/// Estados de execução persistidos no histórico. `draft` existe apenas no
/// formulário e nunca é gravado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Connecting,
    AwaitingInput,
    Running,
    Succeeded,
    Failed,
    Interrupted,
    ReportMissing,
}

/// Registro de histórico (apenas metadados — nunca chaves, tokens ou código).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: String,
    pub session_id: String,
    pub repository_path: String,
    pub operation: super::operation::Operation,
    pub arguments: Option<String>,
    pub effort: Option<super::operation::Effort>,
    pub model: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
    pub state: RunState,
    pub report_path: Option<String>,
    pub source_report_path: Option<String>,
    pub error: Option<String>,
    pub findings_by_severity: Option<String>,
}

/// Filtros para listagem de histórico (§7.6).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct RunFilter {
    pub query: Option<String>,
    pub operation: Option<super::operation::Operation>,
    pub state: Option<RunState>,
    pub cursor: Option<String>,
    pub limit: Option<usize>,
}

/// Tipos de artefato legíveis por operação (§7.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactKind {
    Markdown,
    Jsonl,
    Sarif,
    Stamp,
    PatchIndex,
    PatchesJsonl,
    Patch,
    PatchNote,
}

impl ArtifactKind {
    pub fn extension(self) -> &'static str {
        match self {
            ArtifactKind::Markdown => "md",
            ArtifactKind::Jsonl => "jsonl",
            ArtifactKind::Sarif => "sarif",
            ArtifactKind::Stamp => "json",
            ArtifactKind::PatchIndex => "md",
            ArtifactKind::PatchesJsonl => "jsonl",
            ArtifactKind::Patch => "patch",
            ArtifactKind::PatchNote => "md",
        }
    }

    /// Nome de arquivo permitido para leitura (traversal bloqueado pelo servidor).
    pub fn file_name(self, prefix: Option<&str>) -> String {
        match self {
            ArtifactKind::Markdown => {
                format!("{}OPENCODE-SECURITY-RESULTS.md", prefix.unwrap_or(""))
            }
            ArtifactKind::Jsonl => {
                format!("{}OPENCODE-SECURITY-RESULTS.jsonl", prefix.unwrap_or(""))
            }
            ArtifactKind::Sarif => {
                format!("{}OPENCODE-SECURITY-RESULTS.sarif", prefix.unwrap_or(""))
            }
            ArtifactKind::Stamp => format!("{}review-stamp.json", prefix.unwrap_or("")),
            ArtifactKind::PatchIndex => "PATCHES.md".to_string(),
            ArtifactKind::PatchesJsonl => "patches.jsonl".to_string(),
            ArtifactKind::Patch => format!("F{patch}.patch", patch = prefix.unwrap_or("")),
            ArtifactKind::PatchNote => format!("F{patch}.md", patch = prefix.unwrap_or("")),
        }
    }
}

/// Evento do servidor enviado ao frontend pelo fluxo de execução.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "payload")]
pub enum ServerEvent {
    Connected {
        session_id: String,
    },
    Log {
        message: String,
        level: Option<String>,
    },
    FormPending {
        form_id: String,
        fields: serde_json::Value,
    },
    PermissionPending {
        request_id: String,
        action: String,
        scope: String,
    },
    StateChanged {
        state: RunState,
    },
    Completed {
        state: RunState,
        report_path: Option<String>,
    },
    Failed {
        error: String,
    },
    Interrupted,
    Reconciled,
}

/// Resultado da descoberta de artefatos para uma execução.
#[derive(Debug, Clone)]
pub struct ArtifactSet {
    pub report_directory: Option<String>,
    pub markdown: Option<String>,
    pub jsonl: Option<String>,
    pub sarif: Option<String>,
    pub stamp: Option<String>,
}
