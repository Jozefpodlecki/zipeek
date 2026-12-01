use super::canvas_input::{canvas_pointer_handlers, use_writing_canvas};
use super::commands::use_writing_commands;
use super::lifecycle::use_resize_epoch;
use super::lifecycle::use_writing_assistance;
use super::standalone::standalone_header;
use super::standalone::target_summary;
use super::stroke_loading::load;

use wasm_bindgen_futures::spawn_local;

use crate::{
    components::hanzi_stroke_reference::HanziStrokeReference,
    hooks::{use_app_environment, use_appearance, use_theme},
    models::{StrokeAssistance, WriteHanziOptions, WritingGuidance},
};
use yew::prelude::*;

use std::{cell::Cell, rc::Rc};

use super::board::WritingBoard;
use super::controller::{WritingAction, WritingState};
use super::controls::WritingControls;
use super::standalone::{HanziTargetPicker, StrokeProgress};
use super::targets::TARGETS;
use super::training_status::HanziTrainingStatus;
use super::view_state::WritingViewState;

#[derive(Properties, PartialEq)]
pub struct HanziWritingProps {
    #[prop_or_default]
    pub selected: Option<(String, String, String)>,
    #[prop_or_default]
    pub on_completed: Option<Callback<()>>,
    #[prop_or_default]
    pub on_completion_change: Option<Callback<bool>>,
    #[prop_or_default]
    pub options: Option<WriteHanziOptions>,
}

#[function_component(HanziWriting)]
pub fn hanzi_writing(props: &HanziWritingProps) -> Html {
    let queries = crate::hooks::use_word_query_service();
    let environment = use_app_environment();
    let appearance = use_appearance();
    let theme = use_theme();
    let is_practice = props.options.is_some();
    let practice_options = props.options.unwrap_or(WriteHanziOptions {
        guidance: WritingGuidance::FullGuide,
        animation: true,
        show_pinyin: true,
        show_meaning: true,
        playable_audio: true,
        assistance: StrokeAssistance::AfterThree,
    });
    let canvas = use_node_ref();
    let state = use_reducer(WritingState::default);
    let retry_epoch = use_state(|| 0u64);
    let resize_epoch = use_resize_epoch(environment.window.clone());
    let (character, pinyin, meaning) = if let Some((character, pinyin, meaning)) = &props.selected {
        (character.as_str(), pinyin.as_str(), meaning.as_str())
    } else {
        TARGETS[state.target]
    };

    {
        let state = state.clone();
        let selected_target = props.selected.is_none().then_some(state.target);
        let target = state.target;
        use_effect_with(
            (character.to_owned(), selected_target, *retry_epoch, queries),
            move |(character, _, _, queries)| {
                let queries = queries.clone();
                let alive = Rc::new(Cell::new(true));
                let pending = alive.clone();
                state.dispatch(WritingAction::Select {
                    target,
                    character: character.clone(),
                });
                state.dispatch(WritingAction::Loading {
                    character: character.clone(),
                });
                let character = character.clone();
                let state = state.clone();
                spawn_local(async move {
                    let result = load(&queries, &character).await;
                    if pending.get() {
                        state.dispatch(WritingAction::Load { character, result });
                    }
                });
                move || alive.set(false)
            },
        );
    }
    use_writing_assistance(state.clone(), practice_options.assistance);
    let completed_character = state.character == character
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
        environment.window.device_pixel_ratio(),
        theme,
        appearance.preset,
    );
    let pointer = canvas_pointer_handlers(canvas.clone(), state.clone(), enabled);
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
    let on_completion_clicked = props
        .on_completed
        .clone()
        .map(|callback| Callback::from(move |_: MouseEvent| callback.emit(())));
    html! {
        <main
            data-component="hanzi-writing-page"
            data-state={view.status}
            data-hanzi-feedback={visible_feedback.map(|feedback| feedback.kind()).unwrap_or("idle")}
            data-hanzi-strokes-assisted={view.assisted_strokes.to_string()}
            data-hanzi-strokes-completed={view.completed_strokes.to_string()}
            class={if props.selected.is_some() {"flex w-full flex-col gap-2"} else {"mx-auto flex w-full max-w-5xl flex-col gap-6 p-4 sm:p-6"}}
        >
            {writing_page_header}
            <div
                class={if props.selected.is_some() {"grid items-start gap-6"} else {"grid items-start gap-6 lg:grid-cols-[minmax(0,1fr)_minmax(240px,300px)]"}}
            >
                <section
                    class="write-hanzi-board rounded-2xl border border-line bg-surface p-3 space-y-2"
                    aria-label="Hanzi drawing board"
                >
                    {empty_character_workspace}
                    <WritingBoard
                        canvas={canvas.clone()}
                        character={character.to_owned()}
                        study={(*study).clone()}
                        {enabled}
                        guidance={if is_practice { practice_options.guidance } else if state.guide { WritingGuidance::FullGuide } else { WritingGuidance::None }}
                        drawing={state.ink.is_drawing()}
                        rejection_count={state.rejection_count}
                        replay_epoch={state.replay_epoch}
                        assist_epoch={state.assist_epoch}
                        assist_index={state.assist_index}
                        pointer_down={pointer.down}
                        pointer_move={pointer.move_pointer}
                        pointer_up={pointer.up}
                        pointer_cancel={pointer.cancel}
                    />
                    <WritingControls
                        replaying={state.replay_epoch.is_some() || state.assist_epoch.is_some()}
                        study={(*study).clone()}
                        drawing={state.ink.is_drawing()}
                        guide={state.guide}
                        show_next={props.selected.is_none()}
                        {on_replay} {on_undo} {on_clear} {on_toggle_guide} {on_next_character}
                        allow_animation={!is_practice || practice_options.animation}
                        allow_guide_toggle={!is_practice}
                    />
                    if props.selected.is_some() {
                        <div class="flex min-h-[6.5rem] flex-col items-center justify-center gap-2" data-hanzi-completion-slot="">
                            if view.complete {
                                if let Some(Ok(current)) = study {
                                    <p data-hanzi-completion-summary="" class="text-center text-sm text-muted">
                                        {format!("{} handwritten, {} assisted strokes, {} mistakes",
                                            current.session.completed() - current.session.assisted_strokes(),
                                            current.session.assisted_strokes(), current.session.mistakes())}
                                    </p>
                                }
                                if let Some(on_completed) = &on_completion_clicked {
                                    <button type="button" data-action="complete-hanzi-exercise"
                                        onclick={on_completed.clone()}
                                        class="min-h-11 rounded-xl bg-brand-action px-6 py-3 font-semibold text-white">
                                        {"Continue"}
                                    </button>
                                }
                            }
                        </div>
                    }
                    if matches!(study, Some(Err(_))) {
                        <button type="button" data-action="retry-hanzi-reference"
                            onclick={on_retry}
                            class="rounded-lg border border-line bg-raised px-4 py-2 text-sm font-semibold">
                            {"Retry loading reference"}
                        </button>
                    }
                    if !is_practice {
                        <StrokeProgress study={(*study).clone()} replaying={state.replay_epoch.is_some() || state.assist_epoch.is_some()} message={view.progress.clone()} />
                    } else {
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
