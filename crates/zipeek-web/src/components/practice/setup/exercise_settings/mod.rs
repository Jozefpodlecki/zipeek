mod answer;
mod hunt;
mod image;
mod listening;
mod matching;
mod narrative;
mod transformation;
mod type_exercise;
mod translation;
mod writing;

use web_sys::HtmlInputElement;
use yew::prelude::*;

use crate::reducers::practice_setup_flow::{PracticeSetupAction, PracticeSetupFlow};

use self::{
    answer::AnswerSettings, hunt::HuntSettings, image::ImageSettings, listening::ListeningSettings,
    matching::MatchingSettings, narrative::NarrativeSettingsPanel,
    transformation::TransformationSettings, translation::TranslationSettings,
    writing::WritingSettings, type_exercise::TypeSettings,
};

#[derive(Properties, PartialEq)]
pub(crate) struct PracticeExerciseSettingsProps {
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(PracticeExerciseSettings)]
pub(crate) fn exercise_settings(props: &PracticeExerciseSettingsProps) -> Html {
    let flow = &props.flow;
    let description = match flow.active_tab {
        "build-hanzi" if flow.draft.has_exercise("build-hanzi") => Some((
            "Build Hanzi",
            "Assemble character components in their correct positions. Uses eligible words with authored decompositions from your selected vocabulary.",
        )),
        "listening" if flow.draft.has_exercise("listening-choice") => Some((
            "Listening practice",
            "Play browser-generated Mandarin and select the matching Hanzi. Requires a saved Word Set with three distinct words.",
        )),
        "spot-mistake" if flow.draft.has_exercise("spot-mistake") => Some((
            "Spot the Mistake",
            "Select the incorrect phrase, then type a replacement. Identification and repair are reviewed separately.",
        )),
        _ => None,
    };
    let on_action = {
        let flow = flow.clone();
        Callback::from(move |action| flow.dispatch(action))
    };
    match flow.active_tab {
        "test-exercise" if cfg!(debug_assertions) && flow.has_debug_test() => {
            #[cfg(debug_assertions)]
            {
                let value = flow.debug_load_ms;
                let change = on_action.clone();
                let on_duration = Callback::from(move |event: Event| {
                    let input: HtmlInputElement = event.target_unchecked_into();
                    if let Ok(duration) = input.value().parse::<u32>() {
                        change.emit(PracticeSetupAction::SetDebugLoadMs(duration));
                    }
                });
                html! {
                    <section role="tabpanel" data-test-exercise-settings="" class="space-y-4 rounded-2xl border border-line bg-surface p-5">
                        <h3 class="text-lg font-semibold text-ink">{"Test Exercise"}</h3>
                        <p class="text-sm text-muted">{"Debug-only unscored exercise. Runs inside a normal Practice session and advances automatically."}</p>
                        <label class="block space-y-2 text-sm font-semibold text-ink" for="test-exercise-duration">
                            <span>{"Simulated loading duration (milliseconds)"}</span>
                            <input id="test-exercise-duration" data-test-exercise-duration="" type="number"
                                min="500" max="60000" step="500" value={value.to_string()}
                                onchange={on_duration}
                                class="block w-full max-w-xs rounded-lg border border-line bg-raised px-3 py-2 text-ink" />
                        </label>
                        <p class="text-xs text-muted">{"Choose 500 to 60000 milliseconds, then start your Practice session as usual."}</p>
                    </section>
                }
            }
            #[cfg(not(debug_assertions))]
            {
                Html::default()
            }
        },
        "image" if flow.draft.has_exercise("image-vocabulary") => html! {
            <ImageSettings options={flow.exercise_options.image_vocabulary} on_action={on_action} />
        },
        "matching" | "multiple-choice" => html! {
            <MatchingSettings draft={flow.draft.clone()} family={flow.active_tab}
                pair_count={flow.exercise_options.matching_pairs}
                show_pinyin={flow.exercise_options.matching_show_pinyin}
                play_hanzi_audio={flow.exercise_options.matching_play_hanzi_audio}
                on_action={on_action} />
        },
        "sentence-builder" if flow.draft.has_exercise("sentence-builder") => {
            let options = flow.exercise_options.sentence_builder;
            let auto_action = on_action.clone();
            let on_auto = Callback::from(move |event: Event| {
                let input: HtmlInputElement = event.target_unchecked_into();
                auto_action.emit(PracticeSetupAction::SetSentenceBuilderAutoCheck(input.checked()));
            });
            let retry_action = on_action.clone();
            let on_retry = Callback::from(move |event: Event| {
                let input: HtmlInputElement = event.target_unchecked_into();
                retry_action.emit(PracticeSetupAction::SetSentenceBuilderRetry(input.checked()));
            });
            html! {
                <section role="tabpanel" data-sentence-builder-settings="" class="space-y-4 rounded-2xl border border-line bg-surface p-5">
                    <label class="flex items-center justify-between gap-4 text-sm text-ink">
                        <span>{"Check automatically when the sentence is complete"}</span>
                        <input type="checkbox" checked={options.automatic_check} onchange={on_auto} class="size-5 accent-brand-action" />
                    </label>
                    <label class="flex items-center justify-between gap-4 text-sm text-ink">
                        <span>{"Allow retry after an incorrect arrangement"}</span>
                        <input type="checkbox" checked={options.retry_incorrect} onchange={on_retry} class="size-5 accent-brand-action" />
                    </label>
                </section>
            }
        },
        "type" => html! {
            <TypeSettings options={flow.exercise_options.type_exercise} on_action={on_action} />
        },
        "character-builder" => {
            flow.exercise_options.for_exercise(flow.active_tab)
                .map(|options| html! { <AnswerSettings options={options} on_action={on_action} /> })
                .unwrap_or_default()
        }
        "hunt" if flow.draft.has_exercise("character-hunt") => html! {
            <HuntSettings selected={flow.draft.hunt_difficulty} on_action={on_action} />
        },
        "story-builder" | "reading-comprehension" | "conversation-practice"
            if flow.draft.has_exercise(flow.active_tab) => html! {
            <NarrativeSettingsPanel exercise_id={flow.active_tab} settings={flow.exercise_options.narrative} on_action={on_action} />
        },
        "translation" if flow.draft.has_exercise("sentence-translation") => html! {
            <TranslationSettings direction={flow.draft.translation.direction} show_pinyin={flow.exercise_options.translation_show_pinyin} highlight_boundary_words={flow.exercise_options.translation_highlight_boundary_words} play_source_audio={flow.exercise_options.translation_play_source_audio} on_action={on_action} />
        },
        "sentence-transformation" if flow.draft.has_exercise("sentence-transformation") => html! {
            <TransformationSettings options={flow.exercise_options.sentence_transformation} on_action={on_action} />
        },
        "listening" if flow.draft.has_exercise("listening-choice") => html! {
            <ListeningSettings options={flow.exercise_options.listening_choice} on_action={on_action} />
        },
        "write-hanzi" if flow.draft.has_exercise("write-hanzi") => html! {
            <WritingSettings options={flow.exercise_options.write_hanzi} on_action={on_action} />
        },
        "speaking" if flow.draft.has_exercise("speaking") => html! {
            <section role="tabpanel" data-speaking-setup="" class="rounded-2xl border border-line bg-surface p-6">
                <h3 class="text-lg font-semibold">{"Pronunciation"}</h3>
                <p class="mt-2 text-sm text-muted">{"Record and replay your voice. Practice only, not scored."}</p>
            </section>
        },
        _ => description.map(|(title, detail)| html! {
            <section role="tabpanel" data-standalone-exercise="" class="rounded-2xl border border-line bg-surface p-6">
                <h3 class="text-lg font-semibold">{title}</h3>
                <p class="mt-2 text-sm text-muted">{detail}</p>
            </section>
        }).unwrap_or_default(),
    }
}
