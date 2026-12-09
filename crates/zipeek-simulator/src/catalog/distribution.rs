use crate::error::ScenarioConfigError;
use super::{ActivityPolicy, EXERCISES, Exercise, GAMES, Game};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityDistribution {
    pub exercises: [u16; EXERCISES.len()],
    pub games: [u16; GAMES.len()],
}

impl Default for ActivityDistribution {
    fn default() -> Self {
        Self {
            exercises: [10; EXERCISES.len()],
            games: [10; GAMES.len()],
        }
    }
}

impl ActivityDistribution {
    pub fn validate(&self) -> Result<(), ScenarioConfigError> {
        if self.exercises.iter().all(|weight| *weight == 0) {
            return Err(ScenarioConfigError::NoPracticeActivities);
        }
        Ok(())
    }

    pub fn choose_exercise(&self, next: u64) -> Exercise {
        let index = weighted_index(&self.exercises, next).unwrap_or(0);
        EXERCISES[index]
    }

    pub fn choose_game(&self, next: u64) -> Option<Game> {
        weighted_index(&self.games, next).map(|index| GAMES[index])
    }

    pub fn recognition_weight(&self) -> u64 {
        EXERCISES
            .iter()
            .zip(self.exercises.iter())
            .filter(|(exercise, _)| exercise.can_credit_recognition())
            .map(|(_, weight)| u64::from(*weight))
            .sum()
    }

    pub fn supports<P: ActivityPolicy>(&self) -> bool {
        EXERCISES
            .iter()
            .zip(self.exercises.iter())
            .any(|(exercise, weight)| *weight > 0 && P::supports(*exercise))
    }

    pub fn choose_for<P: ActivityPolicy>(&self, next: u64) -> Option<Exercise> {
        let total: u64 = EXERCISES
            .iter()
            .zip(self.exercises.iter())
            .filter(|(exercise, _)| P::supports(**exercise))
            .map(|(_, weight)| u64::from(*weight))
            .sum();
        if total == 0 {
            return None;
        }
        let mut draw = next % total;
        for (exercise, weight) in EXERCISES.iter().zip(self.exercises.iter()) {
            if !P::supports(*exercise) {
                continue;
            }
            if draw < u64::from(*weight) {
                return Some(*exercise);
            }
            draw -= u64::from(*weight);
        }
        None
    }

    pub fn choose_recognition(&self, next: u64) -> Exercise {
        let total = self.recognition_weight();
        let mut draw = next % total.max(1);
        for (exercise, weight) in EXERCISES.iter().zip(self.exercises.iter()) {
            if !exercise.can_credit_recognition() {
                continue;
            }
            if draw < u64::from(*weight) {
                return *exercise;
            }
            draw -= u64::from(*weight);
        }
        Exercise::Matching
    }
}

fn weighted_index<const N: usize>(weights: &[u16; N], next: u64) -> Option<usize> {
    let total: u64 = weights.iter().map(|value| u64::from(*value)).sum();
    if total == 0 {
        return None;
    }
    let mut draw = next % total;
    for (index, weight) in weights.iter().enumerate() {
        if draw < u64::from(*weight) {
            return Some(index);
        }
        draw -= u64::from(*weight);
    }
    None
}
