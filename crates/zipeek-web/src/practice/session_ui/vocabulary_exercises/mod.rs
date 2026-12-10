use std::rc::Rc;

use yew::prelude::*;

use zipeek_pedagogy::learning::assessment::ExerciseAssessment;

mod answer;
mod answer_review;
mod character_builder;
mod round;
mod type_exercise;
mod vocabulary;
mod word_mosaics;

use character_builder::CharacterBuilder;
use zipeek_exercises::vocabulary_round::VocabularyRoundResult;
use type_exercise::TypeExercise;
use word_mosaics::WordMosaics;

pub use round::VocabularyRequest;
use zipeek_exercises::vocabulary_round::PreparedVocabulary;
pub use vocabulary::{VocabularySelection, VocabularySelectionError, load_words};

#[derive(Properties, PartialEq)]
pub struct VocabularyExercisePageProps {
    pub exercise: Rc<PreparedVocabulary>,
    pub on_assessed: Callback<ExerciseAssessment>,
    pub on_review_change: Callback<bool>,
}

#[function_component(VocabularyExercisePage)]
pub fn vocabulary_exercise_page(props: &VocabularyExercisePageProps) -> Html {
    let on_round_completed = {
        let on_assessed = props.on_assessed.clone();
        Callback::from(move |result: VocabularyRoundResult| on_assessed.emit(result.assessed()))
    };
    let exercise = match props.exercise.as_ref() {
        PreparedVocabulary::Type { word, options } => html! {
            <TypeExercise
                word={word.clone()}
                options={*options}
                on_completed={on_round_completed}
            />
        },
        PreparedVocabulary::CharacterBuilder {
            word,
            pool,
            seed,
            options,
        } => html! {
            <CharacterBuilder
                word={word.clone()}
                words={pool.clone()}
                seed={*seed}
                options={*options}
                on_completed={on_round_completed}
                on_review_change={props.on_review_change.clone()}
            />
        },
        PreparedVocabulary::WordMosaics {
            words,
            seed,
            options,
        } => html! {
            <WordMosaics
                words={words.clone()}
                show_pinyin={options.pinyin}
                seed={*seed}
                on_completed={on_round_completed}
            />
        },
    };
    html! {
        <section data-component="vocabulary-exercise" data-state="active" class="mx-auto w-full max-w-4xl">
            {exercise}
        </section>
    }
}
