//! Construção e validação dos comandos `opencode-security` expostos pela UI.
//! Os nomes dos comandos são fixos (allowlist); nunca aceitamos um nome de
//! comando vindo do navegador. Caminhos de Windows com espaços, acentos ou
//! prefixos UNC são preservados exatamente, sem aspas ou normalização.

use serde::{Deserialize, Serialize};

/// As cinco operações públicas do `opencode-security` mapeadas para comandos.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Repository,
    Changes,
    Dependencies,
    Patches,
    Refresh,
}

impl Operation {
    /// Nome exato do comando OpenCode, conforme §5 do spec.
    pub fn command_name(self) -> &'static str {
        match self {
            Operation::Repository => "opencode-security-scan",
            Operation::Changes => "opencode-security-changes",
            Operation::Dependencies => "opencode-security-deps",
            Operation::Patches => "opencode-security-patch",
            Operation::Refresh => "opencode-security-refresh",
        }
    }

    /// Se a operação aceita um argumento de diretório/área.
    pub fn accepts_directory(self) -> bool {
        matches!(self, Operation::Repository | Operation::Changes)
    }

    /// Se a operação aceita esforço (esforço opcional aplicável).
    pub fn accepts_effort(self) -> bool {
        matches!(
            self,
            Operation::Repository | Operation::Changes | Operation::Patches
        )
    }

    /// Se a operação aceita seleção de patch (IDs / all / high).
    pub fn accepts_selection(self) -> bool {
        matches!(self, Operation::Patches)
    }

    /// Se a operação aceita um diretório de relatório de origem (patches).
    pub fn accepts_report_directory(self) -> bool {
        matches!(self, Operation::Patches)
    }
}

/// Esforço de análise quando aplicável. Default `Medium` para repositório e
/// mudanças (§8.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    Low,
    #[default]
    Medium,
    High,
    Max,
}

impl Effort {
    pub fn as_flag(self) -> &'static str {
        match self {
            Effort::Low => "low",
            Effort::Medium => "medium",
            Effort::High => "high",
            Effort::Max => "max",
        }
    }
}

/// Seleção de patches: `all`, `high` ou IDs específicos (`F1,F23`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchSelection {
    All,
    High,
    Ids(Vec<String>),
}

impl PatchSelection {
    pub fn as_text(&self) -> String {
        match self {
            PatchSelection::All => "all".to_string(),
            PatchSelection::High => "high".to_string(),
            PatchSelection::Ids(ids) => ids.join(","),
        }
    }
}

/// Erro de validação de requisição de execução. Mensagens públicas não vazam
/// segredos nem caminhos internos além do necessário para o usuário corrigir.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

impl std::error::Error for ValidationError {}

/// Especificação final do comando a ser despachada pelo servidor. `text` é o
/// argumento completo (já montado), sem aspas nem escape de shell.
#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub name: &'static str,
    pub text: String,
    pub effort: Option<Effort>,
}

/// Requisição de criação de execução vinda do frontend.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateRunRequest {
    pub directory: String,
    pub operation: Operation,
    pub area: Option<String>,
    pub reference: Option<String>,
    pub effort: Option<Effort>,
    pub selection: Option<PatchSelection>,
    pub report_directory: Option<String>,
    pub model: Option<String>,
}

impl Default for CreateRunRequest {
    fn default() -> Self {
        Self {
            directory: String::new(),
            operation: Operation::Repository,
            area: None,
            reference: None,
            effort: None,
            selection: None,
            report_directory: None,
            model: None,
        }
    }
}

