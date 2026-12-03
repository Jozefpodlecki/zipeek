use super::{
    LocalQuizSessionProps,
    state::{QuizInteractionAction, QuizInteractionState, selected_quiz_format},
};
use crate::platform::database::hooks::use_word_query_service;
use crate::practice::session_ui::vocabulary_exercises::load_words;
use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_exercises::local_quiz::{QuizRound, QuizWord, prepare_for_format_with_count};

#[hook]
pub(super) fn use_quiz_round(
    props: &LocalQuizSessionProps,
    interaction: UseReducerHandle<QuizInteractionState>,
) -> UseStateHandle<Option<Result<QuizRound, String>>> {
    let word_queries = use_word_query_service();
    let round = use_state(|| None::<Result<QuizRound, String>>);
    {
        let word_queries = word_queries.clone();
        let round = round.clone();
        let interaction = interaction.clone();
        use_effect_with(
            (
                props.vocabulary.clone(),
                props.seed,
                props.mode,
                props.quiz_format.clone(),
                props.pair_count,
                props.generated_words.clone(),
            ),
            move |(vocabulary, seed, mode, token, pair_count, generated_words)| {
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                let vocabulary = vocabulary.clone();
                let generated_words = generated_words.clone();
                let seed = *seed;
                let pair_count = usize::from(*pair_count);
                let format = selected_quiz_format(token, *mode);
                round.set(None);
                interaction.dispatch(QuizInteractionAction::Reset);
                spawn_local(async move {
                    let result = if let Some(words) = generated_words {
                        format.and_then(|variant| {
                            prepare_for_format_with_count(&words, seed, variant, pair_count)
                                .map_err(|error| {
                                    format!("Cannot prepare generated matching pairs: {error:?}")
                                })
                        })
                    } else {
                        let loaded = load_words(&word_queries, &vocabulary, true).await;
                        loaded.and_then(|words| {
                            let format = format?;
                            let candidates = words
                                .iter()
                                .filter_map(|word| {
                                    let meaning = word.english.as_deref()?.split('|').next()?.trim();
                                    if meaning.is_empty() {
                                        return None;
                                    }
                                    Some(QuizWord {
                                        id: word.id.as_i32(),
                                        hanzi: word.simplified.clone(),
                                        meaning: meaning.to_owned(),
                                        pinyin: word.pinyin.clone(),
                                    })
                                })
                                .collect::<Vec<_>>();
                            let prepared = prepare_for_format_with_count(
                                &candidates, seed, format, pair_count,
                            );
                            prepared.map_err(|error| {
                                format!("Cannot prepare matching vocabulary: {error:?}. Choose enough distinct words with distinct meanings for the configured number of pairs.")
                            })
                        })
                    };
                    if pending.get() {
                        round.set(Some(result));
                    }
                });
                move || alive.set(false)
            },
        );
    }

    round
}
