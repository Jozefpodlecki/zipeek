use rand::{Rng, RngExt, SeedableRng, rngs::ChaCha8Rng};

use crate::games::RandomDraws;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RandomDomain {
    Timeline,
    Recognition,
    Games,
    RepeatedPractice,
}

impl RandomDomain {
    const fn salt(self) -> u64 {
        match self {
            Self::Timeline => 0x7cf3_c4ee_26a9_41e1,
            Self::Recognition => 0x1dc4_953e_713a_a6b5,
            Self::Games => 0xf891_152d_e910_348b,
            Self::RepeatedPractice => 0x9374_19e5_0b2d_86c1,
        }
    }
}

pub struct SimulationRng(ChaCha8Rng);

impl SimulationRng {
    pub fn seeded(seed: u64, domain: RandomDomain) -> Self {
        Self(ChaCha8Rng::seed_from_u64(seed ^ domain.salt()))
    }

    pub fn next(&mut self) -> u64 {
        self.0.next_u64()
    }

    pub fn bound(&mut self, upper: usize) -> usize {
        if upper == 0 {
            return 0;
        }
        self.0.random_range(0..upper)
    }

    pub fn range(&mut self, upper: u64) -> u64 {
        if upper == 0 {
            return 0;
        }
        self.0.random_range(0..upper)
    }
}

impl RandomDraws for SimulationRng {
    fn range(&mut self, upper: u64) -> u64 {
        SimulationRng::range(self, upper)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_streams_repeat_independently() {
        for domain in [
            RandomDomain::Timeline,
            RandomDomain::Recognition,
            RandomDomain::Games,
        ] {
            let mut first = SimulationRng::seeded(42, domain);
            let mut second = SimulationRng::seeded(42, domain);
            assert_eq!(
                (0..32).map(|_| first.next()).collect::<Vec<_>>(),
                (0..32).map(|_| second.next()).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn domains_do_not_share_the_same_sequence() {
        let a = SimulationRng::seeded(42, RandomDomain::Timeline).next();
        let b = SimulationRng::seeded(42, RandomDomain::Recognition).next();
        let c = SimulationRng::seeded(42, RandomDomain::Games).next();
        assert_ne!(a, b);
        assert_ne!(b, c);
    }

    #[test]
    fn bounded_draws_stay_in_range() {
        let mut rng = SimulationRng::seeded(17, RandomDomain::Timeline);
        assert_eq!(rng.bound(0), 0);
        assert_eq!(rng.range(0), 0);
        for bound in [1, 3, 7, 101, 1024] {
            assert!((0..100).all(|_| rng.bound(bound) < bound));
        }
    }
}
