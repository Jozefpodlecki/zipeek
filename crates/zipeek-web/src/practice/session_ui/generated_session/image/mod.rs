use zipeek_plugin_web::practice::review_slot::*;
use zipeek_ui::layout::PanelStyle;
mod layout;
mod state;

use std::collections::BTreeSet;
use zipeek_application::practice::ImageSource;
use zipeek_local_tls::IMAGE_URL;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

use yew::prelude::*;
use zipeek_exercises::image_questions::*;

use zipeek_plugin_web::practice::{feedback::*, instruction::InstructionIcon, surface::ExerciseSurface};
use crate::practice::components::image_answer_grid::ImageAnswerGrid;
use crate::practice::generated::GeneratedImageChoice;

use self::layout::ImagePlacement;
use self::state::*;

#[derive(Properties, PartialEq)]
pub struct ImagePracticeProps {
    pub choices: Vec<GeneratedImageChoice>,
    pub correct_ids: BTreeSet<i32>,
    pub grid_size: u8,
    pub seed: u64,
    pub image: ImageSource,
    pub scene: String,
    pub on_scored: Callback<bool>,
    pub on_regenerate: Callback<MouseEvent>,
}

#[function_component(ImagePractice)]
pub fn image_practice(props: &ImagePracticeProps) -> Html {
    let state = use_reducer_eq(ImageAnswerState::default);
    let image_url = props.image.resolve_url(IMAGE_URL);
    let load = if image_url.is_some() {
        state.load
    } else {
        ImageLoad::Failed
    };
    let options = ImageVocabularyOptions {
        grid_size: props.grid_size,
        correct_count: props.correct_ids.len() as u8,
    };
    let mode = ImageQuestionMode::Grid(options);
    let on_load = {
        let state = state.clone();
        Callback::from(move |_: Event| state.dispatch(ImageAction::Loaded))
    };
    let on_error = {
        let state = state.clone();
        Callback::from(move |_: Event| state.dispatch(ImageAction::Failed))
    };
    let on_toggle = {
        let state = state.clone();
        Callback::from(move |id: i32| state.dispatch(ImageAction::Select { id, mode }))
    };
    let on_check = {
        let state = state.clone();
        let required = props.correct_ids.len();
        Callback::from(move |_: MouseEvent| state.dispatch(ImageAction::Check { required }))
    };
    let on_continue = {
        let on_scored = props.on_scored.clone();
        let correct = state.selected == props.correct_ids;
        Callback::from(move |_: MouseEvent| on_scored.emit(correct))
    };
    let placement = ImagePlacement::from_seed(props.seed);
    let image_classes = classes!(
        "order-first",
        "min-w-0",
        "flex",
        "items-start",
        "justify-center",
        placement.image_order(),
    );
    let words = props
        .choices
        .iter()
        .map(|choice| VisualWord {
            assessed: choice.assessed.clone(),
            id: choice.id,
            hanzi: choice.hanzi.clone(),
            english: choice.english.clone(),
        })
        .collect::<Vec<_>>();
    let instruction = if props.correct_ids.len() == 1 {
        "Which word is shown?"
    } else {
        "Which words are shown?"
    };
    html! {
        <section
            class="mx-auto grid w-full max-w-6xl items-start gap-5 lg:grid-cols-2 lg:gap-8"
            data-generated-image=""
            data-image-placement={placement.name()}
        >
            <div class={image_classes}>
                <ImagePanel
                    url={image_url}
                    load={load}
                    on_load={on_load}
                    on_error={on_error}
                    on_regenerate={props.on_regenerate.clone()}
                />
            </div>
            <div class="min-w-0">
                <ExerciseSurface
                    icon={InstructionIcon::Exercise("image-vocabulary")}
                    instruction={instruction}
                >
                    <div class="space-y-4">
                        <ImageAnswerGrid
                            words={words}
                            selected={state.selected.clone()}
                            columns={props.grid_size}
                            checked={state.checked}
                            disabled={load != ImageLoad::Ready}
                            on_toggle={on_toggle}
                        />
                        <ExerciseReviewSlot
                            phase={ReviewPhase::from_reviewed(state.checked)}
                            actions={if state.checked { Html::default() } else { html! { <ExercisePrimaryAction label="Check answer" on_activate={on_check}
                                    disabled={state.selected.len() != props.correct_ids.len()
                                        || load != ImageLoad::Ready} /> } } }
                        >
                            if state.checked {
                                <ExerciseReview reserved=true
                                    verdict={if state.selected == props.correct_ids {
                                        FeedbackVerdict::Correct
                                    } else {
                                        FeedbackVerdict::Incorrect
                                    }}
                                    on_continue={on_continue}>
                                    <p class="text-sm">{format!("Expected: {}", props.choices.iter()
                                        .filter(|word| props.correct_ids.contains(&word.id))
                                        .map(|word| word.hanzi.as_str()).collect::<Vec<_>>().join(", "))}</p>
                                </ExerciseReview>
                            }
                        </ExerciseReviewSlot>
                    </div>
                </ExerciseSurface>
            </div>
        </section>
    }
}

#[derive(Properties, PartialEq)]
struct ImagePanelProps {
    url: Option<String>,
    load: ImageLoad,
    on_load: Callback<Event>,
    on_error: Callback<Event>,
    on_regenerate: Callback<MouseEvent>,
}

#[function_component(ImagePanel)]
fn image_panel(props: &ImagePanelProps) -> Html {
    html! {
        <div class="w-full max-w-[480px] space-y-3">
            if let Some(url) = &props.url {
                <img
                    crossorigin="anonymous"
                    src={url.clone()}
                    alt="Generated vocabulary illustration"
                    class={classes!("mx-auto", "aspect-square", "w-full", "max-w-[420px]", "rounded-2xl", "border", "border-line", "object-contain", if props.load == ImageLoad::Failed { "hidden" } else { "" })}
                    onload={props.on_load.clone()}
                    onerror={props.on_error.clone()}
                />
            }
            {match props.load {
                ImageLoad::Loading => html! {
                    <p
                        class="text-center text-sm text-muted"
                        role="status"
                    >
                        {"Loading illustration…"}
                    </p>
                },
                ImageLoad::Failed => html! {
                    <div
                        class={PanelStyle::Surface.class()}
                        role="alert"
                    >
                        <p>{if props.url.is_none() { "The saved illustration was temporary and is no longer available." } else { "The illustration could not be loaded." }}</p>
                        <Button
                            class="min-h-11 rounded-lg bg-brand-action px-4 py-2 text-white"
                            on_click={props.on_regenerate.clone()}
                            data={DataAttributes::default().with("data-regenerate-image", "")}
                        >
                            {"Regenerate image"}
                        </Button>
                    </div>
                },
                ImageLoad::Ready => html! {
                    <div class="flex justify-end">
                        <Button
                            class="rounded-lg px-3 py-2 text-xs text-muted underline-offset-2 hover:underline"
                            on_click={props.on_regenerate.clone()}
                            data={DataAttributes::default().with("data-regenerate-image", "")}
                        >
                            {"Image doesn't match? Regenerate"}
                        </Button>
                    </div>
                },
            }}
        </div>
    }
}
