use zipeek_pedagogy::learning::games::{GameStyle, RoundOutcome};
use super::RandomDraws;

pub(super) struct GameTuning {
    min_rounds: u16,
    extra_rounds: u16,
    seconds_per_round: u16,
    success_probability: u32,
    hint_probability: u32,
}

pub(super) fn tuning(style: GameStyle) -> GameTuning {
    match style {
        GameStyle::Recall => GameTuning {
            min_rounds: 6,
            extra_rounds: 9,
            seconds_per_round: 18,
            success_probability: 52,
            hint_probability: 8,
        },
        GameStyle::Listening => GameTuning {
            min_rounds: 5,
            extra_rounds: 8,
            seconds_per_round: 24,
            success_probability: 43,
            hint_probability: 13,
        },
        GameStyle::Construction => GameTuning {
            min_rounds: 4,
            extra_rounds: 7,
            seconds_per_round: 42,
            success_probability: 40,
            hint_probability: 24,
        },
        GameStyle::Exploration => GameTuning {
            min_rounds: 5,
            extra_rounds: 8,
            seconds_per_round: 32,
            success_probability: 58,
            hint_probability: 16,
        },
    }
}

pub(super) fn simulate_outcomes(
    draws: &mut impl RandomDraws,
    exposure: usize,
    tuning: &GameTuning,
) -> Vec<RoundOutcome> {
    let rounds = tuning.min_rounds + draws.range(u64::from(tuning.extra_rounds)) as u16;
    let skill = (exposure as u32).saturating_mul(4).min(29);
    (0..rounds)
        .map(|_| {
            let correct =
                draws.range(100) < u64::from((tuning.success_probability + skill).min(96));
            let hints_used = u8::from(draws.range(100) < u64::from(tuning.hint_probability));
            let elapsed_seconds =
                tuning.seconds_per_round + draws.range(u64::from(tuning.seconds_per_round)) as u16;
            RoundOutcome {
                correct,
                failed_attempts: u8::from(!correct),
                hints_used,
                elapsed_seconds,
            }
        })
        .collect()
}
