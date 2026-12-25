use crate::platform::browser::*;
use crate::platform::performance_clock::use_performance_clock;
use crate::platform::service_hooks::use_is_desktop;
use crate::statistics::*;
use animato::{Easing, Tween, Update};
use gloo::timers::callback::Interval;
use std::{cell::RefCell, rc::Rc};
use web_sys::{Element, KeyboardEvent, Node};
use zipeek_browser::motion::prefers_reduced_motion;
use zipeek_ui::button::Button;
use zipeek_ui::interaction::*;

use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct HeaderProgressProps {
    pub recording_enabled: bool,
}

#[function_component(HeaderProgress)]
pub fn header_progress(props: &HeaderProgressProps) -> Html {
    let desktop = use_is_desktop();
    let open = use_disclosure(false);
    let root = use_node_ref();
    let cap_document = use_browser_document();
    let window = use_browser_window();
    let clock = use_performance_clock();
    let target = use_context::<LearningTargetContext>().expect("Learning target provider");
    let interactive = props.recording_enabled || target.target.is_some();
    let progress = match &target.state {
        TargetState::Ready(value) => value.percentage(),
        _ => None,
    };
    let current = use_mut_ref(|| 0.0_f32);
    let fill = use_node_ref();
    let reduced_motion = prefers_reduced_motion(&window);
    {
        let current = current.clone();
        let fill = fill.clone();
        use_effect_with(
            (progress.map(|value| value as f32), reduced_motion),
            move |(progress, reduced_motion)| {
                let interval = Rc::new(RefCell::new(None::<Interval>));
                if let Some(target) = *progress {
                    let initial = *current.borrow();
                    if *reduced_motion || initial == target {
                        *current.borrow_mut() = target;
                        if let Some(fill) = fill.cast::<Element>() {
                            let _ = fill.set_attribute(
                                "width",
                                &((target * 9.0).round() as u16).to_string(),
                            );
                        }
                    } else {
                        let mut tween = Tween::new(initial, target)
                            .duration(0.5)
                            .easing(Easing::EaseOutCubic)
                            .build();
                        let weak = Rc::downgrade(&interval);
                        let mut previous = clock.now_ms();
                        *interval.borrow_mut() = Some(Interval::new(16, move || {
                            let now = clock.now_ms();
                            tween.update(((now - previous) / 1000.0).clamp(0.0, 0.1) as f32);
                            previous = now;
                            let value = tween.value();
                            *current.borrow_mut() = value;
                            if let Some(fill) = fill.cast::<Element>() {
                                let _ = fill.set_attribute(
                                    "width",
                                    &((value * 9.0).round() as u16).to_string(),
                                );
                            }
                            if tween.is_complete()
                                && let Some(interval) = weak.upgrade()
                            {
                                interval.borrow_mut().take();
                            }
                        }));
                    }
                }
                move || {
                    interval.borrow_mut().take();
                }
            },
        );
    }
    {
        let document = cap_document.clone();
        let root = root.clone();
        let open = open.clone();
        use_effect_with((*open, interactive), move |(visible, enabled)| {
            let outside = if *visible && *enabled {
                let open = open.clone();
                let root = root.clone();
                Some(EventListener::new(&document, "pointerdown", move |event| {
                    let inside = root
                        .get()
                        .zip(
                            event
                                .target()
                                .and_then(|target| target.dyn_into::<Node>().ok()),
                        )
                        .is_some_and(|(element, target)| element.contains(Some(&target)));
                    if !inside {
                        open.set(false);
                    }
                }))
            } else {
                None
            };
            let escape = if *visible && *enabled {
                let open = open.clone();
                Some(EventListener::new(&document, "keydown", move |event| {
                    if event.unchecked_ref::<KeyboardEvent>().key() == "Escape" {
                        open.set(false);
                    }
                }))
            } else {
                None
            };
            move || {
                drop(outside);
                drop(escape);
            }
        });
    }
    let toggle = toggle_disclosure(&open);
    let art = html! {
        <svg
            viewBox="0 0 900 44"
            preserveAspectRatio="xMidYMid meet"
            aria-hidden="true"
            focusable="false"
            data-header-cloud-art=""
            class="block h-10 w-full text-accent"
        >
            <defs>
                <path
                    id="xiangyun-body"
                    d="M 8 34 C 43 34 63 28 91 27 C 78 20 88 10 101 12 C 114 2 136 3 146 16 C 159 11 174 15 176 26 C 202 28 215 35 244 30 C 266 27 283 23 301 23 C 290 14 302 5 317 10 C 328 0 349 1 360 13 C 372 4 391 8 397 21 C 412 16 431 22 430 31 C 460 35 486 27 513 26 C 535 25 554 30 576 28 C 566 20 578 9 594 12 C 600 4 619 3 631 15 C 646 9 665 16 663 27 C 695 29 716 32 740 29 C 752 23 765 22 777 23 C 770 15 781 7 794 12 C 806 3 821 8 828 18 C 840 14 853 22 851 29 C 864 32 878 33 892 34 C 871 41 846 39 820 39 C 787 39 761 41 729 38 C 693 35 667 41 635 38 C 605 36 579 41 550 38 C 512 35 477 41 440 38 C 403 35 373 42 337 39 C 301 37 269 41 232 38 C 193 36 165 41 131 38 C 88 35 48 41 8 34 Z"
                />
                <path
                    id="xiangyun-scrolls"
                    d="M 97 26 C 87 19 101 15 107 20 C 111 24 105 29 101 25 M 131 29 C 114 29 112 13 125 12 C 139 10 142 25 131 25 M 166 28 C 158 31 150 27 153 22 M 310 24 C 302 17 315 13 322 18 C 327 24 320 28 316 24 M 348 29 C 329 29 329 12 343 10 C 358 9 360 25 348 24 M 385 29 C 375 30 368 22 375 17 C 382 12 391 20 386 24 M 590 27 C 580 20 594 15 601 20 C 606 25 600 29 595 25 M 622 30 C 609 28 609 14 620 13 C 635 13 638 26 626 26 M 648 28 C 643 24 646 20 651 22 M 787 27 C 779 20 789 16 795 20 C 801 25 795 29 791 25 M 814 29 C 804 27 805 17 813 16 C 822 16 826 25 819 25"
                />
                <clipPath id="xiangyun-progress"><rect ref={fill.clone()} x="0" y="0" width={((*current.borrow() * 9.0).round() as u16).to_string()} height="44"/></clipPath>
            </defs>
            <use
                href="#xiangyun-body"
                fill="currentColor"
                fill-opacity=".08"
                stroke="currentColor"
                stroke-opacity=".52"
                stroke-width="1.1"
                stroke-linejoin="round"
            />
            <use
                href="#xiangyun-scrolls"
                fill="none"
                stroke="currentColor"
                stroke-opacity=".44"
                stroke-width="1.2"
                stroke-linecap="round"
            />
            if progress.is_some() {
                <g clip-path="url(#xiangyun-progress)">
                    <use
                        href="#xiangyun-body"
                        fill="currentColor"
                        fill-opacity=".85"
                        stroke="currentColor"
                        stroke-width="1.1"
                        stroke-linejoin="round"
                    />
                    <use
                        href="#xiangyun-scrolls"
                        fill="none"
                        class="text-canvas"
                        stroke="currentColor"
                        stroke-opacity=".70"
                        stroke-width="1.2"
                        stroke-linecap="round"
                    />
                </g>
            }
        </svg>
    };
    html! {
        <div
            ref={root}
            data-learning-progress=""
            data-progress-state={if progress.is_some() { "scored" } else if !interactive { "disabled" } else { "unscored" }}
            class="relative mx-auto flex w-full max-w-[900px] min-w-0 justify-center"
        >
            if interactive {
                <Button
                    on_click={toggle}
                    expanded={open.to_string()}
                    label={progress.map(|value| format!("HSK target recognition: {value:.0}%")).unwrap_or_else(|| "Learning target".into())}
                    controls="learning-progress-status"
                    class="flex h-10 w-full min-w-0 items-center justify-center overflow-hidden rounded-lg outline-none focus-visible:outline-2 focus-visible:outline-accent"
                >
                    {art}
                </Button>
                if *open {
                <div
                    id="learning-progress-status"
                    class={classes!(
                        "absolute", "left-1/2", "top-full", "z-50", "mt-1", "w-[min(17rem,80vw)]",
                        "-translate-x-1/2", "rounded-lg", "border", "border-line", "bg-canvas",
                        "px-3", "py-2", "text-xs", "leading-relaxed", "shadow-lg",
                        "transition-opacity", "duration-150", "motion-reduce:transition-none",
                        if *open { "opacity-100" } else { "pointer-events-none opacity-0" },
                    )}
                >
                    <TargetSelector />
                </div>
                }
            } else {
                <div
                    data-tauri-drag-region={desktop.then_some("")}
                    class="flex h-10 w-full min-w-0 items-center overflow-hidden"
                    aria-hidden="true"
                >
                    if desktop {
                        <div class="pointer-events-none w-full">{art}</div>
                    } else {
                        {art}
                    }
                </div>
            }
        </div>
    }
}
