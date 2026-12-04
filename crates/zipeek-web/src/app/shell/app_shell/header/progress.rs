use crate::platform::browser::use_browser_document;
use web_sys::{KeyboardEvent, Node};

use gloo::events::EventListener;
use wasm_bindgen::JsCast;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct HeaderProgressProps {
    pub recording_enabled: bool,
}

#[function_component(HeaderProgress)]
pub fn header_progress(props: &HeaderProgressProps) -> Html {
    let open = use_state(|| false);
    let root = use_node_ref();
    let cap_document = use_browser_document();
    {
        let document = cap_document.clone();
        let root = root.clone();
        let open = open.clone();
        use_effect_with((*open, props.recording_enabled), move |(visible, enabled)| {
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
    let toggle = {
        let open = open.clone();
        Callback::from(move |_: MouseEvent| open.set(!*open))
    };
    let art = html! {
        <svg viewBox="0 0 900 40" preserveAspectRatio="xMidYMid slice"
            aria-hidden="true" focusable="false" data-header-cloud-art=""
            class="block h-8 w-full overflow-hidden text-accent opacity-65">
            <g fill="none" stroke="currentColor" stroke-width="1.25" stroke-linecap="round" stroke-linejoin="round">
                {for (0..6).map(|index| html! {
                    <g transform={format!("translate({} 0)", index * 150)}>
                        <path d="M0 27 H34 C44 27 45 17 37 15 C31 13 25 18 29 22 C32 25 36 22 34 20 M43 27 H82 C92 27 100 21 100 15 C100 8 91 4 84 7 C79 9 76 13 77 18 C72 11 62 12 59 18 C57 23 61 27 66 27 M105 27 H150" />
                        <path d="M0 32 H53 M65 32 H112 C122 32 129 28 129 23 C129 17 120 15 116 20 C113 24 118 27 121 24 M134 32 H150" />
                        <path d="M3 11 H16 C22 11 23 6 19 4 M110 11 H139" opacity=".45" />
                    </g>
                })}
            </g>
        </svg>
    };
    html! {
        <div ref={root} data-learning-progress=""
            data-progress-state={if props.recording_enabled { "unscored" } else { "disabled" }}
            class="relative mx-auto flex w-full max-w-[900px] min-w-0 justify-center">
            if props.recording_enabled {
                <button type="button" onclick={toggle} aria-expanded={open.to_string()}
                    aria-label="Learning progress status" aria-controls="learning-progress-status"
                    class="flex h-10 w-full min-w-0 items-center justify-center overflow-hidden rounded-lg outline-none focus-visible:outline-2 focus-visible:outline-accent">
                    {art}
                </button>
                <div id="learning-progress-status" role="status" aria-hidden={(!*open).to_string()}
                    class={classes!(
                        "absolute", "left-1/2", "top-full", "z-50", "mt-1", "w-[min(17rem,80vw)]",
                        "-translate-x-1/2", "rounded-lg", "border", "border-line", "bg-canvas",
                        "px-3", "py-2", "text-xs", "leading-relaxed", "shadow-lg",
                        "transition-opacity", "duration-150", "motion-reduce:transition-none",
                        if *open { "opacity-100" } else { "pointer-events-none opacity-0" },
                    )}>
                    <strong class="block font-semibold text-ink">{"No overall progress score"}</strong>
                    <p class="mt-1 text-muted">{"Learning history is enabled. The ribbon is decorative; view recorded activity and recognition evidence in Statistics."}</p>
                </div>
            } else {
                <div class="flex h-10 w-full min-w-0 items-center overflow-hidden" aria-hidden="true">{art}</div>
            }
        </div>
    }
}
