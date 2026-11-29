use crate::preferences::HskPreferences;
use crate::reducers::practice_setup_flow::PracticeSetupFlow;
use zipeek_exercises::practice_draft::VocabularySource;
use crate::services::word_sets::WordSetId;

use std::collections::HashMap;

pub(super) fn initial_practice_flow(source: String, choice: HskPreferences) -> PracticeSetupFlow {
    let mut flow = PracticeSetupFlow::with_source(Some(source));
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.vocabulary {
        let choice = choice.normalized();
        flow.hsk_standard = choice.standard;
        filters.hsk = choice.selected_bands();
    }
    flow
}

pub(super) fn preselected_source(query: Option<&HashMap<String, String>>) -> String {
    query
        .and_then(|query| query.get("source"))
        .filter(|source| {
            source
                .strip_prefix("saved:")
                .and_then(|id| id.parse::<WordSetId>().ok())
                .is_some()
        })
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dictionary_initialization_uses_normalized_hsk_preferences() {
        let flow = super::initial_practice_flow(String::new(), HskPreferences::default());
        let VocabularySource::Dictionary(filters) = &flow.draft.vocabulary else {
            panic!("Default Practice source must be the dictionary");
        };
        assert_eq!(flow.hsk_standard, 3);
        assert_eq!(filters.hsk, HskPreferences::default().selected_bands());
    }

    #[test]
    fn route_source_requires_a_valid_saved_set_id() {
        for valid in [
            "saved:00112233445566778899aabbccddeeff",
            "saved:ffeeddccbbaa99887766554433221100",
        ] {
            let query = HashMap::from([("source".to_owned(), valid.to_owned())]);
            assert_eq!(preselected_source(Some(&query)), valid);
        }
        for invalid in ["saved:", "saved:nope", "saved:-1", "saved:0", "other:0"] {
            let query = HashMap::from([("source".to_owned(), invalid.to_owned())]);
            assert!(preselected_source(Some(&query)).is_empty());
        }
    }
}
