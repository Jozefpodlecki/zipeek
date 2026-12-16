use std::{collections::HashMap, rc::Rc};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use yew::prelude::*;

use zipeek_hanzi_writing_web::HanziWriting;
use zipeek_application::practice::WriteHanziOptions;
use zipeek_pedagogy::learning::assessment::{AssessmentEvidence, ExerciseAssessment};

use super::loader::{PreparedWritingWord, WordPreparation, use_writing_word};
use super::progress::{CharacterPosition, CharacterProgress};
use super::prompt::WritingPrompt;

#[derive(Properties, PartialEq)]
pub struct WriteHanziExerciseProps {
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub options: WriteHanziOptions,
    pub on_completed: Callback<ExerciseAssessment>,
    pub on_ready_change: Callback<bool>,
}

#[function_component(WriteHanziExercise)]
pub fn write_hanzi_exercise(props: &WriteHanziExerciseProps) -> Html {
    let loaded = use_writing_word(
        &props.vocabulary,
        props.seed,
        props.options.character_policy,
    );
    {
        let on_ready_change = props.on_ready_change.clone();
        use_effect_with(loaded.identity, move |_| on_ready_change.emit(false));
    }
    match loaded.preparation {
        WordPreparation::Loading => {
            html! {
                <p role="status">
                    {"Loading writing vocabulary..."}
                </p>
            }
        }
        WordPreparation::Empty => {
            html! {
                <p role="alert">
                    {"No eligible characters for this writing configuration. Change the character policy or vocabulary source."}
                </p>
            }
        }
        WordPreparation::Failed(error) => html! {
            <div class="space-y-3" role="alert">
                <p>{error}</p>
                <Button on_click={loaded.retry} class="min-h-11 rounded-lg border border-line px-4 font-semibold" data={DataAttributes::default().with("data-action", "retry-writing-vocabulary")}>{"Retry loading vocabulary"}</Button>
            </div>
        },
        WordPreparation::Ready(prepared) => html! {
            <WritingExerciseInstance key={loaded.identity.to_string()} {prepared}
                options={props.options} seed={props.seed} on_completed={props.on_completed.clone()}
                on_ready_change={props.on_ready_change.clone()} />
        },
    }
}

#[derive(Properties, PartialEq)]
struct WritingExerciseInstanceProps {
    prepared: Rc<PreparedWritingWord>,
    seed: u64,
    options: WriteHanziOptions,
    on_completed: Callback<ExerciseAssessment>,
    on_ready_change: Callback<bool>,
}

#[function_component(WritingExerciseInstance)]
fn writing_exercise_instance(props: &WritingExerciseInstanceProps) -> Html {
    let word = &props.prepared.word;
    let characters = &props.prepared.targets;
    let total = characters.len();
    let progress = use_reducer(move || CharacterProgress::new(total));
    let position = progress.position();
    {
        let on_completed = props.on_completed.clone();
        use_effect_with(progress.assessment(), move |assessment| {
            if let Some(assessment) = assessment {
                on_completed.emit(assessment.clone());
            }
        });
    }
    let index = match position {
        CharacterPosition::Writing(index) => index,
        CharacterPosition::Finished => total.saturating_sub(1),
    };
    let Some(character) = characters.get(index) else {
        return html! {
            <p role="alert">
                {"No eligible characters for writing."}
            </p>
        };
    };
    let on_next = {
        let progress = progress.clone();
        Callback::from(move |evidence: AssessmentEvidence| progress.dispatch((index, evidence)))
    };
    html! {
        <section data-exercise="write-hanzi" data-exercise-owner="hanzi" data-writing-practice-workspace="" data-practice-exercise-surface="" aria-label="Write the displayed Chinese character"
            class="grid w-full min-w-0 items-center gap-3 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-4">
            <WritingPrompt word={word.clone()} options={props.options}
                source_index={character.source_index} character_index={index} character_count={total} />
            <HanziWriting key={index.to_string()}
                character={character.character.to_string()}
                on_completed={Some(on_next)}
                on_completion_change={if index + 1 == total { Some(props.on_ready_change.clone()) } else { None }}
                options={Some(props.options)} seed={props.seed.wrapping_add(index as u64)} />
        </section>
    }
}
