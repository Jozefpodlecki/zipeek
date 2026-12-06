mod error;
mod run;
mod verification;

use crate::platform::performance_clock::{PerformanceClock, use_performance_clock};
use crate::platform::service_hooks::use_database_service;
use crate::platform::storage::use_storage_generation;
use crate::shared::notifications::use_notification_bus;
use std::rc::Rc;

use error::{SimulatorFailure, SimulatorTaskError};

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::courses::use_course_repository;
use crate::simulator::engine::CancellationToken;
use crate::simulator::engine::RecordingAudit;
use crate::simulator::engine::Scenario;
use crate::simulator::engine::ScenarioConfiguration;
use crate::simulator::use_simulator_repository;

mod report;
mod state;
use chrono::{DateTime, Utc};
use state::TaskAction;
pub use state::{
    RunMilestone, RunMode, SimulatorStage, SimulatorTaskState, StoragePhase, TaskPhase,
};

#[derive(Clone, PartialEq)]
pub struct SimulatorTaskContext {
    pub state: SimulatorTaskState,
    start: Callback<(ScenarioConfiguration, DateTime<Utc>, RunMode)>,
    stop: Callback<()>,
    set_simulator_visible: Callback<bool>,
}

impl SimulatorTaskContext {
    pub fn start(
        &self,
        configuration: ScenarioConfiguration,
        end_at: DateTime<Utc>,
        mode: RunMode,
    ) {
        self.start.emit((configuration, end_at, mode));
    }

    pub fn stop(&self) {
        self.stop.emit(());
    }

    pub fn set_simulator_visible(&self, visible: bool) {
        self.set_simulator_visible.emit(visible);
    }
}

#[derive(Clone)]
struct SimulatorTaskController(UseReducerHandle<SimulatorTaskState>, PerformanceClock, u64);

impl SimulatorTaskController {
    fn dispatch(&self, action: TaskAction) {
        self.0.dispatch((self.2, action));
    }

    fn publish(&self, progress: usize, stage: SimulatorStage, detail: String) {
        self.dispatch(TaskAction::Progress {
            progress,
            stage,
            detail,
            now_ms: self.1.now_ms() as u64,
        });
    }
    fn batch_progress(&self) -> impl FnMut(usize, usize) + 'static + use<> {
        let controller = self.clone();
        let mut last_ms = 0.0;
        move |completed, total| {
            let now = controller.1.now_ms();
            if completed == 0 || completed == total || now - last_ms >= 250.0 {
                last_ms = now;
                controller.dispatch(TaskAction::BatchStatements(completed, total));
            }
        }
    }
    fn recorded(&self, audit: RecordingAudit) {
        self.dispatch(TaskAction::Recorded(audit));
    }
    fn storage(&self, phase: StoragePhase) {
        self.dispatch(TaskAction::Storage(phase));
    }
    fn generated(&self, scenario: Rc<Scenario>) {
        let report = Rc::new(report::ScenarioReport::prepare(&scenario));
        self.dispatch(TaskAction::Generated { scenario, report });
    }
    fn finish(&self, result: Result<Option<RecordingAudit>, SimulatorTaskError>, cancelled: bool) {
        self.dispatch(TaskAction::Finish {
            result: result.map_err(SimulatorFailure::new),
            cancelled,
            now_ms: self.1.now_ms() as u64,
        });
    }
}

#[derive(Properties, PartialEq)]
pub struct SimulatorTaskProviderProps {
    pub children: Children,
}

