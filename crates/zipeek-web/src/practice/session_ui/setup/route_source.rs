use crate::practice::state::setup_flow::{PracticeRouteSource, PracticeSetupFlow};
use zipeek_application::preferences::HskPreferences;
use zipeek_exercises::practice_draft::VocabularySource;

use std::collections::HashMap;

pub fn initial_practice_flow(source: String, choice: HskPreferences) -> PracticeSetupFlow {
    let mut flow = PracticeSetupFlow::with_source(parse_source(&source));
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.material.vocabulary {
        let choice = choice.normalized();
        filters.hsk = choice.selected_bands();
        flow.hsk_standard = choice.standard;
    }
    flow
}

pub fn preselected_source(query: Option<&HashMap<String, String>>) -> String {
    query
        .and_then(|query| query.get("source"))
        .filter(|source| parse_source(source).is_some())
        .cloned()
        .unwrap_or_default()
}

fn parse_source(source: &str) -> Option<PracticeRouteSource> {
    if source == "recall-review" {
        return Some(PracticeRouteSource::RecallReview);
    }
    if let Some(id) = source.strip_prefix("acquired:") {
        return id.parse().ok().map(PracticeRouteSource::Acquired);
    }
    let reference = source.strip_prefix("saved:")?;
    reference.parse::<crate::word_sets::WordSetId>().ok()?;
    Some(PracticeRouteSource::Personal(reference.to_owned()))
}
