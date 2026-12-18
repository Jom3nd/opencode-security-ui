use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    Repository,
    Changes,
    Dependencies,
    Patches,
    Refresh,
}

impl Operation {
    pub fn label(self) -> &'static str {
        match self {
            Operation::Repository => "REPOSITÓRIO",
            Operation::Changes => "MUDANÇAS",
            Operation::Dependencies => "DEPENDÊNCIAS",
            Operation::Patches => "PATCHES",
            Operation::Refresh => "THREAT INTEL",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Operation::Repository => "Varredura completa ou área nomeada",
            Operation::Changes => "Branch contra base, ref ou commit",
            Operation::Dependencies => "Lockfiles contra OSV",
            Operation::Patches => "all, high ou IDs de findings",
            Operation::Refresh => "Atualização assinada por checksum do pacote",
        }
    }

    pub fn requires_report(self) -> bool {
        matches!(self, Operation::Repository | Operation::Changes | Operation::Dependencies)
    }

    pub fn default_effort(self) -> Effort {
        match self {
            Operation::Repository | Operation::Changes => Effort::Medium,
            Operation::Dependencies | Operation::Refresh | Operation::Patches => Effort::Medium,
        }
    }
}

impl Default for Operation {
    fn default() -> Self {
        Operation::Repository
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effort {
    Low,
    Medium,
    High,
    Max,
}

impl Effort {
    pub fn label(self) -> &'static str {
        match self {
            Effort::Low => "LOW",
            Effort::Medium => "MEDIUM",
            Effort::High => "HIGH",
            Effort::Max => "MAX",
        }
    }
}

impl Default for Effort {
    fn default() -> Self {
        Effort::Medium
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operation_labels_match_spec() {
        assert_eq!(Operation::Repository.label(), "REPOSITÓRIO");
        assert_eq!(Operation::Changes.label(), "MUDANÇAS");
        assert_eq!(Operation::Dependencies.label(), "DEPENDÊNCIAS");
        assert_eq!(Operation::Patches.label(), "PATCHES");
        assert_eq!(Operation::Refresh.label(), "THREAT INTEL");
    }

    #[test]
    fn repository_and_changes_require_report() {
        assert!(Operation::Repository.requires_report());
        assert!(Operation::Changes.requires_report());
        assert!(Operation::Dependencies.requires_report());
        assert!(!Operation::Patches.requires_report());
        assert!(!Operation::Refresh.requires_report());
    }

    #[test]
    fn default_effort_is_medium() {
        assert_eq!(Effort::default(), Effort::Medium);
        assert_eq!(Operation::Repository.default_effort(), Effort::Medium);
    }
}