#[function_component(SimulatorTaskProvider)]
pub fn simulator_task_provider(props: &SimulatorTaskProviderProps) -> Html {
    let cap_database_service = use_database_service();
    let cap_notifications = use_notification_bus();
    let queries = use_simulator_repository();
    let courses = use_course_repository();
    let state = use_reducer_eq(SimulatorTaskState::default);
    let controller = SimulatorTaskController(state.clone(), use_performance_clock(), 0);
    let active = use_mut_ref(|| None::<(u64, CancellationToken)>);
    let generation = use_storage_generation();
    {
        let active = active.clone();
        use_effect_with((), move |_| {
            move || {
                if let Some((_, token)) = active.borrow().as_ref() {
                    token.cancel();
                }
            }
        });
    }
    let sequence = use_mut_ref(|| 0_u64);
    let simulator_visible = use_state(|| false);
    let report_open = use_state_eq(|| false);
    let dismissed = use_state_eq(|| false);

    let start = {
        let controller = controller.clone();
        let dismissed = dismissed.clone();
        let sequence = sequence.clone();
        let active = active.clone();
        let queries = queries.clone();
        let courses = courses.clone();
        let database = cap_database_service.clone();
        let notifications = cap_notifications.learning.clone();
        Callback::from(
            move |(configuration, end_at, mode): (
                ScenarioConfiguration,
                DateTime<Utc>,
                RunMode,
            )| {
                if active.borrow().is_some() {
                    return;
                }
                dismissed.set(false);
                let token = CancellationToken::default();
                let run_id = {
                    let mut sequence = sequence.borrow_mut();
                    *sequence += 1;
                    *sequence
                };
                *active.borrow_mut() = Some((run_id, token.clone()));
                let controller =
                    SimulatorTaskController(controller.0.clone(), controller.1.clone(), run_id);
                controller.dispatch(TaskAction::Begin(
                    configuration,
                    end_at,
                    controller.1.now_ms() as u64,
                    mode,
                ));
                let controller = controller.clone();
                let active = active.clone();
                let database = database.clone();
                let queries = queries.clone();
                let courses = courses.clone();
                let notifications = notifications.clone();
                let generation = generation.clone();
                spawn_local(async move {
                    let result = run::execute(
                        configuration,
                        end_at,
                        mode,
                        &token,
                        &controller,
                        &database,
                        &queries,
                        &courses,
                        generation.as_ref(),
                    )
                    .await;
                    controller.finish(result, token.is_cancelled());
                    if mode == RunMode::Replace {
                        notifications.publish();
                    }
                    active.borrow_mut().take();
                });
            },
        )
    };
    let stop = {
        let active = active.clone();
        let controller = controller.clone();
        Callback::from(move |_: ()| {
            if let Some((run_id, token)) = active
                .borrow()
                .as_ref()
                .filter(|(_, token)| !token.is_cancelled())
            {
                token.cancel();
                controller.0.dispatch((*run_id, TaskAction::Stop));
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
        !*simulator_visible && !*dismissed && !*report_open && state.phase != TaskPhase::Idle;
    let onstop = Callback::from(move |_: MouseEvent| stop.emit(()));
    let open_report = {
        let report_open = report_open.clone();
        Callback::from(move |_: MouseEvent| report_open.set(true))
    };
    let close_report = {
        let report_open = report_open.clone();
        Callback::from(move |_: ()| report_open.set(false))
    };
    let dismiss = Callback::from(move |_: MouseEvent| dismissed.set(true));

    html! {
        <ContextProvider<SimulatorTaskContext> context={context}>
            {for props.children.iter()}
            if visible {
                <aside
                    data-learning-simulator-progress=""
                    role="status"
                    aria-label="Learning simulation progress"
                    class="fixed bottom-4 right-4 z-[100] w-[min(24rem,calc(100vw-2rem))] rounded-xl border border-line bg-canvas p-3 shadow-xl"
                >
                    <div class="flex items-center gap-3">
                        <div class="flex size-10 shrink-0 items-center justify-center rounded-xl bg-accent-soft text-ink">
                            <Icon data={IconData::LUCIDE_GAMEPAD_2} width="20px" height="20px" />
                        </div>
                        <div class="min-w-0 flex-1">
                            <div class="flex items-center justify-between gap-2">
                                <p class="text-sm font-semibold text-ink">
                                    {match state.phase { TaskPhase::Stopping => "Stopping", TaskPhase::Complete if state.mode == RunMode::Preview => "Preview ready", TaskPhase::Complete => "Simulation verified", TaskPhase::Stopped => "Simulation stopped", TaskPhase::Failed => "Simulation failed", _ => "Simulating" }}
                                </p>
                                <output class="text-sm font-semibold tabular-nums text-ink">{format!("{}%", state.progress)}</output>
                            </div>
                            <p class="mt-0.5 truncate text-xs text-muted">{state.stage.label()}</p>
                        </div>
                        <button type="button" onclick={open_report} aria-label="View execution report" title="View execution report" class="grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised"><Icon data={IconData::LUCIDE_FILE_TEXT} width="17px" height="17px" /></button>
                        if state.running() {
                        <button type="button" onclick={onstop.clone()} disabled={state.phase == TaskPhase::Stopping}
                            aria-label="Stop learning simulator" title="Stop"
                            class="inline-flex size-9 shrink-0 items-center justify-center rounded-lg border border-line text-ink hover:bg-raised disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_SQUARE} width="16px" height="16px" />
                        </button>
                        } else {
                            <button type="button" onclick={dismiss} aria-label="Dismiss simulation" title="Dismiss" class="grid size-9 shrink-0 place-items-center rounded-lg border border-line hover:bg-raised"><Icon data={IconData::LUCIDE_X} width="17px" height="17px" /></button>
                        }
                    </div>
                    <div class="mt-3 h-2 overflow-hidden rounded-full bg-raised" role="progressbar"
                        aria-label="Simulation progress" aria-valuemin="0" aria-valuemax="100"
                        aria-valuenow={state.progress.to_string()}>
                        <div class="h-full rounded-full bg-accent transition-[width] duration-200"
                            style={format!("width: {}%", state.progress)} />
                    </div>
                </aside>
            }
            if *report_open {
                if let Some(configuration) = state.configuration {
                    <crate::shared::ui::Drawer wide={true} title="Execution report" on_close={close_report}>
                        <super::page::ExecutionReport task={(*state).clone()} {configuration} />
                        if state.running() {
                            <button type="button" onclick={onstop} disabled={state.phase == TaskPhase::Stopping} class="mt-3 rounded-lg border border-line px-3 py-2 text-sm">{"Stop simulation"}</button>
                        }
                    </crate::shared::ui::Drawer>
                }
            }
        </ContextProvider<SimulatorTaskContext>>
    }
}
