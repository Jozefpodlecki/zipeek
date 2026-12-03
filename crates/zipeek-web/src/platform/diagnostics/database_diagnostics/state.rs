use std::rc::Rc;
use yew::Reducible;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum SimulationPhase {
    Idle,
    Running,
    Stopped,
    Completed,
    Failed,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct SimulationState {
    pub(super) phase: SimulationPhase,
    pub(super) run_id: String,
    pub(super) completed: u32,
    pub(super) logs: Vec<String>,
    pub(super) verification: Option<Result<String, String>>,
    pub(super) busy: bool,
    pub(super) verifying: bool,
    pub(super) started_at: f64,
    pub(super) verification_id: u64,
}

impl Default for SimulationState {
    fn default() -> Self {
        Self {
            phase: SimulationPhase::Idle,
            run_id: String::new(),
            completed: 0,
            logs: Vec::new(),
            verification: None,
            busy: false,
            verifying: false,
            started_at: 0.0,
            verification_id: 0,
        }
    }
}

pub(super) enum SimulationAction {
    Start {
        id: String,
        at: f64,
    },
    Stop,
    CycleStarted {
        id: String,
    },
    CycleFinished {
        id: String,
        cycle: u32,
        result: Result<u32, String>,
        elapsed: f64,
        total_elapsed: f64,
    },
    VerifyStarted,
    VerifyFinished {
        verification_id: u64,
        result: Result<String, String>,
    },
}

impl Reducible for SimulationState {
    type Action = SimulationAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SimulationAction::Start { id, at } => {
                if next.busy || next.verifying || next.phase == SimulationPhase::Running {
                    return self;
                }
                next = Self {
                    phase: SimulationPhase::Running,
                    run_id: id,
                    started_at: at,
                    verification_id: next.verification_id.wrapping_add(1),
                    ..Self::default()
                };
            }
            SimulationAction::Stop => {
                if next.phase == SimulationPhase::Running {
                    next.phase = SimulationPhase::Stopped;
                }
            }
            SimulationAction::CycleStarted { id } => {
                if next.phase == SimulationPhase::Running && next.run_id == id && !next.busy {
                    next.busy = true;
                }
            }
            SimulationAction::CycleFinished {
                id,
                cycle,
                result,
                elapsed,
                total_elapsed,
            } => {
                if next.run_id != id || !next.busy || cycle != next.completed + 1 {
                    return self;
                }
                next.busy = false;
                match result {
                    Ok(revision) => {
                        next.logs.push(format!(
                            "Cycle {cycle}/10: revision {revision} saved, reopened and verified (operation {elapsed:.0} ms; total {total_elapsed:.0} ms)"
                        ));
                        next.completed = cycle;
                        if cycle == 10 && next.phase == SimulationPhase::Running {
                            next.phase = SimulationPhase::Completed;
                        }
                    }
                    Err(error) => {
                        next.logs.push(format!("Cycle {cycle}/10 FAILED: {error}"));
                        next.phase = SimulationPhase::Failed;
                    }
                }
            }
            SimulationAction::VerifyStarted => {
                if next.phase != SimulationPhase::Running && !next.busy && !next.verifying {
                    next.verification_id = next.verification_id.wrapping_add(1);
                    next.verification = None;
                    next.verifying = true;
                }
            }
            SimulationAction::VerifyFinished {
                verification_id,
                result,
            } => {
                if next.verifying && next.verification_id == verification_id {
                    next.verification = Some(result);
                    next.verifying = false;
                }
            }
        }
        Rc::new(next)
    }
}

