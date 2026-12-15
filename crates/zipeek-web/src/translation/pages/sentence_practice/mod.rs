use crate::app::use_query_params;
use crate::platform::ai::use_ai_runtime;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use crate::word_sets::use_word_set_repository;
mod actions;
mod state;
mod view;

use std::collections::HashMap;

use crate::dictionary::use_word_query_service;
use yew::prelude::*;
use zipeek_ai_protocol::starter_set;
use zipeek_exercises::translation::DirectionSelection;

use crate::practice::use_quiz_session;

use state::{TranslationController, TranslationRuntime, TranslationSession};

fn source_from_query(query: &HashMap<String, String>) -> String {
    query
        .get("source")
        .cloned()
        .or_else(|| query.get("set").map(|set| format!("starter:{set}")))
        .filter(|source| {
            source.starts_with("hsk:")
                || source.starts_with("filters:")
                || source.starts_with("saved:")
                || source
                    .strip_prefix("starter:")
                    .is_some_and(|id| starter_set(id).is_some())
        })
        .unwrap_or_else(|| "hsk:3:1".to_owned())
}

fn direction_from_query(query: &HashMap<String, String>) -> DirectionSelection {
    match query.get("direction").map(String::as_str) {
        Some("zh-to-en") => DirectionSelection::ChineseToEnglish,
        Some("en-to-zh") => DirectionSelection::EnglishToChinese,
        _ => DirectionSelection::Mixed,
    }
}

#[function_component(SentencePracticePage)]
pub fn sentence_translation() -> Html {
    let query = use_query_params();
    let initial_source = source_from_query(&query);
    let round_limit = query
        .get("count")
        .and_then(|value| value.parse::<u32>().ok())
        .filter(|count| matches!(count, 5 | 10));

    let direction = direction_from_query(&query);

    let cap_ai = use_ai_runtime();
    let cap_word_sets = use_word_set_repository();
    let quiz_session = use_quiz_session();
    let word_queries = use_word_query_service();
    let practice = use_practice_repository();

    let session = {
        let quiz_session = quiz_session.clone();
        use_reducer(move || {
            TranslationSession::new(initial_source, direction, quiz_session.allocate_scope())
        })
    };
    let runtime = use_mut_ref(TranslationRuntime::new);
    let controller = TranslationController {
        ai: cap_ai.clone(),
        session,
        runtime,
        word_queries,
        practice,
        storage: cap_word_sets.clone(),
        round_limit,
        quiz_session,
    };

    {
        let controller = controller.clone();
        use_effect_with((), move |_| {
            move || {
                controller.invalidate_request();
                controller.abandon_pending();
            }
        });
    }

    view::render(&controller, actions::callbacks(&controller))
}
