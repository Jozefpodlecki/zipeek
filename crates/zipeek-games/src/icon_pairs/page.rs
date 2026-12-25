use gloo::timers::callback::Timeout;
use yew::prelude::*;

use super::config::ConfigAction;
use super::contracts::*;
use super::coverage::*;
use super::round::*;
use super::session::*;
use super::setup::SetupPanel;
use super::state::*;

#[derive(Properties, PartialEq)]
pub struct IconPairsProps {
    pub catalogue: CatalogueStatus,
    pub on_retry: Callback<MouseEvent>,
    pub on_exit: Callback<()>,
    pub on_audio: Callback<AudioCommand>,
    pub render_recording: Callback<RecordingSnapshot, Html>,
    pub render_confirmation: Callback<LeavePrompt, Html>,
}

#[function_component(IconPairs)]
pub fn icon_pairs(props: &IconPairsProps) -> Html {
    let state = use_reducer_eq(State::default);
    let coverage = use_memo(props.catalogue.clone(), |catalogue| match catalogue {
        CatalogueStatus::Ready(words) => Coverage::new(words),
        _ => Coverage::default(),
    });
    let active_board = match &state.phase {
        Phase::Playing(session) => Some(session.board_identity()),
        _ => None,
    };
    {
        let audio = props.on_audio.clone();
        use_effect_with(active_board, move |_| {
            move || audio.emit(AudioCommand::Stop)
        });
    }
    let mismatch = match &state.phase {
        Phase::Playing(session) | Phase::Confirm(session, _) => match session.round.selection() {
            Selection::Incorrect { revision, .. } => Some((session.board_identity(), revision)),
            _ => None,
        },
        _ => None,
    };
    {
        let state = state.clone();
        use_effect_with(mismatch, move |mismatch| {
            let timer = (*mismatch).map(|(identity, revision)| {
                Timeout::new(450, move || {
                    state.dispatch(Action::ClearIncorrect(identity, revision));
                })
            });
            move || drop(timer)
        });
    }
    let on_config = {
        let state = state.clone();
        Callback::from(move |action: ConfigAction| state.dispatch(Action::Configure(action)))
    };
    let on_start = {
        let state = state.clone();
        let coverage = coverage.clone();
        Callback::from(move |_: MouseEvent| {
            let config = state.config;
            if let Some(pool) = coverage.pool(config.source, config.pairs) {
                state.dispatch(Action::Start { config, pool });
            }
        })
    };
    let on_setup = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(Action::Setup))
    };
    let recording = props.render_recording.emit(state.recording());
    let content = match &state.phase {
        Phase::Setup(error) => html! {
            <div class="flex min-h-0 flex-1 overflow-y-auto p-3 sm:p-4">
                <SetupPanel
                    config={state.config}
                    catalogue={props.catalogue.clone()}
                    coverage={(*coverage).clone()}
                    generation_failed={error.is_some()}
                    {on_config}
                    {on_start}
                    on_exit={props.on_exit.reform(|_: MouseEvent| ())}
                    on_retry={props.on_retry.clone()}
                />
            </div>
        },
        Phase::Playing(session) | Phase::Confirm(session, _) => {
            let identity = session.board_identity();
            let on_choose = {
                let state = state.clone();
                let audio = props.on_audio.clone();
                Callback::from(move |tile: Tile| {
                    if let Phase::Playing(session) = &state.phase
                        && session.board_identity() == identity
                        && session.round.words().get(tile.word_index).is_some()
                    {
                        if session.config.audio
                            && !tile.icon
                            && let Some(candidate) = session.round.words().get(tile.word_index)
                        {
                            audio.emit(AudioCommand::Play {
                                hanzi: candidate.association.hanzi.to_owned(),
                                reading: candidate.reading.clone(),
                            });
                        }
                        state.dispatch(Action::Select(identity, tile));
                    }
                })
            };
            let on_next = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| state.dispatch(Action::Next(identity)))
            };
            let on_review = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| state.dispatch(Action::Review(identity)))
            };
            let on_finish = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| state.dispatch(Action::Finish(identity)))
            };
            let on_settings = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| {
                    state.dispatch(Action::RequestLeave(Destination::Setup))
                })
            };
            let on_exit = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| {
                    state.dispatch(Action::RequestLeave(Destination::Exit))
                })
            };
            let confirmation = if let Phase::Confirm(_, destination) = &state.phase {
                let destination = *destination;
                let on_cancel = {
                    let state = state.clone();
                    Callback::from(move |()| state.dispatch(Action::CancelLeave))
                };
                let on_confirm = {
                    let state = state.clone();
                    let exit = props.on_exit.clone();
                    Callback::from(move |()| match destination {
                        Destination::Setup => state.dispatch(Action::Setup),
                        Destination::Exit => exit.emit(()),
                    })
                };
                props.render_confirmation.emit(LeavePrompt {
                    on_cancel,
                    on_confirm,
                })
            } else {
                Html::default()
            };
            html! {
                <>
                    <SessionWorkspace
                        session={session.clone()}
                        disabled={matches!(&state.phase, Phase::Confirm(_, _))}
                        {on_choose}
                        {on_next}
                        {on_review}
                        {on_finish}
                        {on_settings}
                        {on_exit}
                        on_audio={props.on_audio.clone()}
                    />
                    {confirmation}
                </>
            }
        }
        Phase::Finished(session, reason) => {
            let identity = session.board_identity();
            let on_review = {
                let state = state.clone();
                Callback::from(move |_: MouseEvent| state.dispatch(Action::Review(identity)))
            };
            html! {
                <div class="flex min-h-0 flex-1 overflow-y-auto p-3">
                    <SessionSummary
                        totals={session.totals()}
                        reason={*reason}
                        can_review={session.can_review()}
                        {on_review}
                        {on_setup}
                        on_exit={props.on_exit.reform(|_: MouseEvent| ())}
                    />
                </div>
            }
        }
    };
    html! {
        <main
            data-component="icon-pairs-game"
            class="relative flex h-full min-h-0 w-full flex-col overflow-hidden"
        >
            {recording}
            {content}
        </main>
    }
}
