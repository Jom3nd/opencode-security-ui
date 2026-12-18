use crate::error::{Result, ServerError};
use opencode_security_shared::{ArtifactKind, RunRecord};
use std::path::{Path, PathBuf};

pub struct ArtifactManager;

impl ArtifactManager {
    pub fn report_root(run: &RunRecord) -> Result<PathBuf> {
        match &run.report_path {
            Some(p) => {
                let path = Path::new(p);
                if !path.is_absolute() {
                    return Err(ServerError::Invalid("caminho de relatório não absoluto".into()));
                }
                Ok(path.to_path_buf())
            }
            None => Err(ServerError::NotFound("relatório não associado".into())),
        }
    }

    pub fn validate_product_path(root: &Path, kind: ArtifactKind, name: Option<&str>) -> Result<PathBuf> {
        let file = match kind {
            ArtifactKind::Markdown => "OPENCODE-SECURITY-RESULTS.md",
            ArtifactKind::Jsonl => "OPENCODE-SECURITY-RESULTS.jsonl",
            ArtifactKind::Sarif => "OPENCODE-SECURITY-RESULTS.sarif",
            ArtifactKind::Stamp => "OPENCODE-SECURITY-REVISION-*.json",
            ArtifactKind::PatchIndex => "PATCHES.md",
            ArtifactKind::PatchesJsonl => "patches.jsonl",
            ArtifactKind::Patch => name.ok_or_else(|| ServerError::Invalid("nome do patch é obrigatório".into()))?,
            ArtifactKind::PatchNote => name.ok_or_else(|| ServerError::Invalid("nome da nota do patch é obrigatório".into()))?,
        };

        let full = root.join(file);
        let canonical = full.canonicalize().unwrap_or_else(|_| full.clone());
        let root_canonical = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());

        if !canonical.starts_with(&root_canonical) {
            return Err(ServerError::Invalid("caminho de artefato fora do relatório".into()));
        }

        Ok(canonical)
    }
}
