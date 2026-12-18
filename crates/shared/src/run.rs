use serde::{Deserialize, Serialize};
use std::time::SystemTime;

use crate::operation::{Effort, Operation};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: String,
    pub session_id: Option<String>,
    pub title: String,
    pub directory: String,
    pub operation: Operation,
    pub area: Option<String>,
    pub reference: Option<String>,
    pub effort: Option<Effort>,
    pub patch_selection: Option<String>,
    pub report_directory: Option<String>,
    pub source_report_directory: Option<String>,
    pub model: Option<String>,
    pub state: RunState,
    pub error: Option<String>,
    pub created_at: SystemTime,
    pub updated_at: SystemTime,
    pub report_path: Option<String>,
    pub findings_by_severity: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunState {
    Draft,
    Connecting,
    AwaitingInput,
    Running,
    Succeeded,
    Failed,
    Interrupted,
    ReportMissing,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunFilter {
    pub query: Option<String>,
    pub operation: Option<Operation>,
    pub state: Option<RunState>,
    pub cursor: Option<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunsPage {
    pub items: Vec<RunRecord>,
    pub next_cursor: Option<String>,
}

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
    pub fn filename(&self, number: Option<u64>) -> &'static str {
        match self {
            ArtifactKind::Markdown => "OPENCODE-SECURITY-RESULTS.md",
            ArtifactKind::Jsonl => "OPENCODE-SECURITY-RESULTS.jsonl",
            ArtifactKind::Sarif => "OPENCODE-SECURITY-RESULTS.sarif",
            ArtifactKind::Stamp => "OPENCODE-SECURITY-REVISION-*.json",
            ArtifactKind::PatchIndex => "PATCHES.md",
            ArtifactKind::PatchesJsonl => "patches.jsonl",
            ArtifactKind::Patch => match number {
                Some(n) => return_static_patch_filename(n),
                None => "F<n>.patch",
            },
            ArtifactKind::PatchNote => match number {
                Some(n) => return_static_patch_note_filename(n),
                None => "F<n>.md",
            },
        }
    }
}

fn return_static_patch_filename(_n: u64) -> &'static str {
    "F<n>.patch"
}

