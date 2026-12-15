use zipeek_application::practice::ExerciseOptionEdit;
use zipeek_ui::typography::Typography;
mod additional;
mod answer;
mod hunt;
mod image;
mod listening;
mod matching;
mod narrative;
mod phrase;
mod presets;
mod selection;
mod transformation;
mod translation;
mod type_exercise;
pub(super) mod widgets;
mod writing;

use yew::prelude::*;

use crate::practice::state::setup_flow::{PracticeSetupAction, PracticeSetupFlow};

#[cfg(debug_assertions)]
use self::widgets::{ConfigNumericInput, NumberFieldMarker};
use self::widgets::{ConfigPanel, ConfigSwitch, PanelMarker, SwitchMarker};
use self::presets::CataloguePresets;

use self::{
    additional::{AuthoredSettings, BuildSettings, MosaicSettings},
    answer::AnswerSettings,
    hunt::HuntSettings,
    image::ImageSettings,
    listening::ListeningSettings,
    matching::MatchingSettings,
    narrative::NarrativeSettingsPanel,
    phrase::PhraseSettings,
    selection::SelectionSettings,
    transformation::TransformationSettings,
    translation::TranslationSettings,
    type_exercise::TypeSettings,
    writing::WritingSettings,
};

#[derive(Properties, PartialEq)]
pub struct PracticeExerciseSettingsProps {
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(PracticeExerciseSettings)]
pub(super) fn exercise_settings(props: &PracticeExerciseSettingsProps) -> Html {
    let flow = &props.flow;
    let description = match flow.navigation.active_tab {
        "build-hanzi" if flow.draft.has_exercise("build-hanzi") => Some((
            "Build Hanzi",
            "Assemble character components in their correct positions. Uses eligible words with database-backed decompositions from your selected vocabulary.",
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
    let on_edit = on_action.reform(PracticeSetupAction::EditOptions);
    let settings = match flow.navigation.active_tab {
        "build-hanzi" => html! { <BuildSettings options={flow.exercise_options.build_hanzi} on_action={on_edit}/> },
        "word-mosaics" => html! { <MosaicSettings options={flow.exercise_options.mosaic} on_action={on_edit}/> },
        "fill-blank" | "spot-mistake" | "audio-dictation" | "speaking" => html! { <AuthoredSettings exercise={flow.navigation.active_tab} options={flow.exercise_options.authored} on_action={on_edit}/> },
        "test-exercise" if cfg!(debug_assertions) && flow.has_debug_test() => {
            #[cfg(debug_assertions)]
            {
                let value = flow.debug_load_ms;
                let on_duration = on_action.reform(PracticeSetupAction::SetDebugLoadMs);
                html! {
                    <ConfigPanel marker={PanelMarker::Debug}>
                        <p class={Typography::BodyMuted.class()}>{"Debug-only unscored exercise. Runs inside a normal Practice session and advances automatically."}</p>
                        <ConfigNumericInput label="Simulated loading duration (milliseconds)" min={500u32} max={60000u32} step={500u32}
                            value={value} marker={NumberFieldMarker::DebugDuration} on_change={on_duration} />
                        <p class={Typography::Caption.class()}>{"Choose 500 to 60000 milliseconds, then start your Practice session as usual."}</p>
                    </ConfigPanel>
                }
            }
            #[cfg(not(debug_assertions))]
            {
                Html::default()
            }
        },
        "image" if flow.draft.has_exercise("image-vocabulary") => html! {
            <ImageSettings options={flow.exercise_options.image_vocabulary} on_action={on_edit} />
        },
        "multiple-choice" => html! {
            <SelectionSettings draft={flow.draft.clone()} counts={flow.exercise_options.selection_counts} on_action={on_action} />
        },
        "matching" => html! {
            <MatchingSettings draft={flow.draft.clone()} family={flow.navigation.active_tab}
                pair_count={flow.exercise_options.matching_pairs}
                show_pinyin={flow.exercise_options.matching_show_pinyin}
                play_hanzi_audio={flow.exercise_options.matching_play_hanzi_audio}
                on_action={on_action} />
        },
        "phrase-builder" if flow.draft.has_exercise("phrase-builder") => html! {
            <PhraseSettings options={flow.exercise_options.phrase_builder} on_action={on_edit} />
        },
        "sentence-builder" if flow.draft.has_exercise("sentence-builder") => {
            let options = flow.exercise_options.sentence_builder;
            let on_auto = on_edit.reform(ExerciseOptionEdit::SetSentenceBuilderAutoCheck);
            let on_retry = on_edit.reform(ExerciseOptionEdit::SetSentenceBuilderRetry);
            let on_slots = on_edit.reform(ExerciseOptionEdit::SetSentenceBuilderShowSlots);
            html! {
                <ConfigPanel marker={PanelMarker::Builder}>
                    <ConfigSwitch label="Show answer slots" checked={options.show_slots} on_change={on_slots} />
                    <ConfigSwitch label="Check automatically when the sentence is complete" marker={SwitchMarker::AutoCheck} checked={options.automatic_check} on_change={on_auto} />
                    <ConfigSwitch label="Allow retry after an incorrect arrangement" marker={SwitchMarker::Retry} checked={options.retry_incorrect} on_change={on_retry} />
                    <ConfigSwitch label="Play tile audio when added" marker={SwitchMarker::BuilderTileAudio} description="Pronounce a word or phrase after it is placed in the answer." checked={options.play_tile_audio} on_change={on_edit.reform(ExerciseOptionEdit::SetSentenceBuilderTileAudio)} />
                    <ConfigSwitch label="Show sentence audio in feedback" marker={SwitchMarker::BuilderSentenceAudio} description="Listen to the correct sentence after checking, without revealing the answer beforehand." checked={options.play_sentence_audio} on_change={on_edit.reform(ExerciseOptionEdit::SetSentenceBuilderSentenceAudio)} />
                </ConfigPanel>
            }
        },
        "type" => html! {
            <TypeSettings options={flow.exercise_options.type_exercise} on_action={on_edit} />
        },
        "character-builder" => {
            flow.exercise_options.for_exercise(flow.navigation.active_tab)
                .map(|options| html! { <AnswerSettings options={options} on_action={on_edit} /> })
                .unwrap_or_default()
        }
        "hunt" if flow.draft.has_exercise("character-hunt") => html! {
            <HuntSettings selected={flow.draft.hunt_difficulty} on_action={on_action} />
        },
        "story-builder" | "reading-comprehension" | "conversation-practice" | "dialogue-response"
            if flow.draft.has_exercise(flow.navigation.active_tab) => html! {
            <NarrativeSettingsPanel
                exercise_id={flow.navigation.active_tab}
                settings={flow.exercise_options.narrative}
                on_action={on_edit}
            />
        },
        "translation" if flow.draft.has_exercise("sentence-translation") => html! {
            <TranslationSettings
                direction={flow.draft.translation.direction}
                show_pinyin={flow.exercise_options.translation_show_pinyin}
                show_slots={flow.exercise_options.translation_show_slots}
                highlight_boundary_words={flow.exercise_options.translation_highlight_boundary_words}
                play_source_audio={flow.exercise_options.translation_play_source_audio}
                on_action={on_action}
            />
        },
        "sentence-transformation" if flow.draft.has_exercise("sentence-transformation") => html! {
            <TransformationSettings options={flow.exercise_options.sentence_transformation} on_action={on_edit} />
        },
        "listening" if flow.draft.has_exercise("listening-choice") => html! {
            <ListeningSettings options={flow.exercise_options.listening_choice} on_action={on_edit} />
        },
        "write-hanzi" if flow.draft.has_exercise("write-hanzi") => html! {
            <WritingSettings options={flow.exercise_options.write_hanzi} on_action={on_edit} />
        },
        _ => description.map(|(_title, detail)| html! {
            <ConfigPanel marker={PanelMarker::Standalone}>
                <p class="mt-2 text-sm text-muted">{detail}</p>
            </ConfigPanel>
        }).unwrap_or_else(|| html! { <ConfigPanel><p class={Typography::BodyMuted.class()}>{"No additional configuration is required for this exercise."}</p></ConfigPanel> }),
    };
    html! {
        <div class="space-y-3">
            <CataloguePresets key={flow.navigation.active_tab} flow={flow.clone()} />
            {settings}
        </div>
    }
}
