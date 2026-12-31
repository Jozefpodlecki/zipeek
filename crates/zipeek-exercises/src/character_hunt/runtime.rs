use std::rc::Rc;

use super::*;

#[derive(Clone, PartialEq)]
pub struct HuntState {
    pub candidates: Rc<Vec<Candidate>>,
    pub difficulty: Difficulty,
    pub total_rounds: Option<u16>,
    pub round: u16,
    pub phase: HuntPhase,
    pub feedback: String,
    pub next_error: Option<HuntError>,
    pub hint: Option<HintFeedback>,
    pub consecutive_misses: u32,
    pub incorrect: Option<IncorrectFeedback>,
    revision: u64,
    pub revealed_words: u32,
    pub stats: HuntSessionStats,
}

pub enum HuntAction {
    Tap(usize),
    ShowHint,
    ClearHint(u64),
    ClearIncorrect(u64),
    RevealWord,
    NextRound(u64),
}

#[derive(Clone, PartialEq)]
pub enum HuntPhase {
    Preparing,
    Playing(CharacterHunt),
    Completed(CharacterHunt),
    Failed(HuntError),
}

#[derive(Clone, PartialEq)]
pub struct HintFeedback {
    pub revision: u64,
    pub manual: bool,
    pub indices: Vec<usize>,
}

#[derive(Clone, PartialEq)]
pub struct IncorrectFeedback {
    pub revision: u64,
    pub indices: Vec<usize>,
}

impl HuntState {
    pub fn board(&self) -> Option<&CharacterHunt> {
        match &self.phase {
            HuntPhase::Playing(board) | HuntPhase::Completed(board) => Some(board),
            _ => None,
        }
    }

    pub fn new(
        candidates: Vec<Candidate>,
        difficulty: Difficulty,
        total_rounds: Option<u16>,
        seed: u64,
    ) -> Self {
        let mut state = Self {
            candidates: Rc::new(candidates),
            difficulty,
            total_rounds,
            round: 1,
            phase: HuntPhase::Preparing,
            feedback: String::new(),
            next_error: None,
            hint: None,
            consecutive_misses: 0,
            incorrect: None,
            revision: 0,
            revealed_words: 0,
            stats: HuntSessionStats::default(),
        };
        state.generate_board(seed);
        state
    }

    pub fn is_last_round(&self) -> bool {
        self.total_rounds.is_some_and(|limit| self.round >= limit)
    }

    fn generate_board(&mut self, seed: u64) {
        match CharacterHunt::generate(&self.candidates, self.difficulty, seed) {
            Ok(board) => {
                self.phase = HuntPhase::Playing(board);
                self.feedback.clear();
            }
            Err(error) => {
                self.phase = HuntPhase::Failed(error);
                self.feedback.clear();
            }
        }
        self.hint = None;
        self.consecutive_misses = 0;
        self.incorrect = None;
    }
}

impl HuntState {
    pub fn transition(&self, action: HuntAction) -> Option<Self> {
        let mut next = self.clone();
        next.revision = next.revision.wrapping_add(1);
        let revision = next.revision;
        match action {
            HuntAction::Tap(index) => {
                next.hint = None;
                next.incorrect = None;

                let HuntPhase::Playing(board) = &mut next.phase else {
                    return None;
                };
                {
                    let mut attempted = board.selected.clone();
                    attempted.push(index);
                    match board.tap(index) {
                        Ok(TapResult::Found) => {
                            next.feedback = board
                                .completed_words()
                                .last()
                                .map(|word| match &word.meaning {
                                    Some(meaning) => format!("{} — {meaning}", word.hanzi),
                                    None => format!("Found {}", word.hanzi),
                                })
                                .unwrap_or_else(|| "Word found".to_owned());
                            next.consecutive_misses = 0;
                        }
                        Ok(TapResult::Incorrect) => {
                            next.incorrect = Some(IncorrectFeedback {
                                revision,
                                indices: attempted,
                            });
                            next.consecutive_misses = next.consecutive_misses.saturating_add(1);
                            next.feedback = "Not a word on this board. Try again.".to_owned();
                            if matches!(next.consecutive_misses, 3 | 5) {
                                if let Some(indices) = board.hint_indices() {
                                    next.hint = Some(HintFeedback {
                                        revision,
                                        manual: false,
                                        indices: if next.consecutive_misses == 3 {
                                            indices.into_iter().take(1).collect()
                                        } else {
                                            indices
                                        },
                                    });
                                }
                            }
                        }
                        Ok(TapResult::Selected) => {
                            next.feedback.clear();
                            if let Some(hint) = self.hint.as_ref().filter(|hint| {
                                hint.manual && hint.indices.starts_with(&board.selected)
                            }) {
                                next.hint = Some(hint.clone());
                            }
                        }
                        Ok(TapResult::Ignored) => return None,
                        Err(error) => {
                            next.feedback = format!("Character Hunt interaction failed: {error:?}");
                            return Some(next);
                        }
                    }
                    if board.complete() {
                        next.hint = None;
                        next.phase = HuntPhase::Completed(board.clone());
                    }
                }
            }
            HuntAction::ShowHint => {
                let HuntPhase::Playing(board) = &next.phase else {
                    return None;
                };
                if !board.selected.is_empty() {
                    return None;
                }
                next.hint = board.hint_indices().map(|indices| HintFeedback {
                    revision,
                    manual: true,
                    indices,
                });
            }
            HuntAction::ClearHint(revision) => {
                if next
                    .hint
                    .as_ref()
                    .is_some_and(|hint| hint.revision == revision)
                {
                    next.hint = None;
                } else {
                    return None;
                }
            }
            HuntAction::ClearIncorrect(revision) => {
                if next
                    .incorrect
                    .as_ref()
                    .is_some_and(|feedback| feedback.revision == revision)
                {
                    next.incorrect = None;
                } else {
                    return None;
                }
            }
            HuntAction::RevealWord => {
                if next.consecutive_misses < 7 {
                    return None;
                }
                if let HuntPhase::Playing(board) = &mut next.phase {
                    if let Some(word) = board.reveal_word() {
                        next.revealed_words = next.revealed_words.saturating_add(1);
                        next.consecutive_misses = 0;
                        next.hint = None;
                        next.incorrect = None;

                        next.feedback = format!("Revealed: {word}");
                        if board.complete() {
                            next.phase = HuntPhase::Completed(board.clone());
                        }
                    }
                }
            }
            HuntAction::NextRound(seed) => {
                if next.is_last_round() {
                    return None;
                }
                let HuntPhase::Completed(board) = &next.phase else {
                    return None;
                };
                let Some(stats) = next.stats.with_completed_round(board) else {
                    return None;
                };

                match CharacterHunt::generate(&next.candidates, next.difficulty, seed) {
                    Ok(new_board) => {
                        next.next_error = None;
                        next.stats = stats;
                        next.round = next.round.saturating_add(1);
                        next.phase = HuntPhase::Playing(new_board);
                        next.feedback.clear();

                        next.consecutive_misses = 0;
                        next.hint = None;
                        next.incorrect = None;
                    }
                    Err(error) => {
                        next.next_error = Some(error);
                    }
                }
            }
        }
        Some(next)
    }
}
