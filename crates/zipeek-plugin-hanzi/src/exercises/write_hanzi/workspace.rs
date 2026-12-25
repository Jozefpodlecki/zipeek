use std::{collections::HashMap, rc::Rc};
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use yew::prelude::*;

use zipeek_hanzi_writing_web::HanziWriting;
use zipeek_application::practice::WriteHanziOptions;
use zipeek_pedagogy::learning::assessment::*;

use super::loader::*;
use super::progress::*;
use super::prompt::WritingPrompt;

#[derive(Properties, PartialEq)]
pub struct WriteHanziExerciseProps {
    pub vocabulary: HashMap<String, String>,
    pub seed: u64,
    pub session_seed: u64,
    pub ordinal: usize,
    pub options: WriteHanziOptions,
    pub on_completed: Callback<ExerciseAssessment>,
    pub on_ready_change: Callback<bool>,
}

#[function_component(WriteHanziExercise)]
pub fn write_hanzi_exercise(props: &WriteHanziExerciseProps) -> Html {
    let loaded = use_writing_word(
        &props.vocabulary,
        props.seed,
        props.session_seed,
        props.ordinal,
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
            <div
                class="space-y-3"
                role="alert"
            >
                <p>{error}</p>
                <Button
                    on_click={loaded.retry}
                    class="min-h-11 rounded-lg border border-line px-4 font-semibold"
                    data={DataAttributes::default().with("data-action", "retry-writing-vocabulary")}
                >{"Retry loading vocabulary"}</Button>
            </div>
        },
        WordPreparation::Ready(prepared) => html! {
            <WritingExerciseInstance
                key={loaded.identity.to_string()}
                {prepared}
                options={props.options}
                seed={props.seed}
                on_completed={props.on_completed.clone()}
                on_ready_change={props.on_ready_change.clone()}
            />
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
    let character = props.prepared.target;
    let progress = use_reducer(|| CharacterProgress::new());
    {
        let on_completed = props.on_completed.clone();
        use_effect_with(progress.assessment(), move |assessment| {
            if let Some(assessment) = assessment {
                on_completed.emit(assessment.clone());
            }
        });
    }
    let on_next = {
        let progress = progress.clone();
        Callback::from(move |evidence: AssessmentEvidence| {
            if evidence.target == character.character.to_string() {
                progress.dispatch(evidence);
            }
        })
    };
    html! {
        <section
            data-exercise="write-hanzi"
            data-exercise-owner="hanzi"
            data-writing-practice-workspace=""
            data-practice-exercise-surface=""
            aria-label="Write the displayed Chinese character"
            class="grid w-full min-w-0 items-center gap-3 md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:gap-4"
        >
            <WritingPrompt
                word={word.clone()}
                options={props.options}
                source_index={character.source_index}
            />
            <HanziWriting
                key={character.source_index.to_string()}
                character={character.character.to_string()}
                on_completed={Some(on_next)}
                on_completion_change={Some(props.on_ready_change.clone())}
                options={Some(props.options)}
                seed={props.seed.wrapping_add(character.source_index as u64)}
            />
        </section>
    }
}
