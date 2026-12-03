use zipeek_exercises::practice_draft::{HskBand, PracticeDraft, VocabularySource};

pub(super) fn toggle_hsk_band(draft: &mut PracticeDraft, band: HskBand) {
    if let VocabularySource::Dictionary(filters) = &mut draft.vocabulary {
        if !filters.hsk.remove(&band) {
            filters.hsk.insert(band);
        }
    }
}

pub(super) fn select_hsk_standard(draft: &mut PracticeDraft, system: u8) -> bool {
    if !matches!(system, 2 | 3) {
        return false;
    }
    if let VocabularySource::Dictionary(filters) = &mut draft.vocabulary {
        filters.hsk.retain(|band| band.system == system);
        if filters.hsk.is_empty() {
            filters
                .hsk
                .insert(HskBand::new(system, 1).expect("valid HSK system"));
        }
    }
    true
}

