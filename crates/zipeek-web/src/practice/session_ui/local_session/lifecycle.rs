use std::{collections::BTreeMap, rc::Rc};

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::practice::{PracticeSession, use_practice_repository};
use crate::practice::session_store::{ExerciseConfiguration, ExerciseReadiness, PracticeStep};
use crate::practice::session_ui::preparation::{PreparationFailure, PreparationRequest, PreparedExercise};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitionTicket(u64);

#[derive(Clone, PartialEq)]
struct ExerciseIdentity {
    session_id: String,
    step: Option<PracticeStep>,
    configuration: Option<ExerciseConfiguration>,
    vocabulary: BTreeMap<String, String>,
}

impl ExerciseIdentity {
    fn from_session(saved: &PracticeSession) -> Self {
        let step = if saved.is_completed() { None } else { saved.current_step().cloned() };
        let configuration = step.as_ref().and_then(|step| saved.exercise_configurations.get(&step.configuration_id)).cloned();
        Self { session_id: saved.id.clone(), step, configuration, vocabulary: saved.vocabulary.clone() }
    }
}

#[derive(Clone, PartialEq)]
pub struct SessionPresentation {
    pub saved: PracticeSession,
    pub prepared: PreparedExercise,
    ticket: TransitionTicket,
}

impl SessionPresentation {
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.saved.id, self.saved.current, self.ticket.0)
    }
}

#[derive(Clone)]
struct PreparationTask {
    ticket: TransitionTicket,
    saved: PracticeSession,
}

impl PartialEq for PreparationTask {
    fn eq(&self, other: &Self) -> bool {
        self.ticket == other.ticket
    }
}

#[derive(Clone, PartialEq)]
enum Phase {
    Idle,
    Preparing(PreparationTask),
    WaitingForGeneration(PreparationTask),
    Failed { task: PreparationTask, failure: PreparationFailure },
    Exchanging { ticket: TransitionTicket, incoming: SessionPresentation, exchanged: bool },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionState {
    Preparing,
    Exchanging,
    Failed,
    Ready,
}

impl TransitionState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Preparing => "preparing",
            Self::Exchanging => "exchanging",
            Self::Failed => "failed",
            Self::Ready => "ready",
        }
    }
}

#[derive(Clone, PartialEq)]
pub struct ExerciseLifecycle {
    sequence: u64,
    desired: Option<ExerciseIdentity>,
    displayed: Option<SessionPresentation>,
    phase: Phase,
}

impl Default for ExerciseLifecycle {
    fn default() -> Self {
        Self { sequence: 0, desired: None, displayed: None, phase: Phase::Idle }
    }
}

pub enum LifecycleAction {
    Request(Option<PracticeSession>),
    Resolved { ticket: TransitionTicket, result: Result<PreparedExercise, PreparationFailure> },
    Exchange(TransitionTicket),
    Complete(TransitionTicket),
    Retry,
}

impl ExerciseLifecycle {
    pub fn presentation(&self, desired: Option<&PracticeSession>) -> Option<SessionPresentation> {
        let desired = desired?;
        if let Some(displayed) = &self.displayed {
            return Some(displayed.clone());
        }
        desired.current_step().filter(|step| step.readiness != ExerciseReadiness::Ready).map(|_| SessionPresentation {
            saved: desired.clone(),
            prepared: PreparedExercise::Registered,
            ticket: TransitionTicket(self.sequence),
        })
    }

    pub fn state(&self, desired: Option<&PracticeSession>) -> TransitionState {
        if desired.map(ExerciseIdentity::from_session) != self.desired {
            return TransitionState::Preparing;
        }
        match self.phase {
            Phase::Idle => TransitionState::Ready,
            Phase::Preparing(_) | Phase::WaitingForGeneration(_) => TransitionState::Preparing,
            Phase::Failed { .. } => TransitionState::Failed,
            Phase::Exchanging { .. } => TransitionState::Exchanging,
        }
    }

    pub fn exchange(&self) -> Option<TransitionTicket> {
        match self.phase {
            Phase::Exchanging { ticket, .. } => Some(ticket),
            _ => None,
        }
    }

    pub fn failure(&self) -> Option<&PreparationFailure> {
        match &self.phase {
            Phase::Failed { failure, .. } => Some(failure),
            _ => None,
        }
    }

