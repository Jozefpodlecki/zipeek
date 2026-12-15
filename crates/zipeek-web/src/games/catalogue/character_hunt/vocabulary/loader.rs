use super::super::config::VocabularySource;
use super::repository::{VocabularyError, load_candidates};
use crate::dictionary::{WordQueryService, use_word_query_service};
use zipeek_services::practice::PracticeRepository;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::character_hunt::Candidate;

#[derive(Clone)]
pub enum VocabularyLoadState {
    Loading,
    Empty,
    Ready(Vec<Candidate>),
    Failed(Rc<VocabularyError>),
}

#[hook]
pub fn use_hunt_vocabulary(source: VocabularySource) -> VocabularyLoadState {
    let words = use_word_query_service();
    let practice = use_practice_repository();
    let key = (source, words, practice);
    let result = use_state(|| {
        None::<(
            (VocabularySource, WordQueryService, PracticeRepository),
            VocabularyLoadState,
        )>
    });
    {
        let result = result.clone();
        use_effect_with(key.clone(), move |key| {
            let live = Rc::new(Cell::new(true));
            let pending = live.clone();
            let key = key.clone();
            result.set(None);
            spawn_local(async move {
                let state = match load_candidates(&key.1, &key.2, &key.0).await {
                    Ok(words) if words.is_empty() => VocabularyLoadState::Empty,
                    Ok(words) => VocabularyLoadState::Ready(words),
                    Err(error) => VocabularyLoadState::Failed(Rc::new(error)),
                };
                if pending.get() {
                    result.set(Some((key, state)));
                }
            });
            move || live.set(false)
        });
    }
    match &*result {
        Some((loaded_key, state)) if loaded_key == &key => state.clone(),
        _ => VocabularyLoadState::Loading,
    }
}
