use web_sys::{FocusOptions, HtmlElement};
use yew::prelude::*;

use crate::app::*;
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;

use super::lifecycle::*;

#[derive(Properties, PartialEq)]
pub struct ExerciseTransitionProps {
    pub state: TransitionState,
    pub exchange: Option<TransitionTicket>,
    pub step_id: AttrValue,
    pub on_exchange: Callback<TransitionTicket>,
    pub on_complete: Callback<TransitionTicket>,
    pub children: Children,
}

#[function_component(ExerciseTransition)]
pub fn exercise_transition(props: &ExerciseTransitionProps) -> Html {
    let window = use_browser_window();
    let clock = use_performance_clock();
    let region = use_node_ref();
    {
        let region = region.clone();
        let on_exchange = props.on_exchange.clone();
        let on_complete = props.on_complete.clone();
        use_effect_with(props.exchange, move |exchange| {
            let handle = exchange.map(|ticket| {
                StageAnimator::new(clock, region, window).play(
                    StageAnimation::Exchange,
                    0.32,
                    Some(Box::new(move || on_exchange.emit(ticket))),
                    Some(Box::new(move || on_complete.emit(ticket))),
                )
            });
            move || drop(handle)
        });
    }
    {
        let region = region.clone();
        use_effect_with((props.state, props.step_id.clone()), move |(state, _)| {
            if matches!(
                *state,
                TransitionState::Ready | TransitionState::Unavailable
            ) {
                if let Some(element) = region.cast::<HtmlElement>() {
                    let options = FocusOptions::new();
                    options.set_prevent_scroll(true);
                    if let Err(error) = element.focus_with_options(&options) {
                        log::warn!("Could not focus exercise content: {error:?}");
                    }
                }
            }
        });
    }
    let busy = props.state.is_busy();
    let inert = !props.state.allows_interaction();
    html! {
        <div
            class="relative"
            ref={region}
            tabindex="-1"
            role="region"
            aria-label="Exercise content"
            data-practice-exercise-transition=""
            data-state={props.state.as_str()}
            data-step-id={props.step_id.clone()}
            data-stage-motion="fade"
            aria-busy={busy.to_string()}
        >
            if props.state == TransitionState::Preparing && !props.step_id.is_empty() {
                <div
                    role="status"
                    class="pointer-events-none absolute left-1/2 top-3 z-30 -translate-x-1/2"
                >
                    <span
                        class="loading-spinner"
                        aria-hidden="true"
                    />
                    <span class="sr-only">{"Preparing next exercise"}</span>
                </div>
            }
            <div inert={inert}>
                {for props.children.iter()}
            </div>
        </div>
    }
}
