use wasm_bindgen_futures::spawn_local;

use std::{cell::Cell, collections::HashMap, rc::Rc};

use yew::prelude::*;
use yew_router::prelude::Link;
use zipeek_core::Word;

use crate::app::Route;
use crate::practice::options::VocabularyExerciseOptions;
use crate::practice::session_store::ExerciseAssessment;
use crate::practice::session_store::ExerciseVerdict;
use crate::practice::use_practice_repository;

mod answer;
mod character;
mod character_builder;
mod mosaic;
mod progress;
mod type_assessment;
mod type_exercise;
mod vocabulary;
mod word_mosaics;

use character_builder::CharacterBuilder;
use progress::{ProgressAction, SessionProgress, VocabularyRoundResult};
use type_exercise::TypeExercise;
pub use vocabulary::load_words;
use word_mosaics::WordMosaics;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VocabularyExerciseMode {
    TypeExercise,
    CharacterBuilder,
    WordMosaics,
}

impl VocabularyExerciseMode {
    fn title(self) -> &'static str {
        zipeek_exercises::definition::exercise_title(match self {
            Self::TypeExercise => "type",
            Self::CharacterBuilder => "character-builder",
            Self::WordMosaics => "word-mosaics",
        })
    }

    fn words_per_round(self) -> usize {
        match self {
            Self::WordMosaics => 8,
            Self::TypeExercise | Self::CharacterBuilder => 1,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct VocabularyExercisePageProps {
    #[prop_or_default]
    pub session_query: Option<HashMap<String, String>>,
    #[prop_or_default]
    pub on_completed: Option<Callback<()>>,
    #[prop_or_default]
    pub on_assessed: Option<Callback<ExerciseAssessment>>,
    #[prop_or_default]
    pub on_review_change: Callback<bool>,
    #[prop_or_default]
    pub instance_seed: u64,
    pub exercise_options: VocabularyExerciseOptions,
}

#[function_component(VocabularyExercisePage)]
pub fn vocabulary_exercise_page(props: &VocabularyExercisePageProps) -> Html {
    let word_queries = use_practice_repository();
    let in_session = props.on_completed.is_some() || props.on_assessed.is_some();
    let query = props.session_query.clone().unwrap_or_default();
    let exercise_options = props.exercise_options;

    let mode = match exercise_options {
        VocabularyExerciseOptions::TypeExercise(_) => VocabularyExerciseMode::TypeExercise,
        VocabularyExerciseOptions::CharacterBuilder(_) => VocabularyExerciseMode::CharacterBuilder,
        VocabularyExerciseOptions::WordMosaics(_) => VocabularyExerciseMode::WordMosaics,
    };

    let round_limit = query
        .get("rounds")
        .and_then(|value| value.parse::<usize>().ok())
        .filter(|count| (1..=20).contains(count));

    let progress = use_reducer(SessionProgress::default);
    let pool = use_state(|| None::<Result<Vec<Word>, String>>);

    {
        let word_queries = word_queries.clone();
        let progress = progress.clone();
        let pool = pool.clone();
        let instance_seed = props.instance_seed;

        use_effect_with(
            (query.clone(), mode, instance_seed),
            move |(query, mode, _)| {
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                let query = query.clone();
                let unique_meanings = *mode == VocabularyExerciseMode::WordMosaics;

                pool.set(None);
                progress.dispatch(ProgressAction::Reset);

                spawn_local(async move {
                    let result = load_words(&word_queries, &query, unique_meanings).await;
                    if pending.get() {
                        pool.set(Some(result));
                    }
                });

                move || alive.set(false)
            },
        );
    }

    let Some(Ok(words)) = &*pool else {
        return html! {
            <main
                data-component="vocabulary-exercise-status"
                data-state={if matches!(&*pool, Some(Err(_))) { "error" } else { "loading" }}
                class="mx-auto max-w-4xl rounded-3xl border border-line bg-surface p-8"
            >
                {if in_session {
                    Html::default()
                } else {
                    html! {
                        <h1 class="text-2xl font-bold">{mode.title()}</h1>
                    }
                }}
                <p
                    role={if matches!(&*pool, Some(Err(_))) { "alert" } else { "status" }}
                    aria-live="polite"
                    class="mt-4"
                >
                    {match &*pool {
                        None => "Preparing your selected vocabulary…".to_owned(),
                        Some(Err(error)) => format!("Could not load vocabulary: {error}"),
                        _ => String::new(),
                    }}
                </p>
                {if in_session {
                    Html::default()
                } else {
                    html! {
                        <Link<Route>
                            to={Route::PracticeSetup}
                            classes="mt-6 inline-block underline"
                        >
                            {"Back to practice"}
                        </Link<Route>>
                    }
                }}
            </main>
        };
    };

    let words = match exercise_options {
        VocabularyExerciseOptions::TypeExercise(options) => words
            .iter()
            .filter(|word| type_assessment::valid_word(word, options))
            .cloned()
            .collect::<Vec<_>>(),
        VocabularyExerciseOptions::WordMosaics(options) => words
            .iter()
            .filter(|word| {
                let length = word.simplified.chars().count();
                options.length == 0
                    || (options.length == 4 && length >= 4)
                    || length == usize::from(options.length)
            })
            .cloned()
            .collect(),
        _ => words.clone(),
    };
    let width = match exercise_options {
        VocabularyExerciseOptions::WordMosaics(options) => usize::from(options.pairs),
        _ => mode.words_per_round(),
    };

    if words.len() < width {
        return html! {
            <main
                class="mx-auto max-w-3xl rounded-2xl border border-line bg-surface p-8"
                role="alert"
                data-component="vocabulary-exercise-unavailable"
            >
                {format!(
                    "Not enough eligible words for {}. Select another vocabulary source.",
                    mode.title()
                )}
                <div class="mt-4">
                    {if in_session {
                        Html::default()
                    } else {
                        html! {
                            <Link<Route> to={Route::PracticeSetup}>
                                {"Back to practice"}
                            </Link<Route>>
                        }
                    }}
                </div>
            </main>
        };
    }

    if progress.completed {
        return html! {
            <main
                data-component="vocabulary-exercise-completed"
                data-state="complete"
                class="mx-auto max-w-3xl space-y-5 rounded-3xl border border-line bg-surface p-8 text-center"
            >
                <h1 class="text-2xl font-bold">{"Practice complete"}</h1>
                <p class="text-muted">
                    {format!("{} rounds completed", progress.round + 1)}
                </p>
                {if in_session {
                    Html::default()
                } else {
                    html! {
                        <Link<Route>
                            to={Route::PracticeSetup}
                            classes="inline-flex min-h-11 items-center rounded-xl bg-brand-action px-5 font-semibold text-white"
                        >
                            {"Back to practice"}
                        </Link<Route>>
                    }
                }}
            </main>
        };
    }

    let on_round_completed = {
        let progress = progress.clone();
        let on_session_completed = props.on_completed.clone();
        let on_assessed = props.on_assessed.clone();

        Callback::from(move |result: VocabularyRoundResult| {
            if round_limit.is_some_and(|limit| progress.round + 1 >= limit) {
                if let Some(callback) = &on_assessed {
                    let attempts = progress.attempts.saturating_add(result.attempts);
                    let mistakes = progress.mistakes.saturating_add(result.mistakes);
                    let correct_rounds = progress.correct_rounds + usize::from(result.correct);
                    let mut assessment = result.assessed();
                    assessment
                        .item_evidence
                        .splice(0..0, progress.item_evidence.iter().cloned());
                    assessment.hints = assessment
                        .item_evidence
                        .iter()
                        .map(|item| u32::from(item.hints))
                        .sum::<u32>()
                        .min(u16::MAX as u32) as u16;
                    assessment.assisted = assessment.item_evidence.iter().any(|item| item.assisted);
                    assessment.verdict = if correct_rounds != progress.round + 1 {
                        ExerciseVerdict::Incorrect
                    } else if mistakes > 0
                        || assessment.assisted
                        || assessment.hints > 0
                        || assessment
                            .item_evidence
                            .iter()
                            .any(|item| !matches!(item.verdict, ExerciseVerdict::Correct))
                    {
                        ExerciseVerdict::PartiallyCorrect
                    } else {
                        ExerciseVerdict::Correct
                    };
                    assessment.attempts = attempts.clamp(1, u16::MAX as u32) as u16;
                    assessment.mistakes = mistakes.min(u16::MAX as u32) as u16;
                    callback.emit(assessment);
                } else if let Some(callback) = &on_session_completed {
                    callback.emit(());
                } else {
                    progress.dispatch(ProgressAction::Finish { result });
                }
            } else {
                progress.dispatch(ProgressAction::NextRound { result });
            }
        })
    };

    let index = (props.instance_seed as usize % words.len() + progress.round * width) % words.len();

    let seed = props.instance_seed ^ (progress.round * width) as u64;

    let exercise = match exercise_options {
        VocabularyExerciseOptions::CharacterBuilder(options) => html! {
            <CharacterBuilder
                key={format!("character-{index}-{}", progress.round)}
                word={words[index].clone()}
                words={words.clone()}
                seed={seed}
                options={options}
                on_completed={on_round_completed}
                on_review_change={props.on_review_change.clone()}
            >
                {if in_session {
                    Html::default()
                } else {
                    html! {
                        <Link<Route>
                            to={Route::PracticeSetup}
                            classes="rounded-xl border border-line px-6 py-4 font-semibold"
                        >
                            {"Exit practice"}
                        </Link<Route>>
                    }
                }}
            </CharacterBuilder>
        },

        VocabularyExerciseOptions::TypeExercise(options) => html! {
            <TypeExercise
                key={format!("type-{index}-{}", progress.round)}
                word={words[index].clone()}
                options={options}
                on_completed={on_round_completed}
            >
                {if in_session {
                    Html::default()
                } else {
                    html! {
                        <Link<Route>
                            to={Route::PracticeSetup}
                            classes="rounded-xl border border-line px-6 py-4 font-semibold"
                        >
                            {"Exit practice"}
                        </Link<Route>>
                    }
                }}
            </TypeExercise>
        },

        VocabularyExerciseOptions::WordMosaics(options) => {
            let group = (0..width)
                .map(|offset| words[(index + offset) % words.len()].clone())
                .collect::<Vec<_>>();

            html! {
                <WordMosaics
                    key={format!("mosaics-{index}-{}", progress.round)}
                    words={group}
                    show_pinyin={options.pinyin}
                    seed={seed}
                    on_completed={on_round_completed}
                />
            }
        }
    };

    html! {
        <main
            data-component="vocabulary-exercise"
            data-state="active"
            class={if in_session { "mx-auto w-full max-w-4xl" } else { "mx-auto w-full max-w-5xl p-3 sm:p-6" }}
        >
            {if !in_session && mode != VocabularyExerciseMode::CharacterBuilder {
                html! { <h1 class="mb-5 text-2xl font-bold">{mode.title()}</h1> }
            } else { Html::default() }}
            {exercise}
            {if !in_session && matches!(exercise_options, VocabularyExerciseOptions::WordMosaics(_)) {
                html! { <Link<Route> to={Route::PracticeSetup} classes="mt-4 inline-flex rounded-xl border border-line px-6 py-4 font-semibold">{"Exit practice"}</Link<Route>> }
            } else { Html::default() }}
        </main>
    }
}
