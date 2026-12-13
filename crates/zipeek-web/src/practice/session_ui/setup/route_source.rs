use crate::practice::state::setup_flow::{PracticeRouteSource, PracticeSetupFlow};
use zipeek_application::preferences::HskPreferences;
use zipeek_exercises::practice_draft::VocabularySource;

use std::collections::HashMap;

pub fn initial_practice_flow(source: String, choice: HskPreferences) -> PracticeSetupFlow {
    let mut flow = PracticeSetupFlow::with_source(Some(source));
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.material.vocabulary {
        let choice = choice.normalized();
        flow.hsk_standard = choice.standard;
        filters.hsk = choice.selected_bands();
    }
    flow
}

pub fn preselected_source(query: Option<&HashMap<String, String>>) -> String {
    query
        .and_then(|query| query.get("source"))
        .filter(|source| PracticeRouteSource::parse(source).is_some())
        .cloned()
        .unwrap_or_default()
}
