use std::{collections::BTreeSet, rc::Rc};
use yew::Reducible;
use zipeek_core::{
    Hsk3Level, HskLevel, HskSystem, WordId,
    practice::{
        FixedRounds, NormalizedPracticeQuery, PracticeFilter, PracticeMode, SeedDisposition,
    },
};

#[derive(Clone, PartialEq)]
pub(crate) struct SetupState {
    pub level: HskLevel,
    pub fixed: bool,
    pub rounds: FixedRounds,
}

pub(crate) enum SetupAction {
    System(HskSystem),
    Level(HskLevel),
    SelectHsk(HskLevel),
    Fixed(bool),
    Rounds(FixedRounds),
}

impl Default for SetupState {
    fn default() -> Self {
        Self {
            level: HskLevel::Hsk3(Hsk3Level::One),
            fixed: false,
            rounds: FixedRounds::Ten,
        }
    }
}

impl SetupState {
    pub fn query(&self, exclusions: BTreeSet<WordId>) -> NormalizedPracticeQuery {
        NormalizedPracticeQuery {
            mode: if self.fixed {
                PracticeMode::Fixed(self.rounds)
            } else {
                PracticeMode::Endless
            },
            filter: PracticeFilter {
                level: self.level,
                part_of_speech: Vec::new(),
            },
            exclusions,
            word_set: None,
            dictionary_source: None,
            offset: 0,
            seed: SeedDisposition::Unseeded,
            warnings: Vec::new(),
        }
    }
}

impl Reducible for SetupState {
    type Action = SetupAction;
    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            SetupAction::System(system) => {
                next.level =
                    HskLevel::try_from((system, self.level.as_i32())).unwrap_or(system.levels()[0]);
            }
            SetupAction::Level(level) if level.system() == self.level.system() => {
                next.level = level
            }
            SetupAction::Level(_) => return self,
            SetupAction::SelectHsk(level) => next.level = level,
            SetupAction::Fixed(value) => next.fixed = value,
            SetupAction::Rounds(value) => next.rounds = value,
        }
        next.into()
    }
}

