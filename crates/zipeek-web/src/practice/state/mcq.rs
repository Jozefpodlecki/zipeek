use zipeek_core::practice::FixedRounds;

use std::rc::Rc;
use yew::Reducible;
use zipeek_core::{
    WordId,
    practice::{ExerciseVariant, FixedProgress, NormalizedPracticeQuery, PracticeMode},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct McqKey {
    variant: ExerciseVariant,
    query: Vec<(String, String)>,
}

impl McqKey {
    pub fn new(variant: ExerciseVariant, query: &NormalizedPracticeQuery) -> Self {
        Self {
            variant,
            query: query.query_pairs(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct McqQuestion {
    pub key: McqKey,
    pub options: Vec<WordId>,
    pub correct: WordId,
    pub mode: PracticeMode,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct McqState {
    pub question: Option<McqQuestion>,
    pub selected: Option<usize>,
    pub correct: u64,
    pub first_attempt: u64,
    pub streak: u64,
    pub highest_streak: u64,
    pub mistakes: u64,
    pub progress: Option<FixedProgress>,
    pub started_at: Option<u64>,
    pub finished_at: Option<u64>,
    pub expected: Option<McqKey>,
    pub looped: bool,
}

pub(super) enum McqAction {
    Ready(McqQuestion, u64),
    Select(McqKey, usize),
    Advance(McqKey, McqKey, bool),
    Finish(McqKey, u64),
    Restart(McqKey),
}

impl Reducible for McqState {
    type Action = McqAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        match action {
            McqAction::Ready(question, now) => {
                if self.question.as_ref() == Some(&question) && self.expected.is_none() {
                    return self;
                }
                let continuing = self.expected.as_ref() == Some(&question.key);
                let progress = match question.mode {
                    PracticeMode::Fixed(rounds) => Some(if continuing {
                        self.progress.unwrap_or_else(|| FixedProgress::new(rounds))
                    } else {
                        FixedProgress::new(rounds)
                    }),
                    PracticeMode::Endless => None,
                };
                Self {
                    question: Some(question),
                    correct: if continuing { self.correct } else { 0 },
                    first_attempt: if continuing { self.first_attempt } else { 0 },
                    streak: if continuing { self.streak } else { 0 },
                    highest_streak: if continuing { self.highest_streak } else { 0 },
                    mistakes: if continuing { self.mistakes } else { 0 },
                    progress,
                    started_at: Some(if continuing {
                        self.started_at.unwrap_or(now)
                    } else {
                        now
                    }),
                    looped: continuing && self.looped,
                    ..Self::default()
                }
                .into()
            }
            McqAction::Select(key, index)
                if self.expected.is_none()
                    && self.selected.is_none()
                    && self.finished_at.is_none() =>
            {
                let Some(question) = self
                    .question
                    .as_ref()
                    .filter(|question| question.key == key)
                else {
                    return self;
                };
                let Some(id) = question.options.get(index) else {
                    return self;
                };
                let correct = *id == question.correct;
                let streak = if correct {
                    self.streak.saturating_add(1)
                } else {
                    0
                };
                Self {
                    selected: Some(index),
                    correct: self.correct.saturating_add(u64::from(correct)),
                    first_attempt: self.first_attempt.saturating_add(u64::from(correct)),
                    streak,
                    highest_streak: self.highest_streak.max(streak),
                    mistakes: self
                        .mistakes
                        .saturating_add(u64::from(!correct && self.progress.is_some())),
                    ..(*self).clone()
                }
                .into()
            }
            McqAction::Advance(key, next, looped)
                if self.expected.is_none()
                    && self.selected.is_some()
                    && self.finished_at.is_none()
                    && !self.is_last()
                    && self
                        .question
                        .as_ref()
                        .is_some_and(|question| question.key == key) =>
            {
                let mut progress = self.progress;
                if let Some(progress) = &mut progress {
                    progress.finish_round();
                }
                Self {
                    progress,
                    expected: Some(next),
                    looped,
                    ..(*self).clone()
                }
                .into()
            }
            McqAction::Finish(key, now)
                if self.selected.is_some()
                    && self.expected.is_none()
                    && self.finished_at.is_none()
                    && self.is_last()
                    && self
                        .question
                        .as_ref()
                        .is_some_and(|question| question.key == key) =>
            {
                let mut progress = self.progress;
                if let Some(progress) = &mut progress {
                    progress.finish_round();
                }
                Self {
                    progress,
                    finished_at: Some(now),
                    ..(*self).clone()
                }
                .into()
            }
            McqAction::Restart(next) if self.finished_at.is_some() => Self {
                expected: Some(next),
                ..Self::default()
            }
            .into(),
            _ => self,
        }
    }
}

impl McqState {
    pub fn is_last(&self) -> bool {
        self.progress.is_some_and(|mut progress| {
            progress.finish_round();
            progress.is_complete()
        })
    }
    pub fn elapsed_ms(&self) -> u64 {
        self.finished_at
            .zip(self.started_at)
            .map_or(0, |(end, start)| end.saturating_sub(start))
    }
}

