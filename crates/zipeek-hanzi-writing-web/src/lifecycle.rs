use super::controller::WritingState;
use gloo::timers::callback::Timeout;
use yew::prelude::*;
use zipeek_application::practice::StrokeAssistance;
use zipeek_application::preferences::HanziAnimationSpeed;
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
    let scheduled = state.animation_schedule(speed);
    use_effect_with((animation, speed, total), move |_| {
        let timer = scheduled.map(|(duration, completion)| {
            let state = state.clone();
            Timeout::new(duration, move || {
                state.dispatch(WritingAction::AnimationFinished(completion))
            })
        });
        move || drop(timer)
    });
}
