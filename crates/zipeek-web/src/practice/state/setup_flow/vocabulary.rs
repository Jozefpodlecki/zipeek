use crate::word_sets::WordSetId;
use zipeek_core::material::MaterialSetId;
use zipeek_exercises::practice_draft::{HskBand, PracticeDraft, VocabularySource};

pub fn toggle_hsk_band(draft: &mut PracticeDraft, band: HskBand) {
    if let Some(filters) = draft.material.vocabulary.dictionary_filters_mut() {
        if !filters.hsk.remove(&band) {
            filters.hsk.insert(band);
        }
    }
}

pub fn select_hsk_standard(draft: &mut PracticeDraft, system: u8) -> bool {
    if !matches!(system, 2 | 3) {
        return false;
    }
    if let Some(filters) = draft.material.vocabulary.dictionary_filters_mut() {
        filters.hsk.retain(|band| band.system == system);
        if filters.hsk.is_empty() {
            filters
                .hsk
                .insert(HskBand::new(system, 1).expect("valid HSK system"));
        }
    }
    true
}

pub enum PracticeRouteSource {
    Acquired(MaterialSetId),
    RecallReview,
    Personal(String),
}

impl PracticeRouteSource {
    pub fn parse(source: &str) -> Option<Self> {
        if source == "recall-review" {
            return Some(Self::RecallReview);
        }
        if let Some(id) = source.strip_prefix("acquired:") {
            return id.parse().ok().map(Self::Acquired);
        }
        let reference = source.strip_prefix("saved:")?;
        reference.parse::<WordSetId>().ok()?;
        Some(Self::Personal(reference.to_owned()))
    }
}

pub fn hsk_standard(source: &VocabularySource) -> u8 {
    let Some(filters) = source.dictionary_filters() else {
        return 3;
    };
    let two = filters.hsk.iter().any(|band| band.system == 2);
    let three = filters.hsk.iter().any(|band| band.system == 3);
    match (two, three) {
        (true, true) => 0,
        (true, false) => 2,
        _ => 3,
    }
}
