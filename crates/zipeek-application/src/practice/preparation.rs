use std::{fmt, rc::Rc};

use super::session::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct TransitionTicket(u64);

impl fmt::Display for TransitionTicket {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(formatter)
    }
}

pub fn active_step(saved: &PracticeSession) -> Option<&PracticeStep> {
    saved.current_step().filter(|_| !saved.is_completed())
}

pub fn same_preparation(current: &PracticeSession, desired: &PracticeSession) -> bool {
    if current.id != desired.id {
        return false;
    }
    match (active_step(current), active_step(desired)) {
        (None, None) => true,
        (Some(left), Some(right)) => {
            current
                .steps
                .iter()
                .take(current.current)
                .map(|step| (&step.id, &step.outcome))
                .eq(desired
                    .steps
                    .iter()
                    .take(desired.current)
                    .map(|step| (&step.id, &step.outcome)))
                && left.id == right.id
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
                && current.builder_sentences == desired.builder_sentences
                && current.material == desired.material
                && current.exercise_configurations.get(&left.configuration_id)
                    == desired.exercise_configurations.get(&right.configuration_id)
        }
        _ => false,
    }
}

pub fn waiting_for_generation(saved: &PracticeSession) -> bool {
    active_step(saved).is_some_and(|step| {
        matches!(
            step.readiness,
            ExerciseReadiness::NeedsGeneration
                | ExerciseReadiness::Queued
                | ExerciseReadiness::Generating
        )
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PreparationStatus {
    #[default]
    Empty,
    WaitingForGeneration,
    Preparing,
    Ready,
    Failed,
}

#[derive(Clone, PartialEq, Default)]
pub struct ExercisePreparation {
    ticket: TransitionTicket,
    desired: Option<Rc<PracticeSession>>,
    status: PreparationStatus,
}

impl ExercisePreparation {
    pub fn desired(&self) -> Option<&PracticeSession> {
        self.desired.as_deref()
    }

    pub fn ticket(&self) -> TransitionTicket {
        self.ticket
    }

    pub fn status(&self) -> PreparationStatus {
        self.status
    }

    pub fn request(&mut self, saved: Rc<PracticeSession>) -> bool {
        if self
            .desired()
            .is_some_and(|current| same_preparation(current, &saved))
        {
            self.desired = Some(saved);
            return false;
        }
        self.begin(saved);
        true
    }

    fn begin(&mut self, saved: Rc<PracticeSession>) {
        self.ticket = TransitionTicket(self.ticket.0.wrapping_add(1));
        self.status = if waiting_for_generation(&saved) {
            PreparationStatus::WaitingForGeneration
        } else {
            PreparationStatus::Preparing
        };
        self.desired = Some(saved);
    }

    pub fn cancel(&mut self) {
        self.ticket = TransitionTicket(self.ticket.0.wrapping_add(1));
        self.desired = None;
        self.status = PreparationStatus::Empty;
    }

    pub fn resolve(&mut self, ticket: TransitionTicket, succeeded: bool) -> bool {
        if self.ticket != ticket || self.status != PreparationStatus::Preparing {
            return false;
        }
        self.status = if succeeded {
            PreparationStatus::Ready
        } else {
            PreparationStatus::Failed
        };
        true
    }

    pub fn retry(&mut self) -> bool {
        if self.status != PreparationStatus::Failed {
            return false;
        }
        let Some(saved) = self.desired.clone() else {
            return false;
        };
        self.begin(saved);
        true
    }
}
