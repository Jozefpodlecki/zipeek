use super::controller::WritingState;
use zipeek_application::preferences::HanziAnimationSpeed;
use zipeek_handwriting::{AnimationCompletion, WritingAnimation};

pub const ACCEPT_MS: u32 = 220;
pub const DEMO_HOLD_MS: u32 = 400;
pub const DEMO_FADE_MS: u32 = 350;

impl WritingState {
    pub fn animation_schedule(
        &self,
        speed: HanziAnimationSpeed,
    ) -> Option<(u32, AnimationCompletion)> {
        let total = match &self.study {
            Some(Ok(study)) => study.session.total(),
            _ => 0,
        };
        match &self.animation {
            WritingAnimation::Idle => None,
            WritingAnimation::Accepting { epoch, .. } => {
                Some((ACCEPT_MS, AnimationCompletion::Accepting(*epoch)))
            }
            WritingAnimation::Assisting { epoch, .. } => Some((
                speed.stroke_interval_ms() as u32,
                AnimationCompletion::Assisting(*epoch),
            )),
            WritingAnimation::Demonstrating { epoch, start } => {
                let duration = total
                    .saturating_sub(*start)
                    .saturating_mul(speed.stroke_interval_ms())
                    .saturating_add(DEMO_HOLD_MS as usize)
                    .min(u32::MAX as usize) as u32;
                Some((duration, AnimationCompletion::Demonstrating(*epoch)))
            }
            WritingAnimation::FadingDemo { epoch, .. } => {
                Some((DEMO_FADE_MS, AnimationCompletion::FadingDemo(*epoch)))
            }
        }
    }
}
