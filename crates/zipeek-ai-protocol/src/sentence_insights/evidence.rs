use super::GrammarFamily;
use zipeek_core::material::TextSpan;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvidenceSource {
    AiObservation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrammarEvidence {
    pub family: GrammarFamily,
    pub anchored: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GrammarEvidenceSet {
    pub matches: Vec<GrammarEvidenceMatch>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrammarEvidenceMatch {
    pub family: GrammarFamily,
    pub pattern: String,
    pub fragment: String,
    pub span: TextSpan,
    pub source: EvidenceSource,
}

impl GrammarEvidenceSet {
    pub fn is_empty(&self) -> bool {
        self.matches.is_empty()
    }

    pub fn families(&self) -> Vec<GrammarFamily> {
        let mut families = Vec::new();
        for evidence in &self.matches {
            if !families.contains(&evidence.family) {
                families.push(evidence.family);
            }
        }
        families
    }
}
