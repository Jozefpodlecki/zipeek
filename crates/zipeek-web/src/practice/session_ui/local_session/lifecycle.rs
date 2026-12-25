use crate::platform::service_hooks::use_database_service;
use std::rc::Rc;
use zipeek_services::{database::DatabaseService, learning::LearningHistoryRepository};

use futures::future::{AbortHandle, Abortable};
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::practice::session_ui::preparation::*;
use zipeek_application::practice::session::PracticeSession;
use zipeek_plugin_web::contexts::dictionary::use_dictionary;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_plugin_web::practice::repository::use_practice_repository;
use zipeek_services::dictionary::Database;
use zipeek_services::practice::PracticeRepository;
use zipeek_services::speech::SpeechService;

pub use zipeek_application::practice::TransitionTicket;
use zipeek_application::practice::*;

#[derive(Clone, PartialEq)]
pub struct SessionPresentation {
    pub saved: Rc<PracticeSession>,
    pub prepared: PreparedExercise,
    ticket: TransitionTicket,
}

impl SessionPresentation {
    pub fn key(&self) -> String {
        format!("{}:{}:{}", self.saved.id, self.saved.current, self.ticket)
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
        database: &Database,
        repository: &PracticeRepository,
        speech: &SpeechService,
        personal: &DatabaseService,
    ) -> Result<PreparedExercise, PreparationFailure> {
        PreparationRequest::from_session(&self.saved, database)
            .map_err(PreparationFailure::from)?
            .prepare(
                repository,
                speech,
                &LearningHistoryRepository::new(personal.clone()),
            )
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
    preparation: ExercisePreparation,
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
            .preparation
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
        if !self.preparation.request(Rc::clone(&saved)) {
            self.phase.refresh(&saved);
            return;
        }
        self.begin(saved);
    }

    fn begin(&mut self, saved: Rc<PracticeSession>) {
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
                _ => self.preparation.ticket(),
            };
            self.phase = Phase::WaitingForGeneration(SessionPresentation {
                saved,
                prepared: PreparedExercise::Inactive,
                ticket,
            });
        } else {
            self.phase = Phase::Preparing {
                task: PreparationTask {
                    ticket: self.preparation.ticket(),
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
                next.preparation.cancel();
                next.phase = Phase::Empty;
            }
            LifecycleAction::Resolved { ticket, result } => {
                let Phase::Preparing { task, outgoing } = &next.phase else {
                    return self;
                };
                if !next.preparation.resolve(ticket, result.is_ok()) {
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
                let saved = Rc::clone(&task.saved);
                if next.preparation.retry() {
                    next.begin(saved);
                }
            }
        }
        Rc::new(next)
    }
}

#[hook]
pub fn use_exercise_lifecycle(
    desired: Option<Rc<PracticeSession>>,
) -> UseReducerHandle<ExerciseLifecycle> {
    let database = use_dictionary()
        .database()
        .expect("Ready dictionary required");
    let repository = use_practice_repository();
    let personal = use_database_service();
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
            (ticket, database, repository, speech, personal),
            move |(_, database, repository, speech, personal)| {
                let (abort, registration) = AbortHandle::new_pair();
                if let Some(task) = task {
                    let database = database.clone();
                    let repository = repository.clone();
                    let speech = speech.clone();
                    let personal = personal.clone();
                    spawn_local(async move {
                        if let Ok(result) = Abortable::new(
                            task.prepare(&database, &repository, &speech, &personal),
                            registration,
                        )
                        .await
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
