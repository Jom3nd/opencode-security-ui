//! Descoberta e leitura segura de artefatos de um run (§7.4, §9.4).
//! Todo caminho é confinado ao diretório de relatório associado ao run e
//! nomes fora da allowlist (incluindo traversal) são recusados.

use crate::error::ServerError;
use opencode_security_shared::{ArtifactKind, Operation, RunRecord};
use std::fs;
use std::path::{Path, PathBuf};

type Result<T> = std::result::Result<T, ServerError>;

pub struct ArtifactManager;

impl ArtifactManager {
    /// Diretório-base do relatório do run (deve ser absoluto e existir).
    pub fn report_root(run: &RunRecord) -> Result<PathBuf> {
        let raw = run
            .report_path
            .as_deref()
            .or(run.source_report_path.as_deref())
            .ok_or_else(|| ServerError::artifact_missing("relatório não associado"))?;
        let path = Path::new(raw);
        if !path.is_absolute() {
            return Err(ServerError::artifact_path(
                "caminho de relatório não absoluto",
            ));
        }
        if !path.is_dir() {
            return Err(ServerError::artifact_missing(
                "diretório de relatório ausente",
            ));
        }
        path.canonicalize()
            .map_err(|e| ServerError::artifact_missing(format!("canonicalizar relatório: {e}")))
    }

    /// Diretório de produtos de patch (`<relatório>/patches`).
    pub fn patches_root(run: &RunRecord) -> Result<PathBuf> {
        let root = Self::report_root(run)?;
        let patches = root.join("patches");
        if !patches.is_dir() {
            return Err(ServerError::artifact_missing(
                "diretório de patches ausente",
            ));
        }
        patches
            .canonicalize()
            .map_err(|e| ServerError::artifact_missing(format!("canonicalizar patches: {e}")))
    }

