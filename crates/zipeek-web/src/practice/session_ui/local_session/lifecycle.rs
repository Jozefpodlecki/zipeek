use std::rc::Rc;

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use zipeek_application::practice::session::{ExerciseReadiness, PracticeStep};
use crate::practice::session_ui::preparation::{
    PreparationFailure, PreparationRequest, PreparedExercise,
};
use crate::practice::{PracticeRepository, use_practice_repository};
use zipeek_application::practice::session::{PracticeSession};
use crate::speech::{SpeechService, use_speech_service};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TransitionTicket(u64);

impl TransitionTicket {
    fn next(self) -> Self {
        Self(self.0.wrapping_add(1))
    }
}

fn active_step(saved: &PracticeSession) -> Option<&PracticeStep> {
    saved.current_step().filter(|_| !saved.is_completed())
}

fn same_preparation(current: &PracticeSession, desired: &PracticeSession) -> bool {
    if current.id != desired.id {
        return false;
    }
    match (active_step(current), active_step(desired)) {
        (None, None) => true,
        (Some(left), Some(right)) => {
            left.id == right.id
                && left.exercise_id == right.exercise_id
                && left.configuration_id == right.configuration_id
                && left.instance_seed == right.instance_seed
                && left.readiness == right.readiness
                && left.generated_instance == right.generated_instance
                && left.generation_attempt == right.generation_attempt
                && left.quiz_format == right.quiz_format
                && left.reverse_matching == right.reverse_matching
                && current.vocabulary == desired.vocabulary
                && current.sentences == desired.sentences
                && current.exercise_configurations.get(&left.configuration_id)
                    == desired.exercise_configurations.get(&right.configuration_id)
        }
        _ => false,
    }
}

fn waiting_for_generation(saved: &PracticeSession) -> bool {
    active_step(saved).is_some_and(|step| {
        matches!(
            step.readiness,
            ExerciseReadiness::NeedsGeneration
                | ExerciseReadiness::Queued
                | ExerciseReadiness::Generating
        )
    })
}

#[derive(Clone, PartialEq)]
pub struct SessionPresentation {
    pub saved: Rc<PracticeSession>,
    pub prepared: PreparedExercise,
    ticket: TransitionTicket,
}

impl SessionPresentation {
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.saved.id, self.saved.current, self.ticket.0)
    }

    fn refresh(&mut self, saved: &Rc<PracticeSession>) {
        if same_preparation(&self.saved, saved) {
            self.saved = Rc::clone(saved);
        }
    }
}

#[derive(Clone, PartialEq)]
struct PreparationTask {
    ticket: TransitionTicket,
    saved: Rc<PracticeSession>,
}

impl PreparationTask {
    async fn prepare(
        &self,
        repository: &PracticeRepository,
        speech: &SpeechService,
    ) -> Result<PreparedExercise, PreparationFailure> {
        PreparationRequest::from_session(&self.saved)
            .map_err(PreparationFailure::from)?
            .prepare(repository, speech)
            .await
            .map_err(PreparationFailure::from)
    }
}

#[derive(Clone, PartialEq, Default)]
enum Phase {
    #[default]
    Empty,
    Displaying(SessionPresentation),
    WaitingForGeneration(SessionPresentation),
    Preparing {
        task: PreparationTask,
        outgoing: Option<SessionPresentation>,
    },
    Failed {
        task: PreparationTask,
        outgoing: Option<SessionPresentation>,
        failure: PreparationFailure,
    },
    FadingOut {
        outgoing: SessionPresentation,
        incoming: SessionPresentation,
    },
    FadingIn(SessionPresentation),
}

impl Phase {
    fn desired(&self) -> Option<&PracticeSession> {
        match self {
            Self::Empty => None,
            Self::Displaying(view) | Self::WaitingForGeneration(view) | Self::FadingIn(view) => {
                Some(&view.saved)
            }
            Self::Preparing { task, .. } | Self::Failed { task, .. } => Some(&task.saved),
            Self::FadingOut { incoming, .. } => Some(&incoming.saved),
        }
    }

