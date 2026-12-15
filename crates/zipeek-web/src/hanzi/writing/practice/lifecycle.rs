use zipeek_hanzi_writing_web::{ACCEPT_MS, DEMO_FADE_MS, DEMO_HOLD_MS};
use super::controller::WritingState;
use crate::practice::StrokeAssistance;
use gloo::timers::callback::Timeout;
use yew::prelude::*;
use zipeek_application::preferences::HanziAnimationSpeed;
use zipeek_handwriting::{AnimationCompletion, WritingAnimation};
use zipeek_hanzi_writing::practice::WritingAction;

#[hook]
pub fn use_writing_assistance(
    state: UseReducerHandle<WritingState>,
    assistance: StrokeAssistance,
    speed: HanziAnimationSpeed,
) {
    {
        let state = state.clone();
        use_effect_with(assistance, move |assistance| {
            state.dispatch(WritingAction::ConfigureAssistance(assistance.threshold()))
        });
    }
    let total = match &state.study {
        Some(Ok(study)) => study.session.total(),
        _ => 0,
    };
    let animation = state.animation.clone();
    use_effect_with(
        (animation, speed, total),
        move |(animation, speed, total)| {
            let scheduled = match animation {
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
            };
            let timer = scheduled.map(|(duration, completion)| {
                let state = state.clone();
                Timeout::new(duration, move || {
                    state.dispatch(WritingAction::AnimationFinished(completion))
                })
            });
            move || drop(timer)
        },
    );
}
