use crate::random::SimulationRng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LearnerMemory {
    confidence: u8,
    last_exposure_day: Option<usize>,
    exposures: usize,
    mistakes: usize,
}

impl Default for LearnerMemory {
    fn default() -> Self {
        Self {
            confidence: 18,
            last_exposure_day: None,
            exposures: 0,
            mistakes: 0,
        }
    }
}

impl LearnerMemory {
    pub fn confidence_on(&self, day: usize) -> u8 {
        let elapsed_days = self
            .last_exposure_day
            .map(|last| day.saturating_sub(last))
            .unwrap_or(0);
        let decay = elapsed_days.saturating_mul(4).min(100) as u8;
        self.confidence.saturating_sub(decay)
    }

    pub fn practice(&mut self, day: usize, rng: &mut SimulationRng) -> bool {
        let correct = rng.range(100) < u64::from(self.confidence_on(day));
        self.observe(day, correct);
        correct
    }

    pub fn observe(&mut self, day: usize, correct: bool) {
        let confidence = self.confidence_on(day);
        self.confidence = if correct {
            confidence.saturating_add(19).min(95)
        } else {
            self.mistakes += 1;
            confidence.saturating_sub(7).max(12)
        };
        self.exposures += 1;
        self.last_exposure_day = Some(day);
    }

    #[cfg(test)]
    pub fn exposures(&self) -> usize {
        self.exposures
    }

    #[cfg(test)]
    pub fn mistakes(&self) -> usize {
        self.mistakes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::random::RandomDomain;

    #[test]
    fn elapsed_time_decays_familiarity() {
        let mut memory = LearnerMemory::default();
        memory.observe(2, true);
        assert!(memory.confidence_on(2) > memory.confidence_on(7));
        assert_eq!(memory.exposures(), 1);
    }

    #[test]
    fn success_and_failure_update_memory_differently() {
        let mut learned = LearnerMemory::default();
        let mut missed = LearnerMemory::default();
        learned.observe(1, true);
        missed.observe(1, false);
        assert!(learned.confidence_on(1) > missed.confidence_on(1));
        assert_eq!(missed.mistakes(), 1);
    }

    #[test]
    fn rehearsals_are_repeatable_with_the_same_seed() {
        let simulate = || {
            let mut memory = LearnerMemory::default();
            let mut rng = SimulationRng::seeded(42, RandomDomain::Recognition);
            (0..8)
                .map(|day| memory.practice(day, &mut rng))
                .collect::<Vec<_>>()
        };
        assert_eq!(simulate(), simulate());
    }
}
