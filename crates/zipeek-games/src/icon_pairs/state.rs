use std::rc::Rc;
use yew::Reducible;

use super::config::{ConfigAction, GameConfig};
use super::round::{Candidate, Round, Tile};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundResult {
    pub words: Vec<String>,
    pub matched_pairs: usize,
    pub pair_attempts: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecordingSnapshot {
    pub active: bool,
    pub round_key: Option<String>,
    pub result: Option<RoundResult>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Totals {
    pub rounds: usize,
    pub matched: usize,
    pub attempts: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardIdentity {
    session: u64,
    round: usize,
}

#[derive(Clone, PartialEq)]
pub struct Session {
    pub config: GameConfig,
    pool: Rc<Vec<Candidate>>,
    pub round: Round,
    seed: u64,
    completed: Totals,
    identity: u64,
}

impl Session {
    pub fn board_identity(&self) -> BoardIdentity {
        BoardIdentity {
            session: self.identity,
            round: self.completed.rounds,
        }
    }

    pub fn result(&self) -> Option<RoundResult> {
        self.round.complete().then(|| RoundResult {
            words: self
                .round
                .words()
                .iter()
                .map(|word| word.association.hanzi.to_owned())
                .collect(),
            matched_pairs: self.round.matched_count(),
            pair_attempts: self.round.attempts(),
        })
    }

    pub fn totals(&self) -> Totals {
        let mut result = self.completed.clone();
        result.rounds += if self.round.complete() { 1 } else { 0 };
        result.matched += self.round.matched_count();
        result.attempts += self.round.attempts();
        result
    }

    pub fn round_number(&self) -> usize {
        self.completed.rounds + 1
    }

    pub fn last_round(&self) -> bool {
        self.config
            .rounds
            .limit()
            .is_some_and(|limit| self.round_number() >= limit)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Destination {
    Setup,
    Exit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SetupError {
    NoBoard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Termination {
    Completed,
    Manual,
    NoBoard,
}

#[derive(Clone, PartialEq)]
pub enum Phase {
    Setup(Option<SetupError>),
    Playing(Session),
    Confirm(Session, Destination),
    Finished(Session, Termination),
}

#[derive(Clone, PartialEq)]
pub struct State {
    pub config: GameConfig,
    pub phase: Phase,
    seed: u64,
    identity: u64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            config: GameConfig::default(),
            phase: Phase::Setup(None),
            seed: 17,
            identity: 0,
        }
    }
}

impl State {
    pub fn recording(&self) -> RecordingSnapshot {
        match &self.phase {
            Phase::Playing(session) | Phase::Confirm(session, _) => RecordingSnapshot {
                active: true,
                round_key: Some(format!("{:?}", session.board_identity())),
                result: session.result(),
            },
            Phase::Finished(session, _) => {
                let result = session.result();
                RecordingSnapshot {
                    active: result.is_some(),
                    round_key: Some(format!("{:?}", session.board_identity())),
                    result,
                }
            }
            Phase::Setup(_) => RecordingSnapshot::default(),
        }
    }
}

pub enum Action {
    Configure(ConfigAction),
    Start {
        config: GameConfig,
        pool: Rc<Vec<Candidate>>,
    },
    Select(BoardIdentity, Tile),
    ClearIncorrect(BoardIdentity, u64),
    Next(BoardIdentity),
    Finish(BoardIdentity),
    RequestLeave(Destination),
    CancelLeave,
    Setup,
}

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            Action::Configure(action) if matches!(next.phase, Phase::Setup(_)) => {
                next.config.apply(action);
                next.phase = Phase::Setup(None);
            }
            Action::Start { config, pool }
                if matches!(next.phase, Phase::Setup(_)) && config == next.config =>
            {
                next.seed = next.seed.wrapping_add(0x9e37_79b9);
                if let Some(round) = Round::new(&pool, config.pairs.count(), next.seed) {
                    next.identity = next.identity.wrapping_add(1);
                    next.phase = Phase::Playing(Session {
                        config,
                        pool,
                        round,
                        seed: next.seed,
                        completed: Totals::default(),
                        identity: next.identity,
                    });
                } else {
                    next.phase = Phase::Setup(Some(SetupError::NoBoard));
                }
            }
            Action::Select(identity, tile) => {
                if let Phase::Playing(session) = &mut next.phase
                    && session.board_identity() == identity
                {
                    session.round.choose(tile);
                }
            }
            Action::ClearIncorrect(identity, revision) => {
                if let Phase::Playing(session) | Phase::Confirm(session, _) = &mut next.phase
                    && session.board_identity() == identity
                {
                    session.round.clear_incorrect(revision);
                }
            }
            Action::Next(identity) => {
                if let Phase::Playing(session) = &mut next.phase
                    && session.board_identity() == identity
                    && session.round.complete()
                {
                    if session.last_round() {
                        next.phase = Phase::Finished(session.clone(), Termination::Completed);
                    } else {
                        let seed = session.seed.wrapping_add(0x9e37_79b9);
                        if let Some(round) =
                            Round::new(&session.pool, session.config.pairs.count(), seed)
                        {
                            session.completed = session.totals();
                            session.seed = seed;
                            session.round = round;
                        } else {
                            next.phase = Phase::Finished(session.clone(), Termination::NoBoard);
                        }
                    }
                }
            }
            Action::Finish(identity) => {
                if let Phase::Playing(session) = &next.phase
                    && session.board_identity() == identity
                {
                    next.phase = Phase::Finished(session.clone(), Termination::Manual);
                }
            }
            Action::RequestLeave(destination) => {
                if let Phase::Playing(session) = &next.phase {
                    next.phase = Phase::Confirm(session.clone(), destination);
                }
            }
            Action::CancelLeave => {
                if let Phase::Confirm(session, _) = &next.phase {
                    next.phase = Phase::Playing(session.clone());
                }
            }
            Action::Setup => next.phase = Phase::Setup(None),
            _ => {}
        }
        Rc::new(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon_pairs::config::RoundLimit;
    use crate::icon_pairs::round::candidates;

    #[test]
    fn finite_round_records_once_and_finishes() {
        let mut state = Rc::new(State::default());
        state = state.reduce(Action::Configure(ConfigAction::Rounds(RoundLimit::One)));
        let config = state.config;
        state = state.reduce(Action::Start {
            config,
            pool: Rc::new(candidates(&[], config.source)),
        });
        let Phase::Playing(session) = &state.phase else {
            panic!("expected board")
        };
        let identity = session.board_identity();
        let count = session.round.words().len();
        for word_index in 0..count {
            for icon in [true, false] {
                state = state.reduce(Action::Select(identity, Tile { word_index, icon }));
            }
        }
        let recorded = state.recording();
        assert_eq!(recorded.result.as_ref().unwrap().matched_pairs, count);
        state = state.reduce(Action::Next(identity));
        assert!(matches!(
            state.phase,
            Phase::Finished(_, Termination::Completed)
        ));
        assert_eq!(recorded, state.recording());
    }
}
