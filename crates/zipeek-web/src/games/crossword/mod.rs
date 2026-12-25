use crate::games::recording::use_game_recording;
use crate::platform::browser::*;
use crate::platform::storage::use_local_storage;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use crate::shared::request_lifecycle::use_request_scope;
use zipeek_pedagogy::learning::recorded_games::RecordedGameDetails;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::FlowStyle;
use zipeek_ui::typography::Typography;
mod gameplay;
mod pinyin;
mod pinyin_matches;
mod results;
mod rotation;
mod setup;
mod state;
mod storage;
mod workflow;

use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_exercises::{crossword::CrosswordWord, practice_draft::DictionaryFilters};

use crate::app::use_query_params;
use state::{CrosswordAction, CrosswordState};
use workflow::{CrosswordWorkflow, WorkflowAction};

#[function_component(CrosswordPage)]
pub fn crossword_page() -> Html {
    let cap_document = use_browser_document();
    let cap_local_storage = use_local_storage();
    let cap_window = use_browser_window();
    let practice = use_practice_repository();
    let params = use_query_params();
    let initial_session_id = params.get("session_id").cloned();
    let initial_storage = cap_local_storage.clone();
    let session = use_reducer(move || {
        CrosswordState::restore(&initial_storage, initial_session_id.as_deref())
    });
    let workflow = use_reducer(CrosswordWorkflow::default);
    let recording = use_game_recording(
        session.game.is_some(),
        session
            .game
            .as_ref()
            .filter(|game| game.finished())
            .map(|game| RecordedGameDetails::Crosswords {
                words: game
                    .clues()
                    .iter()
                    .map(|clue| clue.answer.clone())
                    .collect(),
                filled_cells: game.completed(),
                total_cells: game.total(),
                mistakes: game.mistakes,
            }),
    );
    let requests = use_request_scope();
    let pending_timer = use_mut_ref(|| None::<Timeout>);
    {
        let pending_timer = pending_timer.clone();
        use_effect_with((), move |_| {
            move || {
                pending_timer.borrow_mut().take();
            }
        });
    }

    {
        let id = session.session_id.clone();
        let window = cap_window.clone();
        use_effect_with(id, move |id| {
            storage::update_url(&window, id);
            || ()
        });
    }
    {
        let game = session.game.clone();
        let id = session.session_id.clone();
        let bands = session.bands.clone();
        let local_storage = cap_local_storage.clone();
        use_effect_with((id, game, bands), move |(id, game, bands)| {
            if let Some(game) = game.as_ref() {
                if !id.is_empty() {
                    storage::save(&local_storage, id, game, bands);
                }
            }
            || ()
        });
    }

    {
        let id = session.session_id.clone();
        let seed = session.game.as_ref().map(|game| game.seed());
        let game = session.game.clone();
        let local_storage = cap_local_storage.clone();
        use_effect_with((id, seed), move |(id, _)| {
            if let Some(game) = game.as_ref() {
                storage::record_rotation(&local_storage, id, game);
            }
            || ()
        });
    }

    let pinyin = pinyin::use_crossword_pinyin(session.clone(), cap_document.clone());

    let on_toggle_band = {
        let workflow = workflow.clone();
        Callback::from(move |band| workflow.dispatch(WorkflowAction::ToggleBand(band)))
    };
    let on_start = {
        let practice = practice.clone();
        let session = session.clone();
        let workflow = workflow.clone();
        let local_storage = cap_local_storage.clone();
        let requests = requests.clone();
        let pending_timer = pending_timer.clone();
        Callback::from(move |_| {
            if workflow.loading {
                return;
            }
            if workflow.bands.is_empty() {
                workflow.dispatch(WorkflowAction::Begin);
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            let mut filters = DictionaryFilters::default();
            filters.hsk = workflow.bands.clone();
            let practice = practice.clone();
            let session = session.clone();
            let workflow = workflow.clone();
            let history = storage::load_rotation(&local_storage);
            workflow.dispatch(WorkflowAction::Begin);
            let pending_timer = pending_timer.clone();
            spawn_local(async move {
                let result = async {
                    let words = practice.crossword_words_for_filters(&filters).await.map_err(|e| e.to_string())?;
                    let vocabulary: Vec<CrosswordWord> = words.into_iter().filter_map(|word| {
                        Some(CrosswordWord {
                            answer: word.simplified,
                            english: word.english?.trim().to_owned(),
                            pinyin: word.pinyin,
                        })
                    }).collect();
                    if vocabulary.len() < 12 {
                        return Err("This selection has too few multi-character words for a crossword. Add more HSK levels.".to_owned());
                    }
                    Ok(vocabulary)
                }.await;
                if !ticket.is_current() {
                    return;
                }
                match result {
                    Ok(vocabulary) => {
                        *pending_timer.borrow_mut() = Some(Timeout::new(20, move || {
                            if !ticket.complete() {
                                return;
                            }
                            session.dispatch(CrosswordAction::Start {
                                vocabulary,
                                bands: filters.hsk.into_iter().collect(),
                                history,
                            });
                            workflow.dispatch(WorkflowAction::Complete);
                        }));
                    }
                    Err(message) => {
                        if ticket.complete() {
                            workflow.dispatch(WorkflowAction::Fail(message));
                        }
                    }
                }
            });
        })
    };
    let on_reset = {
        let session = session.clone();
        let pinyin_input = pinyin.query.clone();
        let workflow = workflow.clone();
        let local_storage = cap_local_storage.clone();
        let requests = requests.clone();
        let pending_timer = pending_timer.clone();
        Callback::from(move |_| {
            if workflow.loading {
                return;
            }
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            let history = storage::load_rotation(&local_storage);
            pinyin_input.set(String::new());
            workflow.dispatch(WorkflowAction::Regenerate);
            let workflow = workflow.clone();
            let session = session.clone();
            *pending_timer.borrow_mut() = Some(Timeout::new(20, move || {
                if !ticket.complete() {
                    return;
                }
                session.dispatch(CrosswordAction::Reset { history });
                workflow.dispatch(WorkflowAction::Complete);
            }));
        })
    };
    let on_place = {
        let session = session.clone();
        Callback::from(move |(row, col, tile)| {
            session.dispatch(CrosswordAction::Place { row, col, tile })
        })
    };
    let on_select = {
        let session = session.clone();
        Callback::from(move |index| session.dispatch(CrosswordAction::SelectTile(index)))
    };
    let on_activate = {
        let session = session.clone();
        Callback::from(move |number| session.dispatch(CrosswordAction::ActivateClue(number)))
    };
    let on_close_pinyin = {
        let query = pinyin.query.clone();
        Callback::from(move |_| query.set(String::new()))
    };
    let highlighted = session.active_clue;
    let game = session.game.clone();
    let finished = game.as_ref().is_some_and(|game| game.finished());

    let crossword_game_content = {
        if let Some(game) = game.as_ref() {
            let crossword_in_progress_content = {
                if !finished {
                    html! {
                        <div
                            class={FlowStyle::ActionRow.class()}
                        >
                            <Button
                                disabled={workflow.loading}
                                class="rounded-lg bg-brand-action px-3 py-2 font-semibold text-white hover:bg-brand-hover disabled:opacity-50"
                                on_click={on_reset.clone()}
                                data={DataAttributes::default().with("data-testid", "crossword-new-game")}
                            >
                                <>{if workflow.loading { "Generating…" } else { "New game" }}</>
                            </Button>
                        </div>
                    }
                } else {
                    Html::default()
                }
            };
            html! {
                <div
                    class="flex flex-wrap items-center gap-4 text-sm"
                >
                    <span
                        class="inline-flex items-center gap-1.5"
                    >
                        <span
                            aria-hidden="true"
                        >
                            <Icon
                                data={IconData::LUCIDE_STAR}
                                width="16"
                                height="16"
                            />
                        </span>
                        <span
                            class="sr-only"
                        >
                            {"Score: "}
                        </span>
                        <strong
                            data-testid="crossword-score"
                        >
                            {game.score}
                        </strong>
                    </span>
                    <span>
                        {format!("{} / {}", game.completed(), game.total())}
                    </span>
                    <span
                        class="text-muted"
                    >
                        {format!("{} missed", game.mistakes)}
                    </span>
                    {crossword_in_progress_content}
                </div>
            }
        } else {
            Html::default()
        }
    };
    let crossword_result_or_gameplay = {
        if let Some(game) = game {
            if finished {
                html! {
                    <results::CrosswordResults
                        game={game}
                        bands={session.bands.clone()}
                        on_reset={on_reset.clone()}
                    />
                }
            } else {
                html! {
                    <gameplay::CrosswordGameplay
                        game={game}
                        active_clue={highlighted}
                        selected_tile={session.selected_tile}
                        last_crossing={session.last_crossing}
                        rejected_tile={session.rejected_tile}
                        rejection_sequence={session.rejection_sequence}
                        loading={workflow.loading}
                        on_place={on_place}
                        on_activate={on_activate}
                        on_select={on_select.clone()}
                    >
                        <pinyin::PinyinPopover
                            query={(*pinyin.query).clone()}
                            input_ref={pinyin.input_ref.clone()}
                            on_input={pinyin.on_input.clone()}
                            on_key={pinyin.on_key.clone()}
                            matches={pinyin.matches.clone()}
                            on_select={on_select}
                            on_close={on_close_pinyin}
                        />
                    </gameplay::CrosswordGameplay>
                }
            }
        } else {
            html! {
                <setup::CrosswordSetup
                    selected_bands={workflow.bands.clone()}
                    loading={workflow.loading}
                    error={workflow.error.clone()}
                    notice={session.notice}
                    on_toggle_band={on_toggle_band}
                    on_start={on_start}
                />
            }
        }
    };

    html! {
        <section
            data-component="hanzi-crosswords"
            data-state={if session.game.is_some() { "playing" } else if workflow.loading { "loading" } else { "setup" }}
            class="mx-auto flex w-full flex-col rounded-2xl border border-line bg-surface p-3 lg:fixed lg:inset-0 lg:z-20 lg:box-border lg:!m-0 lg:!h-dvh lg:!w-screen lg:!max-w-none lg:overflow-hidden lg:p-4"
        >
            {recording}
            <header
                class="flex shrink-0 flex-wrap items-center justify-between gap-3 border-b border-line pb-3"
            >
                <div
                    class="flex items-center gap-3"
                >
                    <a
                        href="#/games"
                        aria-label="Back to all games"
                        class="rounded-lg border border-line p-2 text-muted hover:text-ink"
                    >
                        <Icon
                            data={IconData::LUCIDE_ARROW_LEFT}
                            width="20"
                            height="20"
                        />
                    </a>
                    <div>
                        <h1
                            class="text-xl font-bold"
                        >
                            {"Hanzi Crosswords"}
                        </h1>
                        <p
                            class={Typography::Caption.class()}
                        >
                            {"Complete intersecting Chinese words"}
                        </p>
                    </div>
                </div>
                {crossword_game_content}
            </header>
            {crossword_result_or_gameplay}
            <p
                role="status"
                aria-live="polite"
                class="sr-only"
            >
                {session.notice.unwrap_or("")}
            </p>
        </section>
    }
}