    /// Valida um nome de arquivo de patch (`F<n>` ou `F<n>.patch|md`).
    fn parse_patch_id(name: &str) -> Result<String> {
        let trimmed = name.trim();
        if trimmed.contains('/') || trimmed.contains('\\') || trimmed.contains("..") {
            return Err(ServerError::artifact_path("nome de patch inválido"));
        }
        let stem = trimmed
            .strip_suffix(".patch")
            .or_else(|| trimmed.strip_suffix(".md"))
            .unwrap_or(trimmed);
        let Some(rest) = stem.strip_prefix('F') else {
            return Err(ServerError::artifact_path("patch deve ser F<n>"));
        };
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_digit()) {
            return Err(ServerError::artifact_path("patch deve ser F<n>"));
        }
        Ok(stem.to_string())
    }

    /// Confina um caminho candidato ao diretório canônico permitido.
    fn confined(root: &Path, candidate: &Path) -> Result<PathBuf> {
        if !candidate.exists() {
            return Err(ServerError::artifact_missing(format!(
                "artefato ausente: {}",
                candidate
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("?")
            )));
        }
        let canonical = candidate
            .canonicalize()
            .map_err(|e| ServerError::artifact_missing(format!("canonicalizar: {e}")))?;
        if !canonical.starts_with(root) {
            return Err(ServerError::artifact_path(
                "caminho de artefato fora do relatório",
            ));
        }
        if !canonical.is_file() {
            return Err(ServerError::artifact_missing("artefato não é arquivo"));
        }
        Ok(canonical)
    }

    /// Localiza o stamp de revisão no diretório do relatório. Aceita
    /// `review-stamp.json` ou `OPENCODE-SECURITY-REVISION-*.json`.
    pub fn find_stamp(root: &Path) -> Result<PathBuf> {
        let direct = root.join("review-stamp.json");
        if direct.is_file() {
            return Self::confined(root, &direct);
        }
        let mut candidates: Vec<PathBuf> = fs::read_dir(root)
            .map_err(|e| ServerError::artifact_missing(format!("listar relatório: {e}")))?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| {
                            n.starts_with("OPENCODE-SECURITY-REVISION-") && n.ends_with(".json")
                        })
                        .unwrap_or(false)
            })
            .collect();
        candidates.sort();
        candidates
            .into_iter()
            .next()
            .map(|p| Self::confined(root, &p))
            .transpose()?
            .ok_or_else(|| ServerError::artifact_missing("stamp de revisão ausente"))
    }

    /// Valida e resolve o caminho de leitura para o tipo pedido.
    /// `name` é obrigatório para `Patch`/`PatchNote` (`F<n>`).
    pub fn validate_product_path(
        root: &Path,
        kind: ArtifactKind,
        name: Option<&str>,
    ) -> Result<PathBuf> {
        let root = root
            .canonicalize()
            .map_err(|e| ServerError::artifact_missing(format!("canonicalizar raiz: {e}")))?;
        match kind {
            ArtifactKind::Markdown => {
                Self::confined(&root, &root.join("OPENCODE-SECURITY-RESULTS.md"))
            }
            ArtifactKind::Jsonl => {
                Self::confined(&root, &root.join("OPENCODE-SECURITY-RESULTS.jsonl"))
            }
            ArtifactKind::Sarif => {
                Self::confined(&root, &root.join("OPENCODE-SECURITY-RESULTS.sarif"))
            }
            ArtifactKind::Stamp => Self::find_stamp(&root),
            ArtifactKind::PatchIndex
            | ArtifactKind::PatchesJsonl
            | ArtifactKind::Patch
            | ArtifactKind::PatchNote => {
                let patches_dir = root.join("patches");
                if !patches_dir.is_dir() {
                    return Err(ServerError::artifact_missing(
                        "diretório de patches ausente",
                    ));
                }
                let patches_canonical = patches_dir.canonicalize().map_err(|e| {
                    ServerError::artifact_missing(format!("canonicalizar patches: {e}"))
                })?;
                if !patches_canonical.starts_with(&root) {
                    return Err(ServerError::artifact_path(
                        "diretório de patches fora do relatório",
                    ));
                }
                match kind {
                    ArtifactKind::PatchIndex => {
                        Self::confined(&patches_canonical, &patches_canonical.join("PATCHES.md"))
                    }
                    ArtifactKind::PatchesJsonl => {
                        Self::confined(&patches_canonical, &patches_canonical.join("patches.jsonl"))
                    }
                    ArtifactKind::Patch => {
                        let stem = Self::parse_patch_id(
                            name.ok_or_else(|| ServerError::bad_request("F<n> obrigatório"))?,
                        )?;
                        Self::confined(
                            &patches_canonical,
                            &patches_canonical.join(format!("{stem}.patch")),
                        )
                    }
                    ArtifactKind::PatchNote => {
                        let stem = Self::parse_patch_id(
                            name.ok_or_else(|| ServerError::bad_request("F<n> obrigatório"))?,
                        )?;
                        Self::confined(
                            &patches_canonical,
                            &patches_canonical.join(format!("{stem}.md")),
                        )
                    }
                    _ => unreachable!(),
                }
            }
        }
    }

    /// Lê um artefato textual do run.
    pub fn read_artifact(
        run: &RunRecord,
        kind: ArtifactKind,
        name: Option<&str>,
    ) -> Result<String> {
        let base = Self::report_root(run)?;
        let path = Self::validate_product_path(&base, kind, name)?;
        fs::read_to_string(&path)
            .map_err(|e| ServerError::artifact_missing(format!("ler artefato: {e}")))
    }

    /// Lista todos os artefatos disponíveis do run, marcando ausências.
    pub fn discover(run: &RunRecord, _messages: &[String]) -> Result<ArtifactSet> {
        let mut set = ArtifactSet::default();
        if matches!(run.operation, Operation::Refresh) {
            return Ok(set);
        }
        let Ok(root) = Self::report_root(run) else {
            return Ok(set);
        };
        set.report_directory = Some(root.to_string_lossy().to_string());
        if matches!(run.operation, Operation::Patches) {
            if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::PatchIndex, None) {
                set.markdown = Some(p.to_string_lossy().to_string());
            }
            if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::PatchesJsonl, None) {
                set.patches_jsonl = Some(p.to_string_lossy().to_string());
            }
            if let Ok(dir) = Self::patches_root(run) {
                if let Ok(entries) = fs::read_dir(&dir) {
                    let mut patches = Vec::new();
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            if name.starts_with('F')
                                && (name.ends_with(".patch") || name.ends_with(".md"))
                            {
                                patches.push(path.to_string_lossy().to_string());
                            }
                        }
                    }
                    patches.sort();
                    set.patches = patches;
                }
            }
            return Ok(set);
        }
        if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::Markdown, None) {
            set.markdown = Some(p.to_string_lossy().to_string());
        }
        if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::Jsonl, None) {
            set.jsonl = Some(p.to_string_lossy().to_string());
        }
        if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::Sarif, None) {
            set.sarif = Some(p.to_string_lossy().to_string());
        }
        if let Ok(p) = Self::validate_product_path(&root, ArtifactKind::Stamp, None) {
            set.stamp = Some(p.to_string_lossy().to_string());
        }
        Ok(set)
    }

    /// Diretórios `OPENCODE-SECURITY-*` já existentes no repositório (snapshot
    /// anterior ao início do run, para não escolher "o mais recente" às cegas).
    pub fn snapshot_report_dirs(repo: &Path) -> Vec<String> {
        let mut names = Vec::new();
        if let Ok(entries) = fs::read_dir(repo) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.starts_with("OPENCODE-SECURITY-") && entry.path().is_dir() {
                        names.push(name.to_string());
                    }
                }
            }
        }
        names.sort();
        names
    }

    /// Encontra o novo diretório de relatório após o término do run. Exige
    /// exatamente um diretório novo com o relatório-base; se as mensagens
    /// citarem algum dos candidatos, usa essa corroboração. Ambíguo => None.
    pub fn choose_new_report(
        repo: &Path,
        before: &[String],
        messages_text: &str,
    ) -> Option<PathBuf> {
        let after = Self::snapshot_report_dirs(repo);
        let mut candidates: Vec<PathBuf> = after
            .into_iter()
            .filter(|n| !before.iter().any(|b| b == n))
            .map(|n| repo.join(&n))
            .filter(|p| p.join("OPENCODE-SECURITY-RESULTS.md").is_file())
            .collect();
        if candidates.len() > 1 {
            let corroborated: Vec<PathBuf> = candidates
                .iter()
                .filter(|p| {
                    p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| messages_text.contains(n))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
            if corroborated.len() == 1 {
                return corroborated.into_iter().next();
            }
            return None;
        }
        candidates.pop()
    }
}

