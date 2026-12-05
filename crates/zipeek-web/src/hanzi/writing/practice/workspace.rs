use super::canvas_input::{ActivePointer, canvas_pointer_handlers, use_writing_canvas};
use super::canvas_resize::use_canvas_resize;
use super::commands::use_writing_commands;
use super::lifecycle::use_writing_assistance;
use super::reference_request::use_reference_request;
use super::standalone::standalone_header;
use super::standalone::target_summary;
use crate::hanzi::use_hanzi_repository;
use crate::platform::browser::use_browser_window;
use crate::settings::use_preferences_service;

use crate::appearance::use_appearance;
use crate::appearance::use_theme;
use crate::hanzi::stroke_reference::HanziStrokeReference;
use crate::practice::StrokeAssistance;
use crate::practice::WriteHanziOptions;
use crate::practice::WritingGuidance;
use crate::settings::HanziAnimationSpeed;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_pedagogy::learning::assessment::AssessmentEvidence;

use super::board::WritingBoard;
use super::controller::WritingState;
use super::controls::WritingControls;
use super::standalone::HanziTargetPicker;
use super::stroke_progress::StrokeProgress;
use super::targets::TARGETS;
use super::training_status::HanziTrainingStatus;
use super::view_state::WritingViewState;

#[derive(Properties, PartialEq)]
pub struct HanziWritingProps {
    #[prop_or_default]
    pub selected: Option<(String, String, String)>,
    #[prop_or_default]
    pub on_completed: Option<Callback<AssessmentEvidence>>,
    #[prop_or_default]
    pub on_completion_change: Option<Callback<bool>>,
    #[prop_or_default]
    pub options: Option<WriteHanziOptions>,
    #[prop_or_default]
    pub seed: u64,
}

