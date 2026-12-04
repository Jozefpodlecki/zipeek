mod animator;
mod progress;

use crate::platform::browser::use_browser_window;
pub use animator::{AnimationHandle, StageAnimation, StageAnimator};
use yew::prelude::*;

use crate::platform::performance_clock::use_performance_clock;

#[derive(Properties, PartialEq)]
pub struct AppStageTransitionProps {
    pub stage: AttrValue,
    pub children: Children,
}

#[function_component(AppStageTransition)]
pub fn app_stage_transition(props: &AppStageTransitionProps) -> Html {
    let cap_window = use_browser_window();
    let clock = use_performance_clock();
    let region = use_node_ref();
    let displayed = use_state(|| (props.stage.clone(), props.children.clone()));
    let latest_children = use_mut_ref(|| props.children.clone());
    *latest_children.borrow_mut() = props.children.clone();
    let animating = use_state(|| false);
    let requested = props.stage.clone();
    {
        let displayed = displayed.clone();
        let animating = animating.clone();
        let region = region.clone();
        let window = cap_window.clone();
        let incoming = latest_children.clone();
        use_effect_with(requested, move |stage| {
            if displayed.0 == *stage {
                animating.set(false);
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            let stage = stage.clone();
            let animator = StageAnimator::new(clock, region, window);
            if animator.prefers_reduced_motion() {
                displayed.set((stage, incoming.borrow().clone()));
                animating.set(false);
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            animating.set(true);
            let exchange = Box::new(move || {
                displayed.set((stage, incoming.borrow().clone()));
            });
            let complete = Box::new(move || animating.set(false));
            let handle = animator.play(
                StageAnimation::Exchange,
                0.26,
                Some(exchange),
                Some(complete),
            );
            Box::new(move || drop(handle)) as Box<dyn FnOnce()>
        });
    }
    let transitioning = *animating || displayed.0 != props.stage;
    let contents = if displayed.0 != props.stage {
        displayed.1.clone()
    } else {
        props.children.clone()
    };
    html! {
        <div
            ref={region}
            data-app-stage-transition={props.stage.clone()}
            data-stage-motion=""
            class={classes!("w-full", transitioning.then_some("pointer-events-none"))}
        >
            {for contents.iter()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct StageEntranceProps {
    pub children: Children,
    #[prop_or(StageAnimation::Entrance)]
    pub animation: StageAnimation,
}

#[function_component(StageEntrance)]
pub fn stage_entrance(props: &StageEntranceProps) -> Html {
    let cap_window = use_browser_window();
    let clock = use_performance_clock();
    let region = use_node_ref();
    {
        let region = region.clone();
        let window = cap_window.clone();
        use_effect_with(props.animation, move |animation| {
            let animator = StageAnimator::new(clock, region, window);
            let handle = animator.play(*animation, 0.26, None, None);
            move || drop(handle)
        });
    }
    html! {
        <div
            ref={region}
            data-stage-entrance=""
            data-stage-motion={if props.animation == StageAnimation::FadeEntrance { "fade" } else { "" }}
            class="w-full"
        >
            {for props.children.iter()}
        </div>
    }
}