    fn request(&mut self, saved: PracticeSession) {
        self.sequence = self.sequence.wrapping_add(1);
        self.desired = Some(ExerciseIdentity::from_session(&saved));
        let waiting = saved.current_step().is_some_and(|step| matches!(step.readiness,
            ExerciseReadiness::NeedsGeneration | ExerciseReadiness::Queued | ExerciseReadiness::Generating));
        let task = PreparationTask { ticket: TransitionTicket(self.sequence), saved };
        self.phase = if waiting { Phase::WaitingForGeneration(task) } else { Phase::Preparing(task) };
    }

    fn pending(&self) -> Option<PreparationTask> {
        match &self.phase {
            Phase::Preparing(task) => Some(task.clone()),
            _ => None,
        }
    }
}

impl Reducible for ExerciseLifecycle {
    type Action = LifecycleAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        match action {
            LifecycleAction::Request(Some(saved)) => {
                if next.desired.as_ref() == Some(&ExerciseIdentity::from_session(&saved)) {
                    if let Some(displayed) = &mut next.displayed {
                        if ExerciseIdentity::from_session(&displayed.saved) == ExerciseIdentity::from_session(&saved) {
                            displayed.saved = saved;
                        }
                    }
                } else {
                    next.request(saved);
                }
            }
            LifecycleAction::Request(None) => {
                next.sequence = next.sequence.wrapping_add(1);
                next.desired = None;
                next.displayed = None;
                next.phase = Phase::Idle;
            }
            LifecycleAction::Resolved { ticket, result } => {
                let Phase::Preparing(task) = &next.phase else { return self; };
                if task.ticket != ticket { return self; }
                match result {
                    Ok(prepared) => {
                        let incoming = SessionPresentation { saved: task.saved.clone(), prepared, ticket };
                        if next.displayed.is_none() {
                            next.displayed = Some(incoming);
                            next.phase = Phase::Idle;
                        } else {
                            next.phase = Phase::Exchanging { ticket, incoming, exchanged: false };
                        }
                    }
                    Err(failure) => next.phase = Phase::Failed { task: task.clone(), failure },
                }
            }
            LifecycleAction::Exchange(expected) => {
                if let Phase::Exchanging { ticket, incoming, exchanged } = &mut next.phase {
                    if *ticket == expected && !*exchanged {
                        next.displayed = Some(incoming.clone());
                        *exchanged = true;
                    }
                }
            }
            LifecycleAction::Complete(expected) => {
                if matches!(next.phase, Phase::Exchanging { ticket, exchanged: true, .. } if ticket == expected) {
                    next.phase = Phase::Idle;
                }
            }
            LifecycleAction::Retry => {
                if let Phase::Failed { task, failure } = &next.phase {
                    if failure.error().can_retry() {
                        next.request(task.saved.clone());
                    }
                }
            }
        }
        Rc::new(next)
    }
}

#[hook]
pub fn use_exercise_lifecycle(desired: Option<PracticeSession>) -> UseReducerHandle<ExerciseLifecycle> {
    let repository = use_practice_repository();
    let lifecycle = use_reducer_eq(ExerciseLifecycle::default);
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(desired, move |desired| lifecycle.dispatch(LifecycleAction::Request(desired.clone())));
    }
    {
        let lifecycle = lifecycle.clone();
        use_effect_with((lifecycle.pending(), repository), move |(task, repository)| {
            let (abort, registration) = AbortHandle::new_pair();
            if let Some(task) = task.clone() {
                let repository = repository.clone();
                spawn_local(async move {
                    let preparation = async {
                        let Some(step) = task.saved.current_step().filter(|_| !task.saved.is_completed()) else {
                            return Ok(PreparedExercise::Registered);
                        };
                        if step.readiness != ExerciseReadiness::Ready {
                            return Ok(PreparedExercise::Registered);
                        }
                        match PreparationRequest::from_session(&task.saved)? {
                            Some(request) => request.prepare(&repository).await,
                            None => Ok(PreparedExercise::Registered),
                        }
                    };
                    if let Ok(result) = Abortable::new(preparation, registration).await {
                        lifecycle.dispatch(LifecycleAction::Resolved { ticket: task.ticket, result: result.map_err(PreparationFailure::from) });
                    }
                });
            }
            move || abort.abort()
        });
    }
    lifecycle
}
