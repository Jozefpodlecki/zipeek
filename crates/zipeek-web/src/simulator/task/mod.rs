mod error;
mod run;
mod verification;

use crate::platform::browser::use_browser_document;
use crate::platform::service_hooks::use_native_database;
use crate::shared::notifications::use_notification_bus;
use std::rc::Rc;

use error::SimulatorTaskError;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::database::hooks::use_word_query_service;
use crate::simulator::engine::CancellationToken;
use crate::simulator::engine::RecordingAudit;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioConfiguration;

mod state;
mod report;
use chrono::{DateTime, Utc};
use state::TaskAction;
pub(crate) use state::{RunMilestone, SimulatorTaskState, StoragePhase, TaskPhase};

#[derive(Clone, PartialEq)]
pub(crate) struct SimulatorTaskContext {
    pub state: SimulatorTaskState,
    pub start: Callback<(ScenarioConfiguration, DateTime<Utc>)>,
    pub stop: Callback<()>,
    pub set_simulator_visible: Callback<bool>,
}

#[derive(Clone)]
struct SimulatorTaskController(UseReducerHandle<SimulatorTaskState>);

impl SimulatorTaskController {
    fn publish(&self, progress: usize, stage: &'static str, detail: String) {
        self.0.dispatch(TaskAction::Progress {
            progress,
            stage,
            detail,
        });
    }
    fn recorded(&self, audit: RecordingAudit) {
        self.0.dispatch(TaskAction::Recorded(audit));
    }
    fn storage(&self, phase: StoragePhase) {
        self.0.dispatch(TaskAction::Storage(phase));
    }
    fn generated(&self, scenario: Rc<Scenario>) {
        let report = Rc::new(report::ScenarioReport::prepare(&scenario));
        self.0.dispatch(TaskAction::Generated { scenario, report });
    }
    fn finish(
        &self,
        result: Result<(Rc<Scenario>, RecordingAudit), SimulatorTaskError>,
        cancelled: bool,
    ) {
        match result {
            Ok((scenario, audit)) => {
                self.generated(scenario);
                self.recorded(audit);
                self.0.dispatch(TaskAction::Finish {
                    error: None,
                    cancelled,
                });
            }
            Err(error) => self.0.dispatch(TaskAction::Finish {
                error: Some(error.to_string()),
                cancelled,
            }),
        }
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct SimulatorTaskProviderProps {
    pub children: Children,
}

#[function_component(SimulatorTaskProvider)]
pub(crate) fn simulator_task_provider(props: &SimulatorTaskProviderProps) -> Html {
    let cap_document = use_browser_document();
    let cap_native_database = use_native_database();
    let cap_notifications = use_notification_bus();
    let queries = use_word_query_service();
    let state = use_reducer_eq(SimulatorTaskState::default);
    let controller = SimulatorTaskController(state.clone());
    let cancellation = use_mut_ref(CancellationToken::default);
    let active = use_mut_ref(|| false);
    let simulator_visible = use_state(|| false);

    let start = {
        let controller = controller.clone();
        let cancellation = cancellation.clone();
        let active = active.clone();
        let document = cap_document.clone();
        let queries = queries.clone();
        let database = cap_native_database.clone();
        let notifications = cap_notifications.learning.clone();
        Callback::from(
            move |(configuration, end_at): (ScenarioConfiguration, DateTime<Utc>)| {
                if *active.borrow() {
                    return;
                }
                *active.borrow_mut() = true;
                let token = CancellationToken::default();
                *cancellation.borrow_mut() = token.clone();
                controller
                    .0
                    .dispatch(TaskAction::Begin(configuration, end_at));
                let controller = controller.clone();
                let active = active.clone();
                let document = document.clone();
                let database = database.clone();
                let queries = queries.clone();
                let notifications = notifications.clone();
                spawn_local(async move {
                    let result = run::execute(
                        configuration,
                        end_at,
                        &token,
                        &controller,
                        &database,
                        &document,
                        &queries,
                    )
                    .await;
                    controller.finish(result, token.is_cancelled());
                    notifications.publish();
                    *active.borrow_mut() = false;
                });
            },
        )
    };
    let stop = {
        let cancellation = cancellation.clone();
        let controller = controller.clone();
        Callback::from(move |_: ()| {
            if controller.0.phase == TaskPhase::Running {
                cancellation.borrow().cancel();
                controller.0.dispatch(TaskAction::Stop);
            }
        })
    };
    let set_simulator_visible = {
        let simulator_visible = simulator_visible.clone();
        Callback::from(move |visible: bool| simulator_visible.set(visible))
    };
    let context = SimulatorTaskContext {
        state: (*state).clone(),
        start,
        stop: stop.clone(),
        set_simulator_visible,
    };
    let visible =
        !*simulator_visible && matches!(state.phase, TaskPhase::Running | TaskPhase::Stopping);
    let onstop = Callback::from(move |_: MouseEvent| stop.emit(()));

    html! {
        <ContextProvider<SimulatorTaskContext> context={context}>
            {for props.children.iter()}
            if visible {
                <aside
                    data-learning-simulator-progress=""
                    role="status"
                    aria-label="Learning simulation progress"
                    class="fixed bottom-4 right-4 z-[100] w-[min(22rem,calc(100vw-2rem))] rounded-2xl border border-line bg-surface p-4 shadow-xl"
                >
                    <div class="flex items-center gap-3">
                        <div class="flex size-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-ink">
                            <Icon data={IconData::LUCIDE_GAMEPAD_2} width="20px" height="20px" />
                        </div>
                        <div class="min-w-0 flex-1">
                            <div class="flex items-center justify-between gap-2">
                                <p class="text-sm font-semibold text-ink">
                                    {if state.phase == TaskPhase::Stopping { "Stopping" } else { "Simulating" }}
                                </p>
                                <output class="text-sm font-semibold tabular-nums text-ink">{format!("{}%", state.progress)}</output>
                            </div>
                            <p class="mt-0.5 truncate text-xs text-muted">{state.stage}</p>
                        </div>
                        <button type="button" onclick={onstop} disabled={state.phase == TaskPhase::Stopping}
                            aria-label="Stop learning simulator" title="Stop"
                            class="inline-flex size-9 shrink-0 items-center justify-center rounded-lg border border-line text-ink hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_SQUARE} width="16px" height="16px" />
                        </button>
                    </div>
                    <div class="mt-3 h-2 overflow-hidden rounded-full bg-raised" role="progressbar"
                        aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100"
                        aria-valuenow={state.progress.to_string()}>
                        <div class="h-full rounded-full bg-accent transition-[width] duration-200"
                            style={format!("width: {}%", state.progress)} />
                    </div>
                </aside>
            }
        </ContextProvider<SimulatorTaskContext>>
    }
}
