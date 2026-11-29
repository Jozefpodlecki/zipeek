use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use animato::{Easing, Tween, Update};
use gloo::timers::callback::Interval;
use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Window};
use yew::prelude::*;

use crate::hooks::{use_app_environment, use_performance_clock};

fn reduced_motion(window: &Window) -> bool {
    let Ok(method) = Reflect::get(window, &JsValue::from_str("matchMedia")) else {
        return false;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return false;
    };
    let Ok(media) = method.call1(
        window,
        &JsValue::from_str("(prefers-reduced-motion: reduce)"),
    ) else {
        return false;
    };
    Reflect::get(&media, &JsValue::from_str("matches"))
        .ok()
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

#[derive(Properties, PartialEq)]
pub(crate) struct AppStageTransitionProps {
    pub stage: AttrValue,
    pub children: Children,
}

#[function_component(AppStageTransition)]
pub(crate) fn app_stage_transition(props: &AppStageTransitionProps) -> Html {
    let environment = use_app_environment();
    let clock = use_performance_clock();
    let region = use_node_ref();
    let displayed = use_state(|| (props.stage.clone(), props.children.clone()));
    let requested = props.stage.clone();
    {
        let displayed = displayed.clone();
        let region = region.clone();
        let window = environment.window.clone();
        let incoming = props.children.clone();
        use_effect_with(requested, move |stage| {
            if displayed.0 == *stage {
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            let stage = stage.clone();
            if reduced_motion(&window) {
                displayed.set((stage, incoming));
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            let mut tween = Tween::new(0.0_f32, 1.0)
                .duration(0.26)
                .easing(Easing::EaseOutCubic)
                .build();
            let last = Rc::new(Cell::new(clock.now_ms()));
            let swapped = Rc::new(Cell::new(false));
            let interval_slot = Rc::new(RefCell::new(None::<Interval>));
            let interval_for_tick = interval_slot.clone();
            let region_for_tick = region.clone();
            let interval = Interval::new(16, move || {
                let now = clock.now_ms();
                let elapsed = ((now - last.replace(now)) / 1000.0).clamp(0.0, 0.1);
                tween.update(elapsed as f32);
                let progress = tween.value();
                if progress >= 0.5 && !swapped.replace(true) {
                    displayed.set((stage.clone(), incoming.clone()));
                }
                if let Some(element) = region_for_tick.cast::<Element>() {
                    let opacity = if progress < 0.5 {
                        1.0 - progress * 2.0
                    } else {
                        (progress - 0.5) * 2.0
                    };
                    let offset = if progress < 0.5 {
                        -8.0 * progress * 2.0
                    } else {
                        8.0 * (1.0 - progress) * 2.0
                    };
                    let _ = element.set_attribute(
                        "style",
                        &format!("opacity:{opacity:.3};transform:translateY({offset:.2}px)"),
                    );
                }
                if tween.is_complete() {
                    if let Some(element) = region_for_tick.cast::<Element>() {
                        let _ = element.remove_attribute("style");
                    }
                    interval_for_tick.borrow_mut().take();
                }
            });
            *interval_slot.borrow_mut() = Some(interval);
            Box::new(move || {
                interval_slot.borrow_mut().take();
                if let Some(element) = region.cast::<Element>() {
                    let _ = element.remove_attribute("style");
                }
            }) as Box<dyn FnOnce()>
        });
    }
    let transitioning = displayed.0 != props.stage;
    let contents = if transitioning {
        displayed.1.clone()
    } else {
        props.children.clone()
    };
    html! {
        <div ref={region} data-app-stage-transition={props.stage.clone()} class={classes!("w-full", transitioning.then_some("pointer-events-none"))}>
            {for contents.iter()}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub(crate) struct StageEntranceProps {
    pub children: Children,
}

#[function_component(StageEntrance)]
pub(crate) fn stage_entrance(props: &StageEntranceProps) -> Html {
    let environment = use_app_environment();
    let clock = use_performance_clock();
    let region = use_node_ref();
    {
        let region = region.clone();
        let window = environment.window.clone();
        use_effect_with((), move |_| {
            if reduced_motion(&window) {
                return Box::new(|| {}) as Box<dyn FnOnce()>;
            }
            let mut tween = Tween::new(0.0_f32, 1.0)
                .duration(0.26)
                .easing(Easing::EaseOutCubic)
                .build();
            let last = Rc::new(Cell::new(clock.now_ms()));
            let interval_slot = Rc::new(RefCell::new(None::<Interval>));
            let interval_for_tick = interval_slot.clone();
            let region_for_tick = region.clone();
            let interval = Interval::new(16, move || {
                let now = clock.now_ms();
                let elapsed = ((now - last.replace(now)) / 1000.0).clamp(0.0, 0.1);
                tween.update(elapsed as f32);
                if let Some(element) = region_for_tick.cast::<Element>() {
                    let progress = tween.value();
                    let _ = element.set_attribute(
                        "style",
                        &format!(
                            "opacity:{progress:.3};transform:translateY({:.2}px)",
                            8.0 * (1.0 - progress)
                        ),
                    );
                }
                if tween.is_complete() {
                    if let Some(element) = region_for_tick.cast::<Element>() {
                        let _ = element.remove_attribute("style");
                    }
                    interval_for_tick.borrow_mut().take();
                }
            });
            *interval_slot.borrow_mut() = Some(interval);
            Box::new(move || {
                interval_slot.borrow_mut().take();
                if let Some(element) = region.cast::<Element>() {
                    let _ = element.remove_attribute("style");
                }
            }) as Box<dyn FnOnce()>
        });
    }
    html! { <div ref={region} data-stage-entrance="" class="w-full">{for props.children.iter()}</div> }
}
