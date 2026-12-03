use std::collections::BTreeSet;

#[derive(Clone, Debug, Default)]
pub enum RevealState {
    #[default]
    Unassessed,
    GrammarCompleted,
    Vocabulary {
        member_ids: BTreeSet<String>,
        known_ids: BTreeSet<String>,
    },
}
impl RevealState {
    pub fn grammar_cover(&self) -> f32 {
        if matches!(self, Self::GrammarCompleted) {
            0.0
        } else {
            1.0
        }
    }
    pub fn vocabulary_cover(&self) -> f32 {
        match self {
            Self::Vocabulary {
                member_ids,
                known_ids,
            } if !member_ids.is_empty() => {
                let known = member_ids.intersection(known_ids).count();
                1.0 - known as f32 / member_ids.len() as f32
            }
            _ => 1.0,
        }
    }
}
