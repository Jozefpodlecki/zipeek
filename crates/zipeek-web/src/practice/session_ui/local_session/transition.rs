use web_sys::HtmlElement;

use yew::prelude::*;

use crate::app::stage_transition::StageAnimation;
use crate::app::stage_transition::StageAnimator;
use crate::app::hooks::use_app_environment;
use crate::app::hooks::use_performance_clock;

#[derive(Properties, PartialEq)]
pub(super) struct ExerciseTransitionProps {
    pub step_id: String,
    #[prop_or_default]
    pub hold: bool,
    pub children: Children,
}

#[function_component(ExerciseTransition)]
pub(super) fn exercise_transition(props: &ExerciseTransitionProps) -> Html {
    let environment = use_app_environment();
    let clock = use_performance_clock();
    let region = use_node_ref();
    let displayed = use_state(|| (props.step_id.clone(), props.children.clone()));
    let latest_children = use_mut_ref(|| props.children.clone());
    *latest_children.borrow_mut() = props.children.clone();
    let previous_children = use_mut_ref(|| props.children.clone());
    if displayed.0 == props.step_id && !props.hold {
        *previous_children.borrow_mut() = props.children.clone();
    }
    let animating = use_state(|| false);
    let requested = props.step_id.clone();
    let previously_rendered = use_mut_ref(|| props.step_id.clone());
    {
        let region = region.clone();
        let previously_rendered = previously_rendered.clone();
        use_effect_with(displayed.0.clone(), move |rendered_step| {
            let changed = *previously_rendered.borrow() != *rendered_step;
            *previously_rendered.borrow_mut() = rendered_step.clone();
            if changed {
                if let Some(element) = region.cast::<HtmlElement>() {
                    let _ = element.focus();
                }
            }
        });
    }
    {
        let displayed = displayed.clone();
        let animating = animating.clone();
        let region = region.clone();
        let next_content = latest_children.clone();
        let window = environment.window.clone();
        use_effect_with((requested, props.hold), move |(next_step, hold)| {
            if *hold {
                animating.set(false);
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            if displayed.0 == *next_step {
                animating.set(false);
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            let next_step = next_step.clone();
            let animator = StageAnimator::new(clock, region, window);
            if animator.prefers_reduced_motion() {
                displayed.set((next_step, next_content.borrow().clone()));
                animating.set(false);
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            animating.set(true);
            let exchange = Box::new(move || {
                displayed.set((next_step, next_content.borrow().clone()));
            });
            let complete = Box::new(move || animating.set(false));
            let handle = animator.play(
                StageAnimation::Exchange,
                0.32,
                Some(exchange),
                Some(complete),
            );
            Box::new(move || drop(handle)) as Box<dyn FnOnce()>
        });
    }
    let transitioning = props.hold || *animating || displayed.0 != props.step_id;
    let content = if displayed.0 != props.step_id {
        previous_children.borrow().clone()
    } else {
        props.children.clone()
    };
    html! {
        <div
            ref={region}
            tabindex="-1"
            role="region"
            aria-label="Exercise content"
            data-practice-exercise-transition=""
            data-stage-motion=""
            aria-busy={props.hold.to_string()}
            class={classes!("w-full", transitioning.then_some("pointer-events-none"))}
        >
            {for content.iter()}
            {if props.hold && displayed.0 != props.step_id {
                html! { <span role="status" class="sr-only">{"Preparing the next exercise"}</span> }
            } else {
                Html::default()
            }}
        </div>
    }
}
