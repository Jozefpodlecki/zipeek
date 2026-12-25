use zipeek_ui::typography::Typography;
mod catalogue_controls;
mod catalogue_settings;
mod matching;
mod selection;
mod type_exercise;
pub(super) mod widgets;

use yew::prelude::*;

use crate::practice::state::setup_flow::*;

use self::widgets::{ConfigPanel, PanelMarker};
#[cfg(debug_assertions)]
use self::widgets::{ConfigNumericInput, NumberFieldMarker};

use self::{
    catalogue_settings::CatalogueSettings,
    matching::MatchingSettings,
    selection::SelectionSettings,
    type_exercise::TypeSettings,
};

#[derive(Properties, PartialEq)]
pub struct PracticeExerciseSettingsProps {
    pub flow: UseReducerHandle<PracticeSetupFlow>,
}

#[function_component(PracticeExerciseSettings)]
pub(super) fn exercise_settings(props: &PracticeExerciseSettingsProps) -> Html {
    let flow = &props.flow;
    let on_action = {
        let flow = flow.clone();
        Callback::from(move |action| flow.dispatch(action))
    };
    let on_edit = on_action.reform(PracticeSetupAction::EditOptions);
    let catalogue_panel = |code: &'static str, marker| html! {
        <CatalogueSettings
            {code}
            {marker}
            flow={flow.clone()}
        />
    };
    let settings = match flow.navigation.active_tab {
        "build-hanzi" | "word-mosaics" | "fill-blank" | "spot-mistake" | "audio-dictation" | "phrase-builder" | "character-builder" => {
            catalogue_panel(flow.navigation.active_tab, PanelMarker::Standalone)
        },
        "speaking" => catalogue_panel("speaking", PanelMarker::Speaking),
        "test-exercise" if cfg!(debug_assertions) && flow.has_debug_test() => {
            #[cfg(debug_assertions)]
            {
                let value = flow.debug_load_ms;
                let on_duration = on_action.reform(PracticeSetupAction::SetDebugLoadMs);
                html! {
                    <ConfigPanel marker={PanelMarker::Debug}>
                        <p class={Typography::BodyMuted.class()}>
                            {"Debug-only unscored exercise. Runs inside a normal Practice session and advances automatically."}
                        </p>
                        <ConfigNumericInput
                            label="Simulated loading duration (milliseconds)"
                            min={500u32}
                            max={60000u32}
                            step={500u32}
                            value={value}
                            marker={NumberFieldMarker::DebugDuration}
                            on_change={on_duration}
                        />
                        <p class={Typography::Caption.class()}>
                            {"Choose 500 to 60000 milliseconds, then start your Practice session as usual."}
                        </p>
                    </ConfigPanel>
                }
            }
            #[cfg(not(debug_assertions))]
            {
                Html::default()
            }
        },
        "image" => catalogue_panel("image-vocabulary", PanelMarker::Image),
        "multiple-choice" => html! {
            <SelectionSettings
                draft={flow.draft.clone()}
                counts={flow.exercise_options.selection_counts}
                show_pinyin={flow.exercise_options.selection_show_pinyin}
                play_hanzi_audio={flow.exercise_options.selection_play_hanzi_audio}
                autoplay_audio={flow.exercise_options.selection_autoplay_audio}
                on_action={on_action}
            />
        },
        "matching" => html! {
            <MatchingSettings
                draft={flow.draft.clone()}
                family={flow.navigation.active_tab}
                pair_count={flow.exercise_options.matching_pairs}
                show_pinyin={flow.exercise_options.matching_show_pinyin}
                play_hanzi_audio={flow.exercise_options.matching_play_hanzi_audio}
                on_action={on_action}
            />
        },
        "sentence-builder" => catalogue_panel("sentence-builder", PanelMarker::Builder),
        "type" => html! {
            <TypeSettings
                options={flow.exercise_options.type_exercise}
                on_action={on_edit}
            />
        },
        "hunt" => catalogue_panel("character-hunt", PanelMarker::Hunt),
        "story-builder" | "reading-comprehension" | "conversation-practice" | "dialogue-response" => {
            catalogue_panel(flow.navigation.active_tab, PanelMarker::Narrative)
        },
        "translation" => catalogue_panel("sentence-translation", PanelMarker::Translation),
        "sentence-transformation" => catalogue_panel("sentence-transformation", PanelMarker::Transformation),
        "listening" => catalogue_panel("listening-choice", PanelMarker::Listening),
        "write-hanzi" => catalogue_panel("write-hanzi", PanelMarker::Writing),
        _ => html! {
            <ConfigPanel>
                <p class={Typography::BodyMuted.class()}>
                    {"No additional configuration is required for this exercise."}
                </p>
            </ConfigPanel>
        },
    };
    settings
}