    fn displayed(&self) -> Option<&SessionPresentation> {
        match self {
            Self::Empty => None,
            Self::Displaying(view) | Self::WaitingForGeneration(view) | Self::FadingIn(view) => {
                Some(view)
            }
            Self::Preparing { outgoing, .. } | Self::Failed { outgoing, .. } => outgoing.as_ref(),
            Self::FadingOut { outgoing, .. } => Some(outgoing),
        }
    }

    fn refresh(&mut self, saved: &Rc<PracticeSession>) {
        match self {
            Self::Empty => {}
            Self::Displaying(view) | Self::WaitingForGeneration(view) | Self::FadingIn(view) => {
                view.refresh(saved);
            }
            Self::Preparing { task, outgoing } | Self::Failed { task, outgoing, .. } => {
                task.saved = Rc::clone(saved);
                if let Some(view) = outgoing {
                    view.refresh(saved);
                }
            }
            Self::FadingOut { outgoing, incoming } => {
                outgoing.refresh(saved);
                incoming.refresh(saved);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TransitionState {
    Restoring,
    Unavailable,
    Preparing,
    WaitingForGeneration,
    Exchanging,
    Failed,
    Ready,
}

impl TransitionState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Restoring => "restoring",
            Self::Unavailable => "unavailable",
            Self::Preparing => "preparing",
            Self::WaitingForGeneration => "waiting-for-generation",
            Self::Exchanging => "exchanging",
            Self::Failed => "failed",
            Self::Ready => "ready",
        }
    }

    pub const fn allows_interaction(self) -> bool {
        matches!(
            self,
            Self::Ready | Self::WaitingForGeneration | Self::Unavailable
        )
    }

    pub const fn is_busy(self) -> bool {
        matches!(self, Self::Restoring | Self::Preparing | Self::Exchanging)
    }
}

#[derive(Clone, PartialEq, Default)]
pub struct ExerciseLifecycle {
    sequence: TransitionTicket,
    phase: Phase,
}

pub enum LifecycleAction {
    Request(Option<Rc<PracticeSession>>),
    Resolved {
        ticket: TransitionTicket,
        result: Result<PreparedExercise, PreparationFailure>,
    },
    Exchange(TransitionTicket),
    Complete(TransitionTicket),
    Retry,
}

impl ExerciseLifecycle {
    pub fn presentation(&self, desired: Option<&PracticeSession>) -> Option<SessionPresentation> {
        let desired = desired?;
        self.phase
            .displayed()
            .filter(|view| view.saved.id == desired.id)
            .cloned()
    }

    pub fn state(&self, desired: &PracticeSession) -> TransitionState {
        if !self
            .phase
            .desired()
            .is_some_and(|current| same_preparation(current, desired))
        {
            return TransitionState::Preparing;
        }
        match self.phase {
            Phase::Empty | Phase::Preparing { .. } => TransitionState::Preparing,
            Phase::WaitingForGeneration(_) => TransitionState::WaitingForGeneration,
            Phase::Displaying(_) => TransitionState::Ready,
            Phase::Failed { .. } => TransitionState::Failed,
            Phase::FadingOut { .. } | Phase::FadingIn(_) => TransitionState::Exchanging,
        }
    }

    pub fn exchange(&self) -> Option<TransitionTicket> {
        match &self.phase {
            Phase::FadingOut { incoming, .. } | Phase::FadingIn(incoming) => Some(incoming.ticket),
            _ => None,
        }
    }

    pub fn failure(&self) -> Option<&PreparationFailure> {
        match &self.phase {
            Phase::Failed { failure, .. } => Some(failure),
            _ => None,
        }
    }

    fn request(&mut self, saved: Rc<PracticeSession>) {
        if self
            .phase
            .desired()
            .is_some_and(|current| same_preparation(current, &saved))
        {
            self.phase.refresh(&saved);
            return;
        }
        self.begin(saved);
    }

