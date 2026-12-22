//! Contratos serializáveis compartilhados entre o servidor Axum e o frontend Leptos.
//! Tipos de operações, execuções, filtros e artefatos definidos na especificação
//! `docs/superpowers/specs/2026-12-18-opencode-security-ui-design.md`.

pub mod operation;
pub mod run;

pub use operation::{CreateRunRequest, Effort, Operation, PatchSelection, ValidationError};
pub use run::{ArtifactKind, RunFilter, RunRecord, RunState};