impl CreateRunRequest {
    /// Valida a requisição e produz a especificação do comando. Não faz
    /// aspas nem normalização de shell — o texto vai exatamente para o
    /// OpenCode como argumento único.
    pub fn command_spec(&self) -> Result<CommandSpec, ValidationError> {
        let op = self.operation;

        // Caminho do repositório é obrigatório para todas menos refresh/deps
        // (mesmo assim exigimos um diretório válido para criar a sessão).
        if self.directory.trim().is_empty() {
            return Err(ValidationError {
                field: "directory".into(),
                message: "informe o diretório do repositório".into(),
            });
        }
        validate_directory(&self.directory)?;

        // Regras específicas por operação.
        match op {
            Operation::Repository => {
                let text = self.area.as_deref().unwrap_or("").to_string();
                let effort = self.effort.unwrap_or_default();
                Ok(CommandSpec {
                    name: op.command_name(),
                    text,
                    effort: Some(effort),
                })
            }
            Operation::Changes => {
                let text = self.reference.as_deref().unwrap_or("").to_string();
                let effort = self.effort.unwrap_or_default();
                Ok(CommandSpec {
                    name: op.command_name(),
                    text,
                    effort: Some(effort),
                })
            }
            Operation::Dependencies => {
                if self.area.is_some()
                    || self.reference.is_some()
                    || self.selection.is_some()
                    || self.report_directory.is_some()
                {
                    return Err(ValidationError {
                        field: "arguments".into(),
                        message: "dependências não aceita argumentos pela UI".into(),
                    });
                }
                Ok(CommandSpec {
                    name: op.command_name(),
                    text: String::new(),
                    effort: None,
                })
            }
            Operation::Patches => {
                let report_dir =
                    self.report_directory
                        .as_deref()
                        .ok_or_else(|| ValidationError {
                            field: "report_directory".into(),
                            message: "patches exige um relatório de origem".into(),
                        })?;
                validate_directory(report_dir)?;
                let selection = self.selection.as_ref().ok_or_else(|| ValidationError {
                    field: "selection".into(),
                    message: "patches exige seleção (all, high ou IDs)".into(),
                })?;
                if let PatchSelection::Ids(ids) = selection {
                    let ids_text = ids.join(",");
                    validate_patch_ids(&ids_text)?;
                }
                let text = format!("{} {}", report_dir, selection.as_text());
                let effort = self.effort.unwrap_or_default();
                Ok(CommandSpec {
                    name: op.command_name(),
                    text,
                    effort: Some(effort),
                })
            }
            Operation::Refresh => {
                if self.area.is_some()
                    || self.reference.is_some()
                    || self.selection.is_some()
                    || self.report_directory.is_some()
                {
                    return Err(ValidationError {
                        field: "arguments".into(),
                        message: "threat intel não aceita argumentos".into(),
                    });
                }
                Ok(CommandSpec {
                    name: op.command_name(),
                    text: String::new(),
                    effort: None,
                })
            }
        }
    }
}

/// Valida um caminho de diretório: rejeita relativo, vazio e traversal óbvia,
/// mas preserva caminhos de Windows (unidades, espaços, UNC) inalterados.
fn validate_directory(path: &str) -> Result<(), ValidationError> {
    if path.is_empty() {
        return Err(ValidationError {
            field: "directory".into(),
            message: "caminho vazio".into(),
        });
    }

    // Rejeita caminhos relativos que não comecem com unidade de Windows ou UNC.
    if !is_windows_rooted(path) && !path.starts_with('/') {
        return Err(ValidationError {
            field: "directory".into(),
            message: "informe um caminho absoluto".into(),
        });
    }

    // Traversal de componentes `..` como segmento isolado não é permitido como
    // raiz da operação (evita escapar do diretório informado).
    for component in path.split(std::path::MAIN_SEPARATOR).chain(path.split('/')) {
        if component == ".." {
            return Err(ValidationError {
                field: "directory".into(),
                message: "segmento '..' não permitido no caminho".into(),
            });
        }
    }

    Ok(())
}

/// Caminho enraizado no Windows: letra de unidade (`C:\`) ou UNC (`\\server\share`).
fn is_windows_rooted(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() >= 2 {
        // `X:\` ou `X:/`
        if bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            return true;
        }
        // `\\server\...`
        if bytes[0] == b'\\' && bytes[1] == b'\\' {
            return true;
        }
    }
    false
}

