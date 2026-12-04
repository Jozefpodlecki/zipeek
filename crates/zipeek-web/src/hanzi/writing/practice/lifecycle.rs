use gloo::events::EventListener;

use web_sys::Window;

use gloo::timers::callback::Timeout;
use yew::prelude::*;

use super::controller::{WritingAction, WritingState};
use crate::practice::StrokeAssistance;
use crate::settings::HanziAnimationSpeed;

#[hook]
pub fn use_resize_epoch(window: Window) -> u64 {
    let epoch = use_state(|| 0u64);
    let counter = use_mut_ref(|| 0u64);
    {
        let epoch = epoch.clone();
        let counter = counter.clone();
        use_effect_with((), move |_| {
            let listener = EventListener::new(&window, "resize", move |_| {
                let next = {
                    let mut value = counter.borrow_mut();
                    *value = value.wrapping_add(1);
                    *value
                };
                epoch.set(next);
            });
            move || drop(listener)
        });
    }
    *epoch
}

#[hook]
pub fn use_replay_completion(state: UseReducerHandle<WritingState>, speed: HanziAnimationSpeed) {
    let replay_epoch = state.replay_epoch;
    let stroke_count = match &state.study {
        Some(Ok(study)) => study.session.total(),
        _ => 0,
    };
    use_effect_with(
        (replay_epoch, stroke_count, speed),
        move |(epoch, count, speed)| {
            let timeout = epoch.map(|epoch| {
                let state = state.clone();
                let duration = count
                    .saturating_mul(speed.stroke_interval_ms())
                    .saturating_add(100);
                Timeout::new(duration.min(u32::MAX as usize) as u32, move || {
                    state.dispatch(WritingAction::ReplayFinished { epoch })
                })
            });
            move || drop(timeout)
        },
    );
}

#[hook]
pub fn use_assist_completion(state: UseReducerHandle<WritingState>, speed: HanziAnimationSpeed) {
    let epoch = state.assist_epoch;
    use_effect_with((epoch, speed), move |(epoch, speed)| {
        let timeout = epoch.map(|epoch| {
            let state = state.clone();
            Timeout::new(speed.stroke_interval_ms() as u32, move || {
                state.dispatch(WritingAction::AssistFinished { epoch });
            })
        });
        move || drop(timeout)
    });
}

#[hook]
pub fn use_writing_assistance(
    state: UseReducerHandle<WritingState>,
    assistance: StrokeAssistance,
    speed: HanziAnimationSpeed,
) {
    {
        let state = state.clone();
        use_effect_with(assistance, move |assistance| {
            state.dispatch(WritingAction::ConfigureAssistance(*assistance));
        });
    }
    use_replay_completion(state.clone(), speed);
    use_assist_completion(state, speed);
}
