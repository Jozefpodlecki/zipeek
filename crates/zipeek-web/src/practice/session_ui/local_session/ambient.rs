use std::{
    cell::Cell,
    collections::{BTreeSet, HashMap},
    rc::Rc,
};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::dictionary::use_word_query_service;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use crate::settings::use_preferences_service;
use crate::shared::{AmbientField, AmbientMode, shuffle_ambient_pool};

#[derive(Properties, PartialEq)]
pub struct AmbientVocabularyProps {
    pub vocabulary: HashMap<String, String>,
    pub panel: NodeRef,
}

const POOL_LIMIT: usize = 256;

fn is_hanzi(character: char) -> bool {
    matches!(character, '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}')
}

fn vocabulary_pool(words: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut pool = BTreeSet::new();
    for word in words {
        let length = word.chars().count();
        if (1..=6).contains(&length) && word.chars().all(is_hanzi) {
            pool.insert(word);
        } else {
            pool.extend(
                word.chars()
                    .filter(|&character| is_hanzi(character))
                    .map(|character| character.to_string()),
            );
        }
    }
    let mut shuffled = shuffle_ambient_pool(pool.into_iter().collect());
    shuffled.truncate(POOL_LIMIT);
    shuffled
}

#[function_component(PracticeAmbientVocabulary)]
pub fn practice_ambient_vocabulary(props: &AmbientVocabularyProps) -> Html {
    let preferences = use_preferences_service();
    let enabled = preferences.read().ambient_practice_vocabulary;
    if !enabled {
        return Html::default();
    }
    html! {
        <PracticeAmbientField
            vocabulary={props.vocabulary.clone()}
            panel={props.panel.clone()}
        />
    }
}

#[function_component(PracticeAmbientField)]
fn practice_ambient_field(props: &AmbientVocabularyProps) -> Html {
    let practice = use_practice_repository();
    let queries = use_word_query_service();
    let characters = use_state_eq(Vec::<String>::new);
    {
        let characters = characters.clone();
        use_effect_with(props.vocabulary.clone(), move |vocabulary| {
            let cancelled = Rc::new(Cell::new(false));
            characters.set(Vec::new());
            let vocabulary = vocabulary.clone();
            let active = cancelled.clone();
            spawn_local(async move {
                let result =
                    if !vocabulary.contains_key("source") && !vocabulary.contains_key("set_ids") {
                        queries
                            .ambient_vocabulary()
                            .await
                            .map_err(|error| error.to_string())
                    } else {
                        practice.load_words(&vocabulary, false)
                            .await
                            .map_err(|error| error.to_string())
                            .map(|words| words.into_iter().map(|word| word.simplified).collect())
                    };
                if active.get() {
                    return;
                }
                match result {
                    Ok(words) => characters.set(vocabulary_pool(words)),
                    Err(error) => log::warn!("Ambient Practice vocabulary unavailable: {error}"),
                }
            });
            move || cancelled.set(true)
        });
    }
    html! {
        <AmbientField
            characters={(*characters).clone()}
            panel_ref={props.panel.clone()}
            mode={AmbientMode::Practice}
        />
    }
}
