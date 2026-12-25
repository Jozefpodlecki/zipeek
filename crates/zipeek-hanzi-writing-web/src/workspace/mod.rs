mod evidence;
mod reference_request;

use self::evidence::completed_evidence;
use self::reference_request::use_reference_request;
use crate::*;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_application::practice::*;
use zipeek_application::preferences::HanziAnimationSpeed;
use zipeek_pedagogy::learning::assessment::AssessmentEvidence;
use zipeek_pedagogy::writing::WritingCharacterPolicy;
use zipeek_plugin_web::contexts::appearance::*;
use zipeek_plugin_web::contexts::browser::use_browser_window;
use zipeek_plugin_web::contexts::hanzi::use_hanzi_repository;
use zipeek_plugin_web::contexts::preferences::use_preferences_store;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

#[derive(Properties, PartialEq)]
pub struct HanziWritingProps {
    pub character: String,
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
    let cap_preferences = use_preferences_store();
    let cap_window = use_browser_window();
    let appearance = use_appearance();
    let theme = use_theme();
    let is_practice = props.options.is_some();
    let practice_options = props.options.unwrap_or(WriteHanziOptions {
        character_policy: WritingCharacterPolicy::IncludeAll,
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
    let state = use_reducer(move || WritingState::new(is_practice, 1));
    let retry_epoch = use_state(|| 0u64);
    let capture = use_memo((), |_| CanvasCapture::default());
    let capture = (*capture).clone();
    let dispatch = {
        let state = state.clone();
        Callback::from(move |action| state.dispatch(action))
    };
    let resize_epoch = use_canvas_resize(
        cap_window.clone(),
        canvas.clone(),
        dispatch.clone(),
        capture.clone(),
    );
    let character = props.character.as_str();

    use_reference_request(
        state.clone(),
        queries,
        character.to_owned(),
        *retry_epoch,
        practice_options.mode,
        practice_options.prefill,
        props.seed,
    );
    let animation_speed: HanziAnimationSpeed = cap_preferences.read().hanzi_animation_speed;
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
        (theme, appearance.preset),
    );
    let pointer = capture.handlers(canvas.clone(), dispatch, enabled);
    let commands = use_writing_commands(state.clone());
    let on_replay = commands.replay;
    let on_undo = commands.undo;
    let on_clear = commands.clear;
    let on_toggle_guide = commands.toggle_guide;
    let on_completion_clicked = {
        let callback = props.on_completed.clone();
        let evidence = if view.complete {
            study
                .as_ref()
                .and_then(|result| result.as_ref().ok())
                .and_then(|study| {
                    character.chars().next().and_then(|character| {
                        completed_evidence(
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
        <section
            aria-label="Hanzi writing"
            data-component="hanzi-writing-page"
            data-state={view.status}
            data-hanzi-feedback={visible_feedback.map(|feedback| feedback.kind()).unwrap_or("idle")}
            data-hanzi-strokes-total={study.as_ref().and_then(|result| result.as_ref().ok()).map_or(0, |study| study.session.total()).to_string()}
            data-hanzi-strokes-prefilled={study.as_ref().and_then(|result| result.as_ref().ok()).map_or(0, |study| study.session.prefilled()).to_string()}
            data-hanzi-strokes-assisted={view.assisted_strokes.to_string()}
            data-hanzi-strokes-completed={view.completed_strokes.to_string()}
            class="flex w-full min-w-0 flex-col gap-2"
        >
            <div
                class="grid items-start gap-6"
            >
                <section
                    class={if is_practice { "write-hanzi-board min-w-0 space-y-2" } else { "write-hanzi-board min-w-0 rounded-2xl border border-line bg-surface p-2 sm:p-3 flex flex-col gap-2" }}
                    aria-label="Hanzi drawing board"
                >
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
                            {on_replay}
                            {on_undo}
                            {on_clear}
                            {on_toggle_guide}
                            allow_animation={!is_practice || practice_options.animation}
                            allow_guide_toggle={!is_practice}
                        />
                        if props.on_completed.is_some() {
                            <div
                                class={if is_practice { "flex size-11 shrink-0 items-center justify-end" } else { "flex items-center justify-center" }}
                                data-hanzi-completion-slot=""
                            >
                                if view.complete {
                                    if let Some(on_completed) = &on_completion_clicked {
                                        <IconButton
                                            on_click={on_completed.clone()}
                                            label="Continue"
                                            title="Continue"
                                            class="inline-flex size-11 shrink-0 items-center justify-center rounded-lg bg-brand-action text-white"
                                            data={DataAttributes::default().with("data-action", "complete-hanzi-exercise")}
                                            icon={IconData::LUCIDE_ARROW_RIGHT}
                                            width="20"
                                            height="20"
                                        />
                                    }
                                }
                            </div>
                        }
                    </div>
                    if matches!(study, Some(Err(_))) {
                        <Button
                            on_click={on_retry}
                            class="rounded-lg border border-line bg-raised px-4 py-2 text-sm font-semibold"
                            data={DataAttributes::default().with("data-action", "retry-hanzi-reference")}
                        >
                            {"Retry loading reference"}
                        </Button>
                    }
                    if !is_practice {
                        <StrokeProgress study={(*study).clone()} />
                    }
                    if is_practice {
                        <HanziTrainingStatus
                            study={(*study).clone()}
                            feedback={visible_feedback}
                        />
                    }
                </section>
            </div>
        </section>
    }
}