#[function_component(HanziWriting)]
pub fn hanzi_writing(props: &HanziWritingProps) -> Html {
    let queries = use_hanzi_repository();
    let cap_preferences = use_preferences_service();
    let cap_window = use_browser_window();
    let appearance = use_appearance();
    let theme = use_theme();
    let is_practice = props.options.is_some();
    let practice_options = props.options.unwrap_or(WriteHanziOptions {
        character_policy: zipeek_pedagogy::writing::WritingCharacterPolicy::IncludeAll,
        mode: Default::default(),
        prefill: Default::default(),
        guidance: WritingGuidance::FullGuide,
        animation: true,
        show_pinyin: true,
        show_meaning: true,
        playable_audio: true,
        assistance: StrokeAssistance::AfterThree,
    });
    let canvas = use_node_ref();
    let state = use_reducer(move || WritingState::hosted(is_practice));
    let retry_epoch = use_state(|| 0u64);
    let capture = use_mut_ref(|| None::<ActivePointer>);
    let resize_epoch = use_canvas_resize(
        cap_window.clone(),
        canvas.clone(),
        state.clone(),
        capture.clone(),
    );
    let (character, pinyin, meaning) = if let Some((character, pinyin, meaning)) = &props.selected {
        (character.as_str(), pinyin.as_str(), meaning.as_str())
    } else {
        TARGETS[state.target]
    };

    use_reference_request(
        state.clone(),
        queries,
        character.to_owned(),
        props.selected.is_none().then_some(state.target),
        *retry_epoch,
        practice_options.mode,
        practice_options.prefill,
        props.seed,
    );
    let animation_speed: HanziAnimationSpeed = cap_preferences.hanzi_animation_speed();
    use_writing_assistance(state.clone(), practice_options.assistance, animation_speed);
    let completed_character = state.animation.is_idle()
        && state.character == character
        && matches!(&state.study, Some(Ok(study)) if study.session.is_complete());
    {
        let completion_change = props.on_completion_change.clone();
        use_effect_with(
            (character.to_owned(), completed_character),
            move |(_, complete)| {
                if let Some(callback) = &completion_change {
                    callback.emit(*complete);
                }
            },
        );
    }
    let on_retry = {
        let retry_epoch = retry_epoch.clone();
        Callback::from(move |_: MouseEvent| retry_epoch.set((*retry_epoch).wrapping_add(1)))
    };

    let view = WritingViewState::derive(&state, character);
    let study = &view.study;
    let visible_feedback = view.feedback;
    let enabled = view.enabled;
    use_writing_canvas(
        canvas.clone(),
        state.ink.clone(),
        resize_epoch,
        cap_window.device_pixel_ratio(),
        theme,
        appearance.preset,
    );
    let pointer = canvas_pointer_handlers(canvas.clone(), state.clone(), enabled, capture);
    let commands = use_writing_commands(state.clone());
    let on_replay = commands.replay;
    let on_undo = commands.undo;
    let on_clear = commands.clear;
    let on_toggle_guide = commands.toggle_guide;
    let on_next_character = commands.next_character;
    let on_target = commands.select_target;
    let stroke_reference_content = if props.selected.is_none() {
        html! { <HanziStrokeReference character={character.to_owned()} /> }
    } else {
        Html::default()
    };
    let writing_practice_content = if props.selected.is_none() {
        html! { <HanziTargetPicker selected={state.target} on_target={on_target.clone()} /> }
    } else {
        Html::default()
    };
    let writing_page_header = if props.selected.is_none() {
        standalone_header()
    } else {
        Html::default()
    };
    let empty_character_workspace = if props.selected.is_none() {
        target_summary(character, pinyin, meaning)
    } else {
        Html::default()
    };
    let on_completion_clicked = {
        let callback = props.on_completed.clone();
        let evidence = if view.complete {
            study
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .and_then(|study| {
                    character.chars().next().and_then(|character| {
                        super::evidence::completed_evidence(
                            &study.session,
                            character,
                            state.watch_count,
                            practice_options.guidance == WritingGuidance::FullGuide,
                        )
                    })
                })
        } else {
            None
        };
        callback.zip(evidence).map(|(callback, evidence)| {
            Callback::from(move |_: MouseEvent| callback.emit(evidence.clone()))
        })
    };
    html! {
        <main
            data-component="hanzi-writing-page"
            data-state={view.status}
            data-hanzi-feedback={visible_feedback.map(|feedback| feedback.kind()).unwrap_or("idle")}
            data-hanzi-strokes-total={study.as_ref().and_then(|result| result.as_ref().ok()).map_or(0, |study| study.session.total()).to_string()}
            data-hanzi-strokes-prefilled={study.as_ref().and_then(|result| result.as_ref().ok()).map_or(0, |study| study.session.prefilled()).to_string()}
            data-hanzi-strokes-assisted={view.assisted_strokes.to_string()}
            data-hanzi-strokes-completed={view.completed_strokes.to_string()}
            class={if props.selected.is_some() {"flex w-full flex-col gap-2"} else {"mx-auto flex w-full max-w-5xl flex-col gap-6 p-4 sm:p-6"}}
        >
            {writing_page_header}
            <div
                class={if props.selected.is_some() {"grid items-start gap-6"} else {"grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(240px,300px)]"}}
            >
                <section
                    class={if is_practice { "write-hanzi-board min-w-0 space-y-2" } else { "write-hanzi-board rounded-2xl border border-line bg-surface p-3 space-y-2" }}
                    aria-label="Hanzi drawing board"
                >
                    {empty_character_workspace}
                    <WritingBoard
                        canvas={canvas.clone()}
                        compact={is_practice}
                        character={character.to_owned()}
                        study={(*study).clone()}
                        {enabled}
                        guidance={if is_practice { practice_options.guidance } else if state.guide { WritingGuidance::FullGuide } else { WritingGuidance::None }}
                        drawing={state.ink.is_drawing()}
                        rejection_count={state.rejection_count}
                        animation={state.animation.clone()}
                        animation_speed={animation_speed}
                        pointer_down={pointer.down}
                        pointer_move={pointer.move_pointer}
                        pointer_up={pointer.up}
                        pointer_cancel={pointer.cancel}
                    />
                    <div class={if is_practice { "practice-writing-board-size mx-auto flex items-center gap-1" } else { "space-y-2" }}>
                        <WritingControls
                            lock_completed={is_practice && study.as_ref().is_some_and(|result| result.as_ref().is_ok_and(|study| study.session.is_complete()))}
                            compact={is_practice}
                            replaying={!state.animation.is_idle()}
                            study={(*study).clone()}
                            drawing={state.ink.is_drawing()}
                            guide={state.guide}
                            show_next={props.selected.is_none()}
                            {on_replay} {on_undo} {on_clear} {on_toggle_guide} {on_next_character}
                            allow_animation={!is_practice || practice_options.animation}
                            allow_guide_toggle={!is_practice}
                        />
                        if props.selected.is_some() && props.on_completed.is_some() {
                            <div class={if is_practice { "flex size-11 shrink-0 items-center justify-end" } else { "flex items-center justify-center" }} data-hanzi-completion-slot="">
                                if view.complete {
                                    if let Some(on_completed) = &on_completion_clicked {
                                        <button type="button" data-action="complete-hanzi-exercise"
                                            onclick={on_completed.clone()}
                                            aria-label="Continue" title="Continue"
                                            class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white">
                                            <Icon data={IconData::LUCIDE_ARROW_RIGHT} width="20" height="20" />
                                        </button>
                                    }
                                }
                            </div>
                        }
                    </div>
                    if matches!(study, Some(Err(_))) {
                        <button type="button" data-action="retry-hanzi-reference"
                            onclick={on_retry}
                            class="rounded-lg border border-line bg-raised px-4 py-2 text-sm font-semibold">
                            {"Retry loading reference"}
                        </button>
                    }
                    if !is_practice {
                        <StrokeProgress study={(*study).clone()} replay_epoch={state.animation.replay().map(|(epoch, _, _)| epoch)} speed={animation_speed} />
                    }
                    if is_practice {
                        <HanziTrainingStatus
                            study={(*study).clone()}
                            feedback={visible_feedback}
                        />
                    }
                </section>
                {stroke_reference_content}
                {writing_practice_content}
            </div>
        </main>
    }
}
