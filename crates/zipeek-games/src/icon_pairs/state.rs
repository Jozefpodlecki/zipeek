use std::rc::Rc;
use yew::Reducible;

use super::config::{ConfigAction, GameConfig};
use super::round::{Candidate, HistoryEntry, Outcome, Round, Selection, Tile};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PairResult {
    pub hanzi: String,
    pub pinyin: String,
    pub icon_key: String,
    pub dictionary_id: Option<i32>,
    pub outcome: Outcome,
    pub mistakes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RoundResult {
    pub pairs: Vec<PairResult>,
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
    pub assisted: usize,
    pub failed: usize,
    pub attempts: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardIdentity {
    session: u64,
    round: usize,
}

#[derive(Clone, Default)]
pub struct RunHistory(Rc<Vec<HistoryEntry>>);

impl PartialEq for RunHistory {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl RunHistory {
    pub fn entries(&self) -> &[HistoryEntry] {
        self.0.as_slice()
    }

    fn append(&mut self, entries: Vec<HistoryEntry>) {
        if !entries.is_empty() {
            Rc::make_mut(&mut self.0).extend(entries);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RoundKind {
    Regular,
    Review,
}

#[derive(Clone, PartialEq)]
pub struct Session {
    pub config: GameConfig,
    pool: Rc<Vec<Candidate>>,
    pub round: Round,
    history: RunHistory,
    seed: u64,
    completed: Totals,
    completed_regular: usize,
    kind: RoundKind,
    identity: u64,
}

impl Session {
    pub fn previous_history(&self) -> RunHistory {
        self.history.clone()
    }

    pub fn board_identity(&self) -> BoardIdentity {
        BoardIdentity {
            session: self.identity,
            round: self.completed.rounds,
        }
    }

    pub fn result(&self) -> Option<RoundResult> {
        self.round.complete().then(|| RoundResult {
            pairs: self
                .round
                .history()
                .into_iter()
                .map(|entry| PairResult {
                    hanzi: entry.candidate.association.hanzi.to_owned(),
                    pinyin: entry.candidate.reading,
                    icon_key: entry.candidate.association.icon_key.to_owned(),
                    dictionary_id: entry
                        .candidate
                        .dictionary
                        .as_ref()
                        .map(|word| word.id.as_i32()),
                    outcome: entry.outcome,
                    mistakes: entry.mistakes,
                })
                .collect(),
        })
    }

    pub fn totals(&self) -> Totals {
        let mut result = self.completed.clone();
        result.rounds += if self.round.complete() { 1 } else { 0 };
        for outcome in self.round.outcomes() {
            match outcome {
                Outcome::Matched => result.matched += 1,
                Outcome::Assisted => {
                    result.matched += 1;
                    result.assisted += 1;
                }
                Outcome::Failed => result.failed += 1,
            }
        }
        result.attempts += self.round.attempts();
        result
    }

    pub fn round_number(&self) -> usize {
        self.completed.rounds + 1
    }

    pub fn is_review(&self) -> bool {
        self.kind == RoundKind::Review
    }

    pub fn can_review(&self) -> bool {
        self.round.can_review(self.config)
    }

    pub fn last_round(&self) -> bool {
        let regular = self.completed_regular + usize::from(!self.is_review());
        self.config
            .rounds
            .limit()
            .is_some_and(|limit| regular >= limit)
    }

    fn advance(&mut self, round: Round, seed: u64, kind: RoundKind) {
        self.history.append(self.round.history());
        self.completed = self.totals();
        if !self.is_review() {
            self.completed_regular += 1;
        }
        self.seed = seed;
        self.round = round;
        self.kind = kind;
    }

    fn start_review(&mut self) -> bool {
        let seed = self.seed.wrapping_add(0x9e37_79b9);
        let Some(round) = self.round.review(&self.pool, seed, self.config) else {
            return false;
        };
        self.advance(round, seed, RoundKind::Review);
        true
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
    Review(BoardIdentity),
    Finish(BoardIdentity),
    RequestLeave(Destination),
    CancelLeave,
    Setup,
}

impl Reducible for State {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        let valid = match (&self.phase, &action) {
            (Phase::Setup(_), Action::Configure(_)) => true,
            (Phase::Setup(_), Action::Start { config, .. }) => *config == self.config,
            (Phase::Playing(session), Action::Select(identity, tile)) => {
                session.board_identity() == *identity
                    && tile.word_index < session.round.words().len()
            }
            (
                Phase::Playing(session) | Phase::Confirm(session, _),
                Action::ClearIncorrect(identity, revision),
            ) => {
                session.board_identity() == *identity
                    && matches!(session.round.selection(), Selection::Incorrect { revision: current, .. } if current == *revision)
            }
            (Phase::Playing(session), Action::Next(identity)) => {
                session.board_identity() == *identity && session.round.complete()
            }
            (Phase::Playing(session) | Phase::Finished(session, _), Action::Review(identity)) => {
                session.board_identity() == *identity && session.can_review()
            }
            (Phase::Playing(session), Action::Finish(identity)) => {
                session.board_identity() == *identity
            }
            (Phase::Playing(_), Action::RequestLeave(_)) => true,
            (Phase::Confirm(_, _), Action::CancelLeave) => true,
            (Phase::Confirm(_, Destination::Setup) | Phase::Finished(_, _), Action::Setup) => true,
            _ => false,
        };
        if !valid {
            return self;
        }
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
                if let Some(round) = Round::new(&pool, config.pairs.count(), next.seed, config) {
                    next.identity = next.identity.wrapping_add(1);
                    next.phase = Phase::Playing(Session {
                        config,
                        pool,
                        round,
                        history: RunHistory::default(),
                        seed: next.seed,
                        completed: Totals::default(),
                        completed_regular: 0,
                        kind: RoundKind::Regular,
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
                        if let Some(round) = Round::new(
                            &session.pool,
                            session.config.pairs.count(),
                            seed,
                            session.config,
                        ) {
                            session.advance(round, seed, RoundKind::Regular);
                        } else {
                            next.phase = Phase::Finished(session.clone(), Termination::NoBoard);
                        }
                    }
                }
            }
            Action::Review(identity) => {
                if let Phase::Playing(session) | Phase::Finished(session, _) = &next.phase
                    && session.board_identity() == identity
                {
                    let mut session = session.clone();
                    if session.start_review() {
                        next.phase = Phase::Playing(session);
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
        if next == *self { self } else { Rc::new(next) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icon_pairs::config::RoundLimit;
    use crate::icon_pairs::round::{Outcome, candidates};

    #[test]
    fn invalid_actions_preserve_state_identity() {
        let state = Rc::new(State::default());
        let identity = BoardIdentity {
            session: 0,
            round: 0,
        };
        let next = state.clone().reduce(Action::Next(identity));
        assert!(Rc::ptr_eq(&state, &next));
        let next = state.clone().reduce(Action::Setup);
        assert!(Rc::ptr_eq(&state, &next));
    }

    #[test]
    fn appended_history_preserves_earlier_snapshot() {
        let candidate = candidates(&[], GameConfig::default().source)
            .into_iter()
            .next()
            .unwrap();
        let mut history = RunHistory::default();
        let previous = history.clone();
        assert!(previous == history);
        history.append(vec![HistoryEntry {
            candidate,
            outcome: Outcome::Matched,
            mistakes: 0,
        }]);
        assert!(previous != history);
        assert!(previous.entries().is_empty());
        assert_eq!(history.entries().len(), 1);
        assert!(history == history.clone());
    }

    #[test]
    fn review_preserves_failed_history_and_regular_round_quota() {
        use crate::icon_pairs::config::{Assistance, MistakeLimit};

        let config = GameConfig {
            rounds: RoundLimit::One,
            mistake_limit: MistakeLimit::One,
            assistance: Assistance::Fail,
            ..GameConfig::default()
        };
        let mut state = Rc::new(State {
            config,
            ..State::default()
        });
        state = state.reduce(Action::Start {
            config,
            pool: Rc::new(candidates(&[], config.source)),
        });
        let Phase::Playing(session) = &state.phase else {
            panic!("expected board")
        };
        let identity = session.board_identity();
        let count = session.round.words().len();
        let failed = session.round.words()[0].clone();
        for tile in [
            Tile {
                word_index: 0,
                icon: true,
            },
            Tile {
                word_index: 1,
                icon: false,
            },
        ] {
            state = state.reduce(Action::Select(identity, tile));
        }
        for word_index in 1..count {
            for icon in [true, false] {
                state = state.reduce(Action::Select(identity, Tile { word_index, icon }));
            }
        }
        let recorded = state.recording().result.unwrap();
        assert_eq!(recorded.pairs.len(), count);
        assert_eq!(recorded.pairs[0].hanzi, failed.association.hanzi);
        assert_eq!(recorded.pairs[0].outcome, Outcome::Failed);
        assert_eq!(recorded.pairs[0].mistakes, 1);
        state = state.reduce(Action::Review(identity));
        let Phase::Playing(session) = &state.phase else {
            panic!("expected review board")
        };
        assert!(session.is_review());
        assert!(session.last_round());
        assert_eq!(session.completed_regular, 1);
        assert!(session.round.words().contains(&failed));
        assert_eq!(session.totals().failed, 1);
        assert!(
            session
                .history
                .entries()
                .iter()
                .any(|entry| { entry.candidate == failed && entry.outcome == Outcome::Failed })
        );
    }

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
        let result = recorded.result.as_ref().unwrap();
        assert_eq!(result.pairs.len(), count);
        assert!(
            result
                .pairs
                .iter()
                .all(|pair| { pair.outcome == Outcome::Matched && pair.mistakes == 0 })
        );
        state = state.reduce(Action::Next(identity));
        assert!(matches!(
            state.phase,
            Phase::Finished(_, Termination::Completed)
        ));
        assert_eq!(recorded, state.recording());
    }
}