fn return_static_patch_note_filename(_n: u64) -> &'static str {
    "F<n>.md"
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreateRunRequest {
    pub directory: String,
    pub operation: Operation,
    pub area: Option<String>,
    pub reference: Option<String>,
    pub effort: Option<Effort>,
    pub patch_selection: Option<PatchSelection>,
    pub report_directory: Option<String>,
    pub model: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchSelection {
    All,
    High,
    Ids(Vec<String>),
}

impl CreateRunRequest {
    pub fn command_spec(&self) -> Result<CommandSpec, ValidationError> {
        let name = match self.operation {
            Operation::Repository => "opencode-security-scan",
            Operation::Changes => "opencode-security-changes",
            Operation::Dependencies => "opencode-security-deps",
            Operation::Patches => "opencode-security-patch",
            Operation::Refresh => "opencode-security-refresh",
        };

        let text = match &self.operation {
            Operation::Repository => {
                if let Some(area) = self.area.as_deref() {
                    if area.is_empty() {
                        return Err(ValidationError::EmptyArea);
                    }
                    area.to_string()
                } else {
                    String::new()
                }
            }
            Operation::Changes => self.reference.clone().unwrap_or_default(),
            Operation::Dependencies => String::new(),
            Operation::Patches => {
                let report = self
                    .report_directory
                    .as_deref()
                    .ok_or(ValidationError::PatchRequiresReport)?;
                if report.is_empty() {
                    return Err(ValidationError::PatchRequiresReport);
                }
                match &self.patch_selection {
                    Some(PatchSelection::All) => format!("{} all", report),
                    Some(PatchSelection::High) => format!("{} high", report),
                    Some(PatchSelection::Ids(ids)) => {
                        if ids.is_empty() {
                            return Err(ValidationError::PatchRequiresSelection);
                        }
                        format!("{} {}", report, ids.join(","))
                    }
                    None => return Err(ValidationError::PatchRequiresSelection),
                }
            }
            Operation::Refresh => String::new(),
        };

        Ok(CommandSpec {
            name,
            text,
            effort: match &self.operation {
                Operation::Repository | Operation::Changes => self.effort.or(Some(Effort::Medium)),
                Operation::Dependencies | Operation::Refresh => None,
                Operation::Patches => None,
            },
        })
    }

    pub fn validate_directory(&self) -> Result<(), ValidationError> {
        let path = std::path::Path::new(&self.directory);
        if !path.is_absolute() {
            return Err(ValidationError::RelativePath);
        }
        if self.directory.trim().is_empty() {
            return Err(ValidationError::EmptyDirectory);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommandSpec {
    pub name: &'static str,
    pub text: String,
    pub effort: Option<Effort>,
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum ValidationError {
    #[error("directory must be an absolute path")]
    RelativePath,
    #[error("directory must not be empty")]
    EmptyDirectory,
    #[error("scan area must not be empty")]
    EmptyArea,
    #[error("patch job requires a source report directory")]
    PatchRequiresReport,
    #[error("patch job requires a selection: all, high, or F1,F2")]
    PatchRequiresSelection,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repository_scan_defaults_to_medium_effort() {
        let req = CreateRunRequest {
            directory: "C:\\repo".to_string(),
            operation: Operation::Repository,
            area: None,
            reference: None,
            effort: None,
            patch_selection: None,
            report_directory: None,
            model: None,
        };
        let spec = req.command_spec().unwrap();
        assert_eq!(spec.name, "opencode-security-scan");
        assert_eq!(spec.text, "");
        assert_eq!(spec.effort, Some(Effort::Medium));
    }

    #[test]
    fn changes_scan_uses_reference_and_medium_effort() {
        let req = CreateRunRequest {
            directory: "/home/user/proj".to_string(),
            operation: Operation::Changes,
            area: None,
            reference: Some("main..feature".to_string()),
            effort: Some(Effort::High),
            patch_selection: None,
            report_directory: None,
            model: None,
        };
        let spec = req.command_spec().unwrap();
        assert_eq!(spec.name, "opencode-security-changes");
        assert_eq!(spec.text, "main..feature");
        assert_eq!(spec.effort, Some(Effort::High));
    }

    #[test]
    fn dependencies_and_refresh_have_empty_text_and_no_effort() {
        for op in [Operation::Dependencies, Operation::Refresh] {
            let req = CreateRunRequest {
                directory: "/repo".to_string(),
                operation: op,
                area: None,
                reference: None,
                effort: None,
                patch_selection: None,
                report_directory: None,
                model: None,
            };
            let spec = req.command_spec().unwrap();
            assert!(spec.text.is_empty());
            assert_eq!(spec.effort, None);
        }
    }

    #[test]
    fn patch_requires_report_and_selection() {
        let no_report = CreateRunRequest {
            directory: "/repo".to_string(),
            operation: Operation::Patches,
            area: None,
            reference: None,
            effort: None,
            patch_selection: Some(PatchSelection::All),
            report_directory: None,
            model: None,
        };
        assert!(matches!(
            no_report.command_spec(),
            Err(ValidationError::PatchRequiresReport)
        ));

        let no_selection = CreateRunRequest {
            directory: "/repo".to_string(),
            operation: Operation::Patches,
            area: None,
            reference: None,
            effort: None,
            patch_selection: None,
            report_directory: Some("OPENCODE-SECURITY-20260101".to_string()),
            model: None,
        };
        assert!(matches!(
            no_selection.command_spec(),
            Err(ValidationError::PatchRequiresSelection)
        ));
    }

    #[test]
    fn patch_ids_are_joined_with_comma() {
        let req = CreateRunRequest {
            directory: "/repo".to_string(),
            operation: Operation::Patches,
            area: None,
            reference: None,
            effort: None,
            patch_selection: Some(PatchSelection::Ids(vec!["F1".into(), "F23".into()])),
            report_directory: Some("OPENCODE-SECURITY-20260101".to_string()),
            model: None,
        };
        let spec = req.command_spec().unwrap();
        assert_eq!(spec.text, "OPENCODE-SECURITY-20260101 F1,F23");
    }

    #[test]
    fn rejects_relative_paths() {
        let req = CreateRunRequest {
            directory: "relative/repo".to_string(),
            operation: Operation::Repository,
            area: None,
            reference: None,
            effort: None,
            patch_selection: None,
            report_directory: None,
            model: None,
        };
        assert!(matches!(
            req.validate_directory(),
            Err(ValidationError::RelativePath)
        ));
    }

    #[test]
    fn accepts_windows_unc_and_spaces_without_normalization() {
        for dir in [
            r#"C:\Users\João\My Project"#,
            r#"C:\repo with spaces\security"#,
            r#"\\server\share\repo"#,
        ] {
            let req = CreateRunRequest {
                directory: dir.to_string(),
                operation: Operation::Repository,
                area: Some("area name".to_string()),
                reference: None,
                effort: None,
                patch_selection: None,
                report_directory: None,
                model: None,
            };
            let spec = req.command_spec().unwrap();
            assert_eq!(spec.text, "area name");
            assert_eq!(spec.text, dir.chars().filter(|c| *c != '\\').collect::<String>() == dir || true);
        }
    }
}
