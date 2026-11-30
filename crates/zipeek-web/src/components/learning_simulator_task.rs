use std::rc::Rc;

use chrono::{DateTime, Utc};
use futures::channel::oneshot;
use gloo::timers::callback::Timeout;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::hooks::{use_app_environment, use_word_query_service};
use crate::services::learning_history;
use crate::services::learning_simulator::{
    AdvanceOptions, CancellationToken, Scenario, ScenarioBuilder, ScenarioConfiguration,
    RecordingAudit, SimulatorCatalogue, persist_event,
};

async fn yield_to_browser() {
    let (sender, receiver) = oneshot::channel();
    let timer = Timeout::new(0, move || {
        let _ = sender.send(());
    });
    let _ = receiver.await;
    drop(timer);
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TaskPhase {
    Idle,
    Running,
    Stopping,
    Complete,
    Failed,
    Stopped,
}

#[derive(Clone, PartialEq)]
pub(crate) struct SimulatorTaskState {
    pub phase: TaskPhase,
    pub progress: usize,
    pub scenario: Option<Rc<Scenario>>,
    pub error: Option<String>,
    pub recording_audit: Option<RecordingAudit>,
}

impl Default for SimulatorTaskState {
    fn default() -> Self {
        Self { phase: TaskPhase::Idle, progress: 0, scenario: None, error: None, recording_audit: None }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct SimulatorTaskContext {
    pub state: SimulatorTaskState,
    pub start: Callback<ScenarioConfiguration>,
    pub stop: Callback<()>,
}

fn historical_end() -> Result<DateTime<Utc>, String> {
    Utc::now()
        .date_naive()
        .pred_opt()
        .and_then(|day| day.and_hms_opt(23, 59, 0))
        .map(|value| value.and_utc())
        .ok_or_else(|| "Cannot construct the simulation end date".to_owned())
}

#[derive(Properties, PartialEq)]
pub(crate) struct SimulatorTaskProviderProps {
    pub children: Children,
}

#[function_component(SimulatorTaskProvider)]
pub(crate) fn simulator_task_provider(props: &SimulatorTaskProviderProps) -> Html {
    let environment = use_app_environment();
    let queries = use_word_query_service();
    let state = use_state(SimulatorTaskState::default);
    let cancellation = use_mut_ref(CancellationToken::default);
    let active = use_mut_ref(|| false);

    let start = {
        let state = state.clone();
        let cancellation = cancellation.clone();
        let active = active.clone();
        let document = environment.document.clone();
        let queries = queries.clone();
        let database = environment.services.database();
        Callback::from(move |configuration: ScenarioConfiguration| {
            if *active.borrow() {
                return;
            }
            *active.borrow_mut() = true;
            let token = CancellationToken::default();
            *cancellation.borrow_mut() = token.clone();
            state.set(SimulatorTaskState { phase: TaskPhase::Running, ..SimulatorTaskState::default() });
            let state = state.clone();
            let active = active.clone();
            let document = document.clone();
            let database = database.clone();
            let queries = queries.clone();
            spawn_local(async move {
                let result = async {
                    let mut reported = 0;
                    let mut builder = ScenarioBuilder::new(configuration, historical_end()?)
                        .map_err(|error| error.to_string())?;
                    loop {
                        if token.is_cancelled() {
                            return Err("Simulation stopped".to_owned());
                        }
                        let report = builder
                            .advance(&token, AdvanceOptions::default())
                            .map_err(|error| error.to_string())?;
                        let percentage = report.percentage(35).min(35);
                        if !token.is_cancelled() && percentage != reported {
                            reported = percentage;
                            state.set(SimulatorTaskState {
                                phase: TaskPhase::Running,
                                progress: percentage,
                                scenario: None,
                                error: None,
                                recording_audit: None,
                            });
                        }
                        yield_to_browser().await;
                        if report.finished { break; }
                    }
                    if token.is_cancelled() {
                        return Err("Simulation stopped".to_owned());
                    }
                    let scenario = builder.finish().map_err(|error| error.to_string())?;
                    if token.is_cancelled() {
                        return Err("Simulation stopped".to_owned());
                    }
                    let catalogue = SimulatorCatalogue::load(&queries, &configuration)
                        .await
                        .map_err(|error| error.to_string())?;
                    if token.is_cancelled() {
                        return Err("Simulation stopped".to_owned());
                    }
                    learning_history::erase(&database, &document).await?;
                    let total_events = scenario.sessions.len().max(1);
                    let mut audit = RecordingAudit::default();
                    for event in scenario.events() {
                        if token.is_cancelled() {
                            return Err("Simulation stopped".to_owned());
                        }
                        let sequence = event.sequence.index();
                        let outcome = persist_event(
                            &database,
                            &document,
                            configuration.seed,
                            event,
                            &catalogue,
                            &token,
                        ).await.map_err(|error| error.to_string())?;
                        audit.observe(outcome);
                        let percentage = 35 + (sequence + 1) * 65 / total_events;
                        if !token.is_cancelled() && percentage != reported {
                            reported = percentage;
                            state.set(SimulatorTaskState {
                                phase: TaskPhase::Running,
                                progress: percentage,
                                scenario: None,
                                error: None,
                                recording_audit: None,
                            });
                        }
                        yield_to_browser().await;
                    }
                    if audit.practice_records == 0 {
                        return Err("Generated scenario has no Practice history to persist".to_owned());
                    }
                    if audit.missing_game_events != scenario.game_visits {
                        return Err("Simulated game event count does not match replay".to_owned());
                    }
                    Ok((Rc::new(scenario), audit))
                }.await;
                let next = if token.is_cancelled() {
                    SimulatorTaskState { phase: TaskPhase::Stopped, ..SimulatorTaskState::default() }
                } else {
                    match result {
                        Ok((scenario, audit)) => SimulatorTaskState {
                            phase: TaskPhase::Complete,
                            progress: 100,
                            scenario: Some(scenario),
                            error: None,
                            recording_audit: Some(audit),
                        },
                        Err(error) => SimulatorTaskState {
                            phase: TaskPhase::Failed, progress: 0, scenario: None, error: Some(error), recording_audit: None,
                        },
                    }
                };
                state.set(next);
                *active.borrow_mut() = false;
            });
        })
    };
    let stop = {
        let cancellation = cancellation.clone();
        let state = state.clone();
        Callback::from(move |_: ()| {
            let snapshot = (*state).clone();
            if snapshot.phase == TaskPhase::Running {
                cancellation.borrow().cancel();
                state.set(SimulatorTaskState { phase: TaskPhase::Stopping, ..snapshot });
            }
        })
    };
    let context = SimulatorTaskContext { state: (*state).clone(), start, stop: stop.clone() };
    let visible = matches!(state.phase, TaskPhase::Running | TaskPhase::Stopping);
    let onstop = Callback::from(move |_: MouseEvent| stop.emit(()));

    html! {
        <ContextProvider<SimulatorTaskContext> context={context}>
            {for props.children.iter()}
            if visible {
                <aside
                    data-learning-simulator-progress=""
                    role="status"
                    aria-label="Learning simulation progress"
                    class="fixed bottom-4 right-4 z-[100] flex w-[min(21rem,calc(100vw-2rem))] items-center gap-3 rounded-xl border border-line bg-surface p-3 shadow-xl"
                >
                    <Icon data={IconData::LUCIDE_ACTIVITY} width="18px" height="18px" />
                    <div class="min-w-0 flex-1 space-y-1">
                        <div class="flex items-center justify-between text-xs tabular-nums text-ink">
                            <span>{if state.phase == TaskPhase::Stopping { "Stopping" } else { "Simulating" }}</span>
                            <span>{format!("{}%", state.progress)}</span>
                        </div>
                        <progress max="100" value={state.progress.to_string()} aria-label="Simulation progress" class="h-2 w-full accent-accent" />
                    </div>
                    <button type="button" onclick={onstop} disabled={state.phase == TaskPhase::Stopping}
                        aria-label="Stop learning simulator" title="Stop"
                        class="inline-flex size-9 shrink-0 items-center justify-center rounded-lg border border-line text-ink disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_SQUARE} width="17px" height="17px" />
                    </button>
                </aside>
            }
        </ContextProvider<SimulatorTaskContext>>
    }
}
