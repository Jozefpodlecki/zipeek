use crate::shared::ui::ConfirmationIntent;
use crate::games::recording::use_game_recording;
use std::{iter::once, rc::Rc};
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::input::*;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::app::*;
use crate::shared::ui::*;
use zipeek_exercises::province_quest::*;

use super::{choices::HanziChoices, data::load_map, map::*, prompt::ProvincePrompt, review::ProvinceReview, setup::ProvinceSetup, state::ProvinceQuestState};

#[derive(Clone, Copy, PartialEq, Eq)]
enum AbandonDestination {
    Gallery,
    Setup,
}

#[function_component(ProvinceQuestPage)]
pub fn province_quest_page() -> Html {
    let state = use_reducer(ProvinceQuestState::default);
    let mounted = use_mut_ref(|| true);
    let navigator = use_required_navigator();
    let abandon = use_state(|| None::<AbandonDestination>);
    let on_abandon = {
        let abandon = abandon.clone();
        Callback::from(move |_: MouseEvent| abandon.set(Some(AbandonDestination::Gallery)))
    };
    let on_settings = {
        let abandon = abandon.clone();
        Callback::from(move |_: MouseEvent| abandon.set(Some(AbandonDestination::Setup)))
    };
    let cancel_abandon = {
        let abandon = abandon.clone();
        Callback::from(move |()| abandon.set(None))
    };
    let confirm_abandon = {
        let abandon = abandon.clone();
        let state = state.clone();
        Callback::from(move |()| {
            match *abandon {
                Some(AbandonDestination::Gallery) => navigator.push(&Route::Games),
                Some(AbandonDestination::Setup) => state.dispatch(ProvinceQuestAction::BackToSetup),
                None => {}
            }
            abandon.set(None);
        })
    };
    let on_rounds = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(ProvinceQuestAction::SetRounds(value)))
    };
    let on_mistakes = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(ProvinceQuestAction::SetMistakes(value)))
    };
    let on_finish = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(ProvinceQuestAction::Session(Action::Finish))
        })
    };
    {
        let mounted = mounted.clone();
        use_effect_with((), move |_| move || *mounted.borrow_mut() = false);
    }
    let on_difficulty = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(ProvinceQuestAction::SetDifficulty(value)))
    };
    let on_support = {
        let state = state.clone();
        Callback::from(move |value| state.dispatch(ProvinceQuestAction::SetSupport(value)))
    };
    let on_start = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(ProvinceQuestAction::Start))
    };
    {
        let state = state.clone();
        let mounted = mounted.clone();
        let preparation = match &state.phase {
            GamePhase::Loading { request } => Some((*request, state.config)),
            _ => None,
        };
        use_effect_with(preparation, move |preparation| {
            if let Some((request, config)) = *preparation {
                spawn_local(async move {
                    let result = async {
                        let loaded = load_map(config.difficulty == Difficulty::Hard)
                            .await
                            .map_err(GameError::Map)?;
                        let mut seed = [0u8; 8];
                        getrandom::fill(&mut seed).map_err(|failure| {
                            GameError::Seed(format!("Random seed unavailable: {failure}"))
                        })?;
                        let session = config.prepare(&loaded, u64::from_le_bytes(seed)).map_err(
                            |failure| {
                                GameError::Deck(format!("No usable map questions: {failure:?}"))
                            },
                        )?;
                        Ok::<_, GameError>((Rc::new(loaded), session))
                    }
                    .await;
                    if !*mounted.borrow() {
                        return;
                    }
                    match result {
                        Ok((dataset, session)) => state.dispatch(ProvinceQuestAction::Loaded {
                            request,
                            dataset,
                            session,
                        }),
                        Err(error) => {
                            state.dispatch(ProvinceQuestAction::LoadFailed { request, error })
                        }
                    }
                });
            }
        });
    }
    let on_setup = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(ProvinceQuestAction::BackToSetup))
    };
    let on_answer = {
        let state = state.clone();
        Callback::from(move |id| {
            state.dispatch(ProvinceQuestAction::Session(Action::SelectMap(id)))
        })
    };
    let on_hanzi = {
        let state = state.clone();
        Callback::from(move |id| {
            state.dispatch(ProvinceQuestAction::Session(Action::SelectHanzi(id)))
        })
    };
    let on_reveal = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            state.dispatch(ProvinceQuestAction::Session(Action::RevealHint))
        })
    };
    let on_continue = {
        let state = state.clone();
        Callback::from(move |_: MouseEvent| state.dispatch(ProvinceQuestAction::Continue))
    };
    let on_pick_parent = {
        let state = state.clone();
        Callback::from(move |id: String| {
            state.dispatch(ProvinceQuestAction::SetActiveProvince(Some(id)));
        })
    };
    let on_parent = {
        let state = state.clone();
        Callback::from(move |value: AttrValue| {
            let value = value.to_string();
            state.dispatch(ProvinceQuestAction::SetActiveProvince(
                (!value.is_empty()).then_some(value),
            ));
        })
    };
    let empty_session = Session::new(state.config, 0, Vec::new());
    let (map, game) = match &state.phase {
        GamePhase::Playing { dataset, session } => (Some(dataset), session),
        _ => (None, &empty_session),
    };
    let playing = matches!(&state.phase, GamePhase::Playing { .. });
    let recording = use_game_recording(
        playing,
        (playing && game.round > 0 && matches!(game.phase, Phase::Complete(_))).then(|| {
            RecordedGameDetails::ProvinceQuest {
                region_ids: game
                    .questions
                    .iter()
                    .take(game.round)
                    .map(|question| question.region_id.clone())
                    .collect(),
                correct: game.round.saturating_sub(game.mistakes),
                answered: game.round,
            }
        }),
    );
    let loading = matches!(&state.phase, GamePhase::Loading { .. });
    let error = match &state.phase {
        GamePhase::Failed(error) => Some(error.to_string()),
        _ => None,
    };
    let question = game.current();
    let current_region = map.and_then(|dataset| {
        question.and_then(|question| {
            dataset
                .regions
                .iter()
                .find(|region| region.id == question.region_id)
        })
    });
    let is_review = matches!(&game.phase, Phase::Reviewing { .. });
    let answer_mode = question.map(|question| question.answer_mode);
    let choice_round = answer_mode == Some(AnswerMode::SelectHanzi);
    let selected_id = if let Phase::Reviewing { selected_id, .. } = &game.phase {
        Some(selected_id.clone())
    } else {
        None
    };
    html! {
        <main
            class={if playing && !matches!(&game.phase, Phase::Complete(_)) { "relative h-full min-h-0 w-full overflow-hidden" } else { "mx-auto flex h-full min-h-0 w-full max-w-7xl flex-col gap-2 overflow-y-auto p-3" }}
            data-province-quest=""
        >
            {recording}
            if !playing {
                <ProvinceSetup
                    config={state.config}
                    {on_difficulty}
                    {on_support}
                    {on_rounds}
                    {on_mistakes}
                    {on_start}
                    {error}
                    {loading}
                />
            } else if let Phase::Complete(reason) = &game.phase {
                <section
                    class="m-auto w-full max-w-md space-y-4 rounded-2xl border border-line bg-surface p-6"
                    data-province-results=""
                >
                    <h1 class="text-xl font-bold text-center">{"China Map Challenge complete"}</h1>
                    <p class="text-center text-sm text-muted">{match reason {
                        Termination::RoundLimit => "All locations answered",
                        Termination::MistakeLimit => "Mistake limit exceeded",
                        Termination::Manual => "Finished manually",
                        Termination::DeckUnavailable => "Unable to continue",
                    }}</p>
                    <div
                        class="flex justify-center gap-6"
                        data-province-result-metrics=""
                        data-answered={game.round.to_string()}
                        data-mistakes={game.mistakes.to_string()}
                    >
                        <span
                            class="flex items-center gap-2"
                            title="Locations answered"
                        ><Icon data={IconData::LUCIDE_TARGET} width="22px" height="22px" />{game.round}</span>
                        <span
                            class="flex items-center gap-2"
                            title="Mistakes"
                        ><Icon data={IconData::LUCIDE_X} width="22px" height="22px" class="text-danger" />{game.mistakes}</span>
                        <span
                            class="flex items-center gap-2"
                            title="Assisted answers"
                        ><Icon data={IconData::LUCIDE_EYE} width="22px" height="22px" />{game.assisted_answers}</span>
                    </div>
                    if let Some(error) = &state.continuation_error { <p role="alert" class="text-sm text-danger">{error.to_string()}</p> }
                    <div class="flex justify-center gap-2">
                        <IconButton
                            label="Back to setup"
                            title="Back to setup"
                            class="grid size-11 place-items-center rounded-lg bg-brand-action text-white"
                            on_click={on_setup.clone()}
                            icon={IconData::LUCIDE_SETTINGS}
                            width="20px"
                            height="20px"
                        />
                        <Link<Route> to={Route::Games} classes="grid size-11 place-items-center rounded-lg border border-line"><Icon data={IconData::LUCIDE_LOG_OUT} width="20px" height="20px" /><span class="sr-only">{"Exit"}</span></Link<Route>>
                    </div>
                </section>
            } else if let (Some(dataset),Some(region),Some(question)) = (map,current_region,question) {
                <section
                    class="relative isolate h-full w-full overflow-hidden"
                    data-province-gameplay=""
                >
                    <header class="pointer-events-none absolute inset-x-0 top-0 z-20 flex items-start justify-between gap-2 p-2 sm:p-4">
                        <div class="pointer-events-auto flex flex-wrap items-center gap-3 rounded-xl border border-line bg-surface p-2">
                            <span
                                class="flex items-center gap-1"
                                title="Current location"
                                data-province-round={(game.round + 1).to_string()}
                            ><Icon data={IconData::LUCIDE_TARGET} width="19px" height="19px" />{game.round + 1}{" / "}
                                if let Some(limit) = game.config.rounds.count() { {limit} } else { <Icon data={IconData::LUCIDE_INFINITY} width="17px" height="17px" /> }
                            </span>
                            <span
                                class="flex items-center gap-1"
                                title="Mistakes / allowance"
                            ><Icon data={IconData::LUCIDE_X} width="19px" height="19px" class="text-danger" />{game.mistakes}{" / "}
                                if let Some(limit) = game.config.mistakes.count() { {limit} } else { <Icon data={IconData::LUCIDE_INFINITY} width="17px" height="17px" /> }
                            </span>
                        </div>
                        <div class="pointer-events-auto flex items-center gap-2 rounded-xl border border-line bg-surface p-1">
                            <IconButton
                                label="Game settings"
                                title="Game settings"
                                class="grid size-10 place-items-center rounded-lg border border-line text-ink focus-visible:outline-2 focus-visible:outline-accent"
                                on_click={on_settings}
                                icon={IconData::LUCIDE_SETTINGS}
                                width="19px"
                                height="19px"
                            />
                            <IconButton
                                label="Finish game"
                                title="Finish game"
                                class="grid size-10 place-items-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent"
                                on_click={on_finish}
                                data={DataAttributes::default().with("data-province-finish", "")}
                                icon={IconData::LUCIDE_SQUARE}
                                width="19px"
                                height="19px"
                            />
                            <IconButton
                                label="Exit without results"
                                title="Exit without results"
                                class="grid size-10 place-items-center rounded-lg border border-line focus-visible:outline-2 focus-visible:outline-accent"
                                on_click={on_abandon}
                                icon={IconData::LUCIDE_LOG_OUT}
                                width="19px"
                                height="19px"
                            />
                        </div>
                    </header>
                    <RegionMap
                        map={Rc::clone(dataset)}
                        parent_id={if game.config.difficulty==Difficulty::Hard {
                            if choice_round || is_review { question.parent_id.clone() } else { state.active_province.clone() }
                        } else { None }}
                        parent_picker={game.config.difficulty == Difficulty::Hard && !choice_round && !is_review && state.active_province.is_none()}
                        selected_id={selected_id.clone()}
                        correct_id={if is_review || choice_round {Some(question.region_id.clone())} else {None}}
                        highlighted={choice_round}
                        reveal_names={is_review}
                        on_select={if game.config.difficulty == Difficulty::Hard && !choice_round && !is_review && state.active_province.is_none() { on_pick_parent } else { on_answer }}
                        disabled={is_review || choice_round}
                    />
                    <aside
                        class="absolute bottom-3 left-16 right-3 z-10 max-h-[55%] overflow-y-auto rounded-xl border border-line bg-surface p-2 shadow-lg sm:left-auto sm:w-80 sm:p-3"
                        aria-label="Question"
                        data-province-question-panel=""
                    >
                    <ProvincePrompt
                        region={region.clone()}
                        kind={question.kind}
                        answer_mode={question.answer_mode}
                        support={game.config.support}
                        revealed={game.hint_revealed}
                        reviewing={is_review}
                        on_reveal={on_reveal}
                    />
                    if game.config.difficulty == Difficulty::Hard && !choice_round && !is_review {
                        <label class="block text-sm"><span class="sr-only">{"Zoom to province"}</span>
                            <SelectField
                                style={FieldStyle::RaisedPadded}
                                label="Zoom to province"
                                on_change={on_parent}
                                value={state.active_province.clone().unwrap_or_default()}
                                options={once(SelectOption::new("", "Choose province"))
                                    .chain(eligible_parent_regions(dataset).into_iter().map(|parent| SelectOption::new(&parent.id, &parent.hanzi))).collect::<Vec<_>>()}
                            />
                        </label>
                    }
                    if choice_round {
                        <HanziChoices
                            map={Rc::clone(dataset)}
                            options={question.options.clone()}
                            selected_id={selected_id.clone()}
                            correct_id={if is_review { Some(question.region_id.clone()) } else { None }}
                            disabled={is_review}
                            support={game.config.support}
                            revealed={game.hint_revealed}
                            on_select={on_hanzi}
                        />
                    }
                    if let Phase::Reviewing {correct,..} = &game.phase {
                        <ProvinceReview
                            correct={*correct}
                            region={region.clone()}
                            on_continue={on_continue}
                        />
                    }
                    </aside>
                </section>
            }
            if abandon.is_some() {
                <ConfirmationDialog
                    intent={ConfirmationIntent::Destructive}
                    title="Abandon game?"
                    description="This run will not be recorded. Finish the game instead to keep your results."
                    confirm_label="Abandon game"
                    action_presentation={ConfirmationActionPresentation::Icons}
                    on_cancel={cancel_abandon}
                    on_confirm={confirm_abandon}
                />
            }
        </main>
    }
}
