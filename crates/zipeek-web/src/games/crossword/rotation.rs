use std::cmp::Reverse;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use zipeek_exercises::crossword::{Crossword, CrosswordWord};

pub(super) const HISTORY_KEY: &str = "zipeek.crosswords.rotation.v1";
const MAX_WORDS: usize = 100;
const MAX_GAMES: usize = 10;
const CANDIDATE_COUNT: u64 = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CrosswordRotation {
    words: Vec<WordUsage>,
    games: Vec<RecentGame>,
    next_sequence: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct WordUsage {
    answer: String,
    last_used: u64,
    times_used: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RecentGame {
    session_id: String,
    answers: Vec<String>,
}

fn answers(game: &Crossword) -> Vec<String> {
    game.clues()
        .iter()
        .map(|clue| clue.answer.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl CrosswordRotation {
    pub(super) fn valid(&self) -> bool {
        self.words.len() <= MAX_WORDS
            && self.games.len() <= MAX_GAMES
            && self.words.iter().all(|word| {
                (2..=5).contains(&word.answer.chars().count())
                    && word
                        .answer
                        .chars()
                        .all(|ch| ('\u{3400}'..='\u{9fff}').contains(&ch))
                    && word.last_used <= self.next_sequence
                    && word.times_used > 0
            })
            && self
                .words
                .iter()
                .map(|word| &word.answer)
                .collect::<BTreeSet<_>>()
                .len()
                == self.words.len()
            && self.games.iter().all(|game| {
                game.session_id.len() == 36
                    && game.answers.len() <= 128
                    && game.answers.iter().all(|answer| answer.len() <= 20)
            })
            && self
                .games
                .iter()
                .map(|game| &game.session_id)
                .collect::<BTreeSet<_>>()
                .len()
                == self.games.len()
    }

    fn candidate_score(&self, game: &Crossword) -> i64 {
        let candidate = answers(game);
        let candidate_set: BTreeSet<_> = candidate.iter().collect();
        let mut score = game.clues().len() as i64 * 12 + game.intersection_count() as i64 * 2;
        for answer in &candidate {
            if let Some(entry) = self.words.iter().find(|entry| entry.answer == *answer) {
                let age = self.next_sequence.saturating_sub(entry.last_used);
                score += (age.min(20) as i64) * 3 - 80;
                score -= i64::from(entry.times_used.min(10)) * 2;
            } else {
                score += 110;
            }
        }
        for (index, recent) in self.games.iter().enumerate() {
            let overlap = recent
                .answers
                .iter()
                .filter(|answer| candidate_set.contains(answer))
                .count();
            score -= overlap as i64 * (50 / (index as i64 + 1));
            if candidate == recent.answers {
                score -= 2000;
            }
        }
        score
    }

    pub(super) fn generate(&self, seed: u64, vocabulary: &[CrosswordWord]) -> Option<Crossword> {
        (0..CANDIDATE_COUNT)
            .map(|retry| Crossword::generated(seed.wrapping_add(retry), vocabulary.to_vec()))
            .filter(Crossword::meets_quality_floor)
            .max_by_key(|game| self.candidate_score(game))
    }

    pub(super) fn record(&mut self, session_id: &str, game: &Crossword) -> bool {
        self.record_answers(session_id, answers(game))
    }

    fn record_answers(&mut self, session_id: &str, selected: Vec<String>) -> bool {
        if selected.is_empty()
            || self
                .games
                .iter()
                .any(|recent| recent.session_id == session_id)
        {
            return false;
        }
        for answer in &selected {
            self.next_sequence = self.next_sequence.saturating_add(1);
            if let Some(entry) = self.words.iter_mut().find(|entry| entry.answer == *answer) {
                entry.last_used = self.next_sequence;
                entry.times_used = entry.times_used.saturating_add(1);
            } else {
                self.words.push(WordUsage {
                    answer: answer.clone(),
                    last_used: self.next_sequence,
                    times_used: 1,
                });
            }
        }
        self.words
            .sort_by_key(|entry| Reverse(entry.last_used));
        self.words.truncate(MAX_WORDS);
        self.games.insert(
            0,
            RecentGame {
                session_id: session_id.to_owned(),
                answers: selected,
            },
        );
        self.games.truncate(MAX_GAMES);
        true
    }
}

