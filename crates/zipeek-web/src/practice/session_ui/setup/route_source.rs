use crate::practice::state::setup_flow::PracticeSetupFlow;
use crate::settings::HskPreferences;
use crate::word_sets::WordSetId;
use zipeek_core::material::MaterialSetId;
use zipeek_exercises::practice_draft::VocabularySource;

use std::collections::HashMap;

pub fn initial_practice_flow(source: String, choice: HskPreferences) -> PracticeSetupFlow {
    let mut flow = PracticeSetupFlow::with_source(Some(source));
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.vocabulary {
        let choice = choice.normalized();
        flow.hsk_standard = choice.standard;
        filters.hsk = choice.selected_bands();
    }
    flow
}

pub fn preselected_source(query: Option<&HashMap<String, String>>) -> String {
    query
        .and_then(|query| query.get("source"))
        .filter(|source| {
            source.as_str() == "recall-review"
                || source
                    .strip_prefix("acquired:")
                    .and_then(|id| id.parse::<MaterialSetId>().ok())
                    .is_some()
                || source
                    .strip_prefix("saved:")
                    .and_then(|id| id.parse::<WordSetId>().ok())
                    .is_some()
        })
        .cloned()
        .unwrap_or_default()
}
