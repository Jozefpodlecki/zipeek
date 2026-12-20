use crate::app::exercise_is_registered;
use crate::word_sets::WordSetId;
use crate::practice::state::setup_flow::*;
use zipeek_application::preferences::HskPreferences;
use zipeek_exercises::practice_draft::VocabularySource;

use std::collections::HashMap;

pub fn initial_practice_flow(
    source: String,
    choice: HskPreferences,
    database: &zipeek_services::dictionary::Database,
) -> Result<PracticeSetupFlow, zipeek_application::practice::CatalogueConfigurationError> {
    let source = parse_source(&source);
    let acquired = matches!(&source, Some(PracticeRouteSource::Acquired(_)));
    let mut flow = PracticeSetupFlow::with_source(source);
    flow.apply_catalogue_defaults(database.exercise_definitions().iter().filter(|definition| {
        exercise_is_registered(database, &definition.exercise_code)
    }))?;
    if matches!(&flow.draft.material.vocabulary, VocabularySource::RecallReview) {
        flow.exercise_options.selection_show_pinyin = false;
        flow.exercise_options.selection_play_hanzi_audio = false;
        flow.exercise_options.selection_autoplay_audio = false;
    }
    if acquired {
        flow.exercise_options.matching_show_pinyin = false;
        flow.exercise_options.matching_play_hanzi_audio = false;
    }
    if let VocabularySource::Dictionary(filters) = &mut flow.draft.material.vocabulary {
        let choice = choice.normalized();
        filters.hsk = choice.selected_bands();
        flow.hsk_standard = choice.standard;
    }
    Ok(flow)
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
    reference.parse::<WordSetId>().ok()?;
    Some(PracticeRouteSource::Personal(reference.to_owned()))
}
