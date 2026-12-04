use crate::error::{ScenarioBuildError, ScenarioConfigError};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageDistribution([u8; 7]);

impl StageDistribution {
    pub fn new(weights: [u8; 7]) -> Result<Self, ScenarioConfigError> {
        let total = weights.iter().map(|weight| u16::from(*weight)).sum::<u16>();
        if total != 100 {
            return Err(ScenarioConfigError::InvalidStageTotal { total });
        }
        Ok(Self(weights))
    }

    pub fn allocate(self, count: usize) -> [usize; 7] {
        let mut result = [0; 7];
        let mut fractional = [(0_usize, 0_usize); 7];
        let mut allocated = 0;
        for (stage, weight) in self.0.into_iter().enumerate() {
            let numerator = (count as u128) * u128::from(weight);
            result[stage] = (numerator / 100) as usize;
            fractional[stage] = (stage, (numerator % 100) as usize);
            allocated += result[stage];
        }
        fractional.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        for (stage, _) in fractional.into_iter().take(count - allocated) {
            result[stage] += 1;
        }
        result
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageAllocation([usize; 7]);

impl StageAllocation {
    pub fn new(count: usize, weights: StageDistribution) -> Self {
        Self(weights.allocate(count))
    }

    pub fn from_counts(counts: [usize; 7]) -> Self {
        Self(counts)
    }

    pub fn counts(self) -> [usize; 7] {
        self.0
    }

    pub fn stage_for(self, index: usize) -> Result<usize, ScenarioBuildError> {
        let mut boundary = 0;
        for (stage, amount) in self.0.into_iter().enumerate() {
            boundary += amount;
            if index < boundary {
                return Ok(stage + 1);
            }
        }
        Err(ScenarioBuildError::InvalidStageAllocation { index })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_remainder_preserves_total_and_tie_order() {
        let distribution = StageDistribution::new([15, 15, 15, 15, 15, 15, 10]).unwrap();
        assert_eq!(distribution.allocate(3), [1, 1, 1, 0, 0, 0, 0]);
        for count in [0, 1, 3, 7, 101, 10_000, usize::MAX] {
            assert_eq!(distribution.allocate(count).iter().sum::<usize>(), count);
        }
    }

    #[test]
    fn invalid_total_is_rejected() {
        assert_eq!(
            StageDistribution::new([20; 7]),
            Err(ScenarioConfigError::InvalidStageTotal { total: 140 })
        );
    }

    #[test]
    fn out_of_range_stage_is_an_error() {
        let allocation =
            StageAllocation::new(2, StageDistribution::new([50, 50, 0, 0, 0, 0, 0]).unwrap());
        assert_eq!(allocation.stage_for(0), Ok(1));
        assert_eq!(allocation.stage_for(1), Ok(2));
        assert_eq!(
            allocation.stage_for(2),
            Err(ScenarioBuildError::InvalidStageAllocation { index: 2 })
        );
    }
}
