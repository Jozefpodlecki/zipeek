use std::{cell::Cell, rc::Rc};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_db::sentence_bank::{SentenceBankQuery, SentenceBankResponse, SentenceSetRecord};
use zipeek_exercises::material::SentenceSource;
use zipeek_services::database::DatabaseService;

use crate::platform::service_hooks::use_database_service;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SentenceSources {
    pub sets: Vec<SentenceSetRecord>,
    pub has_saved: bool,
}

impl SentenceSources {
    pub fn available(&self, source: &SentenceSource) -> bool {
        match source {
            SentenceSource::GeneratedFromVocabulary => true,
            SentenceSource::AllSaved => self.has_saved,
            SentenceSource::PersonalSet(id) => self
                .sets
                .iter()
                .any(|set| set.id == id.as_str() && !set.members.is_empty()),
        }
    }
}

async fn load(database: DatabaseService) -> Result<SentenceSources, String> {
    let SentenceBankResponse::Sets(sets) = database
        .sentence_bank_query(SentenceBankQuery::ListSets)
        .await
        .map_err(|error| error.to_string())?
    else {
        return Err("Unexpected Sentence Set response".to_owned());
    };
    let SentenceBankResponse::Sentences(saved) = database
        .sentence_bank_query(SentenceBankQuery::ListSentences {
            search: String::new(),
            offset: 0,
            limit: 1,
        })
        .await
        .map_err(|error| error.to_string())?
    else {
        return Err("Unexpected sentence response".to_owned());
    };
    Ok(SentenceSources {
        sets,
        has_saved: !saved.is_empty(),
    })
}

#[hook]
pub fn use_sentence_sources(
    required: bool,
) -> UseStateHandle<Option<Result<SentenceSources, String>>> {
    let database = use_database_service();
    let state = use_state(|| None);
    {
        let state = state.clone();
        use_effect_with((required, database), move |(required, database)| {
            let active = Rc::new(Cell::new(true));
            state.set(None);
            if *required {
                let active = active.clone();
                let database = database.clone();
                spawn_local(async move {
                    let result = load(database).await;
                    if active.get() {
                        state.set(Some(result));
                    }
                });
            }
            move || active.set(false)
        });
    }
    state
}