/// Valida IDs de patch: `F\d+` separados por vírgula, sem espaços.
fn validate_patch_ids(text: &str) -> Result<(), ValidationError> {
    if text.is_empty() {
        return Ok(());
    }
    for id in text.split(',') {
        let id = id.trim();
        if id.is_empty() || !id.starts_with('F') || !id[1..].chars().all(|c| c.is_ascii_digit()) {
            return Err(ValidationError {
                field: "selection".into(),
                message: format!("ID de patch inválido: '{id}' (use F1,F23)"),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo_request(area: Option<&str>) -> CreateRunRequest {
        CreateRunRequest {
            directory: r"C:\Users\João\My Project".into(),
            operation: Operation::Repository,
            area: area.map(|s| s.to_string()),
            ..Default::default()
        }
    }

    #[test]
    fn repository_command_text_preserves_windows_path() {
        let req = repo_request(Some(r"C:\repo with spaces\área"));
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.name, "opencode-security-scan");
        assert_eq!(spec.text, r"C:\repo with spaces\área");
        assert_eq!(spec.effort, Some(Effort::Medium));
    }

    #[test]
    fn repository_default_effort_is_medium() {
        let req = repo_request(None);
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.effort, Some(Effort::Medium));
    }

    #[test]
    fn changes_preserves_reference_effort_medium() {
        let req = CreateRunRequest {
            directory: r"\\server\share\repo".into(),
            operation: Operation::Changes,
            reference: Some("abc123def".into()),
            effort: Some(Effort::High),
            ..Default::default()
        };
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.name, "opencode-security-changes");
        assert_eq!(spec.text, "abc123def");
        assert_eq!(spec.effort, Some(Effort::High));
    }

    #[test]
    fn dependencies_no_arguments() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Dependencies,
            ..Default::default()
        };
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.name, "opencode-security-deps");
        assert!(spec.text.is_empty());
        assert!(spec.effort.is_none());
    }

    #[test]
    fn dependencies_rejects_arguments() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Dependencies,
            area: Some("x".into()),
            ..Default::default()
        };
        let err = req.command_spec().unwrap_err();
        assert_eq!(err.field, "arguments");
    }

    #[test]
    fn patches_all_and_ids() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Patches,
            report_directory: Some(r"C:\reports\OPENCODE-SECURITY-20261218T000000".into()),
            selection: Some(PatchSelection::Ids(vec!["F1".into(), "F23".into()])),
            effort: Some(Effort::Low),
            ..Default::default()
        };
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.name, "opencode-security-patch");
        assert_eq!(
            spec.text,
            r"C:\reports\OPENCODE-SECURITY-20261218T000000 F1,F23"
        );
        assert_eq!(spec.effort, Some(Effort::Low));
    }

    #[test]
    fn patches_high() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Patches,
            report_directory: Some(r"C:\reports\R".into()),
            selection: Some(PatchSelection::High),
            ..Default::default()
        };
        let spec = req.command_spec().expect("spec ok");
        assert_eq!(spec.text, r"C:\reports\R high");
    }

    #[test]
    fn patches_rejects_invalid_id() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Patches,
            report_directory: Some(r"C:\reports\R".into()),
            selection: Some(PatchSelection::Ids(vec!["Finding1".into()])),
            ..Default::default()
        };
        let err = req.command_spec().unwrap_err();
        assert_eq!(err.field, "selection");
    }

    #[test]
    fn patches_requires_report_directory() {
        let req = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Patches,
            selection: Some(PatchSelection::All),
            ..Default::default()
        };
        let err = req.command_spec().unwrap_err();
        assert_eq!(err.field, "report_directory");
    }

    #[test]
    fn refresh_no_arguments_and_rejects_them() {
        let ok = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Refresh,
            ..Default::default()
        }
        .command_spec()
        .expect("refresh ok");
        assert_eq!(ok.name, "opencode-security-refresh");
        assert!(ok.text.is_empty());

        let bad = CreateRunRequest {
            directory: r"C:\repo".into(),
            operation: Operation::Refresh,
            area: Some("x".into()),
            ..Default::default()
        };
        let err = bad.command_spec().unwrap_err();
        assert_eq!(err.field, "arguments");
    }

    #[test]
    fn rejects_relative_directory() {
        let req = CreateRunRequest {
            directory: "relative/path".into(),
            operation: Operation::Repository,
            ..Default::default()
        };
        let err = req.command_spec().unwrap_err();
        assert_eq!(err.field, "directory");
    }

    #[test]
    fn rejects_dotdot_segment() {
        let req = CreateRunRequest {
            directory: r"C:\repo\..\secret".into(),
            operation: Operation::Repository,
            ..Default::default()
        };
        let err = req.command_spec().unwrap_err();
        assert_eq!(err.field, "directory");
    }

    #[test]
    fn unc_and_drive_paths_accepted() {
        for p in [
            r"C:\Users\João\My Project",
            r"\\server\share\repo",
            r"D:\repo with spaces",
        ] {
            let req = CreateRunRequest {
                directory: p.into(),
                operation: Operation::Repository,
                ..Default::default()
            };
            assert!(req.command_spec().is_ok(), "should accept {p}",);
        }
    }
}
