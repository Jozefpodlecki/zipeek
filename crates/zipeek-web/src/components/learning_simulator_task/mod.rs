mod error;
mod run;
mod verification;

use std::{cell::RefCell, rc::Rc};

use error::SimulatorTaskError;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::hooks::{use_app_environment, use_word_query_service};
use crate::services::learning_simulator::{
    CancellationToken, Scenario, ScenarioConfiguration, RecordingAudit,
};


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
pub(crate) struct RunMilestone {
    pub progress: usize,
    pub stage: &'static str,
    pub detail: String,
}

#[derive(Clone, PartialEq)]
pub(crate) struct SimulatorTaskState {
    pub phase: TaskPhase,
    pub progress: usize,
    pub scenario: Option<Rc<Scenario>>,
    pub error: Option<String>,
    pub recording_audit: Option<RecordingAudit>,
    pub stage: &'static str,
    pub milestones: Vec<RunMilestone>,
}

impl Default for SimulatorTaskState {
    fn default() -> Self {
        Self {
            phase: TaskPhase::Idle,
            progress: 0,
            scenario: None,
            error: None,
            recording_audit: None,
            stage: "Ready",
            milestones: Vec::new(),
        }
    }
}

#[derive(Clone, PartialEq)]
pub(crate) struct SimulatorTaskContext {
    pub state: SimulatorTaskState,
    pub start: Callback<ScenarioConfiguration>,
    pub stop: Callback<()>,
    pub set_simulator_visible: Callback<bool>,
}

#[derive(Clone)]
struct SimulatorTaskController(UseStateHandle<SimulatorTaskState>, Rc<RefCell<SimulatorTaskState>>);

impl SimulatorTaskController {
    fn replace(&self, next: SimulatorTaskState) {
        *self.1.borrow_mut() = next.clone();
        self.0.set(next);
    }

    fn begin(&self) {
        self.replace(SimulatorTaskState {
            phase: TaskPhase::Running,
            stage: "Generating",
            milestones: vec![RunMilestone {
                progress: 0,
                stage: "Generating",
                detail: "Preparing historical activity".to_owned(),
            }],
            ..SimulatorTaskState::default()
        });
    }

    fn publish(&self, progress: usize, stage: &'static str, detail: String) {
        let mut next = self.1.borrow().clone();
        if next.phase != TaskPhase::Running {
            return;
        }
        let progress = progress.clamp(next.progress, 100);
        if next.milestones.last().is_none_or(|last| {
            last.stage != stage || last.progress / 10 != progress / 10
        }) {
            next.milestones.push(RunMilestone { progress, stage, detail });
            if next.milestones.len() > 24 {
                next.milestones.remove(0);
            }
        }
        next.progress = progress;
        next.stage = stage;
        self.replace(next);
    }

    fn stopping(&self) {
        let mut next = self.1.borrow().clone();
        if next.phase == TaskPhase::Running {
            next.phase = TaskPhase::Stopping;
            self.replace(next);
        }
    }

    fn finish(&self, result: Result<(Rc<Scenario>, RecordingAudit), SimulatorTaskError>, cancelled: bool) {
        let mut next = self.1.borrow().clone();
        if cancelled || next.phase == TaskPhase::Stopping {
            next.phase = TaskPhase::Stopped;
            next.stage = "Stopped";
        } else {
            match result {
                Ok((scenario, audit)) => {
                    next.phase = TaskPhase::Complete;
                    next.progress = 100;
                    next.scenario = Some(scenario);
                    next.recording_audit = Some(audit);
                    next.error = None;
                    next.stage = "Complete";
                }
                Err(error) => {
                    next.phase = TaskPhase::Failed;
                    next.scenario = None;
                    next.recording_audit = None;
                    next.error = Some(error.to_string());
                    next.stage = "Failed";
                }
            }
        }
        self.replace(next);
    }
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
    let current = use_mut_ref(SimulatorTaskState::default);
    let controller = SimulatorTaskController(state.clone(), current);
    let cancellation = use_mut_ref(CancellationToken::default);
    let active = use_mut_ref(|| false);
    let simulator_visible = use_state(|| false);

    let start = {
        let controller = controller.clone();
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
            controller.begin();
            let controller = controller.clone();
            let active = active.clone();
            let document = document.clone();
            let database = database.clone();
            let queries = queries.clone();
            spawn_local(async move {
                let result = run::execute(
                    configuration,
                    &token,
                    &controller,
                    &database,
                    &document,
                    &queries,
                )
                .await;
                controller.finish(result, token.is_cancelled());
                *active.borrow_mut() = false;
            });
        })
    };
    let stop = {
        let cancellation = cancellation.clone();
        let controller = controller.clone();
        Callback::from(move |_: ()| {
            if controller.1.borrow().phase == TaskPhase::Running {
                cancellation.borrow().cancel();
                controller.stopping();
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
    let visible = !*simulator_visible
        && matches!(state.phase, TaskPhase::Running | TaskPhase::Stopping);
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