/// Conjunto de artefatos descobertos.
#[derive(Debug, Clone, Default)]
pub struct ArtifactSet {
    pub report_directory: Option<String>,
    pub markdown: Option<String>,
    pub jsonl: Option<String>,
    pub sarif: Option<String>,
    pub stamp: Option<String>,
    pub patches_jsonl: Option<String>,
    pub patches: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(report_path: Option<String>) -> RunRecord {
        RunRecord {
            id: "run-1".into(),
            session_id: "ses_1".into(),
            repository_path: std::env::temp_dir().to_string_lossy().to_string(),
            operation: Operation::Repository,
            arguments: None,
            effort: None,
            model: None,
            created_at: 0,
            updated_at: 0,
            state: opencode_security_shared::RunState::Succeeded,
            report_path,
            source_report_path: None,
            error: None,
            findings_by_severity: None,
        }
    }

    #[test]
    fn blocks_traversal_and_absolute_escape() {
        let root = std::env::temp_dir().join(format!("ocsec-test-{}", std::process::id()));
        let _ = fs::create_dir_all(&root);
        let _ = fs::write(root.join("OPENCODE-SECURITY-RESULTS.md"), "# ok");
        fs::write(root.join("secret.txt"), "nope").unwrap();
        let run = record(Some(root.to_string_lossy().to_string()));

        let ok = ArtifactManager::read_artifact(&run, ArtifactKind::Markdown, None);
        assert!(ok.is_ok());

        let patch_bad =
            ArtifactManager::validate_product_path(&root, ArtifactKind::Patch, Some("../secret"));
        assert!(patch_bad.is_err());

        let missing = ArtifactManager::read_artifact(&run, ArtifactKind::Sarif, None);
        assert!(missing.is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_relative_report_root() {
        let run = record(Some("relative/dir".into()));
        assert!(ArtifactManager::report_root(&run).is_err());
    }

    #[test]
    fn patch_names_restricted() {
        assert!(ArtifactManager::parse_patch_id("F1").is_ok());
        assert!(ArtifactManager::parse_patch_id("F23.patch").is_ok());
        assert!(ArtifactManager::parse_patch_id("F0/../../etc").is_err());
        assert!(ArtifactManager::parse_patch_id("Finding1").is_err());
    }
}