    fn begin(&mut self, saved: Rc<PracticeSession>) {
        self.sequence = self.sequence.next();
        let outgoing = self.presentation(Some(&saved));
        if waiting_for_generation(&saved) {
            let ticket = match &self.phase {
                Phase::WaitingForGeneration(view)
                    if view.saved.id == saved.id
                        && active_step(&view.saved).map(|step| &step.id)
                            == active_step(&saved).map(|step| &step.id) =>
                {
                    view.ticket
                }
                _ => self.sequence,
            };
            self.phase = Phase::WaitingForGeneration(SessionPresentation {
                saved,
                prepared: PreparedExercise::Inactive,
                ticket,
            });
        } else {
            self.phase = Phase::Preparing {
                task: PreparationTask {
                    ticket: self.sequence,
                    saved,
                },
                outgoing,
            };
        }
    }

    fn pending(&self) -> Option<&PreparationTask> {
        match &self.phase {
            Phase::Preparing { task, .. } => Some(task),
            _ => None,
        }
    }
}

impl Reducible for ExerciseLifecycle {
    type Action = LifecycleAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = self.as_ref().clone();
        match action {
            LifecycleAction::Request(Some(saved)) => next.request(saved),
            LifecycleAction::Request(None) => {
                next.sequence = next.sequence.next();
                next.phase = Phase::Empty;
            }
            LifecycleAction::Resolved { ticket, result } => {
                let Phase::Preparing { task, outgoing } = &next.phase else {
                    return self;
                };
                if task.ticket != ticket {
                    return self;
                }
                next.phase = match result {
                    Ok(prepared) => {
                        let incoming = SessionPresentation {
                            saved: Rc::clone(&task.saved),
                            prepared,
                            ticket,
                        };
                        match outgoing {
                            Some(outgoing) => Phase::FadingOut {
                                outgoing: outgoing.clone(),
                                incoming,
                            },
                            None => Phase::Displaying(incoming),
                        }
                    }
                    Err(failure) => Phase::Failed {
                        task: task.clone(),
                        outgoing: outgoing.clone(),
                        failure,
                    },
                };
            }
            LifecycleAction::Exchange(ticket) => {
                let Phase::FadingOut { incoming, .. } = &next.phase else {
                    return self;
                };
                if incoming.ticket != ticket {
                    return self;
                }
                next.phase = Phase::FadingIn(incoming.clone());
            }
            LifecycleAction::Complete(ticket) => {
                let Phase::FadingIn(incoming) = &next.phase else {
                    return self;
                };
                if incoming.ticket != ticket {
                    return self;
                }
                next.phase = Phase::Displaying(incoming.clone());
            }
            LifecycleAction::Retry => {
                let Phase::Failed { task, failure, .. } = &next.phase else {
                    return self;
                };
                if !failure.error().can_retry() {
                    return self;
                }
                next.begin(Rc::clone(&task.saved));
            }
        }
        Rc::new(next)
    }
}

#[hook]
pub fn use_exercise_lifecycle(
    desired: Option<Rc<PracticeSession>>,
) -> UseReducerHandle<ExerciseLifecycle> {
    let repository = use_practice_repository();
    let speech = use_speech_service();
    let lifecycle = use_reducer_eq(ExerciseLifecycle::default);
    {
        let lifecycle = lifecycle.clone();
        use_effect_with(desired, move |desired| {
            lifecycle.dispatch(LifecycleAction::Request(desired.clone()));
        });
    }
    {
        let lifecycle = lifecycle.clone();
        let task = lifecycle.pending().cloned();
        let ticket = task.as_ref().map(|task| task.ticket);
        use_effect_with(
            (ticket, repository, speech),
            move |(_, repository, speech)| {
                let (abort, registration) = AbortHandle::new_pair();
                if let Some(task) = task {
                    let repository = repository.clone();
                    let speech = speech.clone();
                    spawn_local(async move {
                        if let Ok(result) =
                            Abortable::new(task.prepare(&repository, &speech), registration).await
                        {
                            lifecycle.dispatch(LifecycleAction::Resolved {
                                ticket: task.ticket,
                                result,
                            });
                        }
                    });
                }
                move || abort.abort()
            },
        );
    }
    lifecycle
}
