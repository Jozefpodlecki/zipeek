use crate::app::routing::Route;
use crate::app::shell::navigation::Navigation;
use crate::app::stage_transition::{StageAnimation, StageAnimator};
use crate::platform::browser::use_browser_window;
use crate::platform::performance_clock::use_performance_clock;
use yew::prelude::*;

use super::header::ShellHeader;
use super::other_tab::OtherTabIndicator;
use super::session_reminder::SessionReminder;

#[derive(Properties, PartialEq)]
pub struct WorkspaceProps {
    pub children: Children,
    pub route: Option<Route>,
    pub content: NodeRef,
    pub expanded: bool,
    pub recording_enabled: bool,
    pub game_workspace: bool,
    pub write_hanzi_workspace: bool,
    pub practice_setup_workspace: bool,
    pub courses_workspace: bool,
    pub on_drawer_toggle: Callback<MouseEvent>,
    pub on_skip: Callback<MouseEvent>,
}

#[function_component(Workspace)]
pub fn workspace(props: &WorkspaceProps) -> Html {
    let window = use_browser_window();
    let clock = use_performance_clock();
    let animate_route = props.route.is_some() && !props.game_workspace;
    let mobile_open = use_state_eq(|| false);
    let desktop = {
        let window = window.clone();
        use_state_eq(move || {
            window
                .match_media("(min-width: 768px)")
                .ok()
                .flatten()
                .is_some_and(|query| query.matches())
        })
    };
    {
        let desktop = desktop.clone();
        let window = window.clone();
        let mobile_open = mobile_open.clone();
        use_effect_with((), move |_| {
            let media = window.match_media("(min-width: 768px)").ok().flatten();
            let listener = media.as_ref().map(|media| {
                let current = media.clone();
                gloo::events::EventListener::new(media, "change", move |_| {
                    desktop.set(current.matches());
                    if current.matches() {
                        mobile_open.set(false);
                    }
                })
            });
            move || drop(listener)
        });
    }
    {
        let mobile_open = mobile_open.clone();
        use_effect_with(props.route.clone(), move |_| mobile_open.set(false));
    }
    {
        let mobile_open = mobile_open.clone();
        let window = window.clone();
        use_effect_with(*mobile_open, move |open| {
            let listener = open.then(|| {
                gloo::events::EventListener::new(&window, "keydown", move |event| {
                    use wasm_bindgen::JsCast;
                    if event
                        .dyn_ref::<web_sys::KeyboardEvent>()
                        .is_some_and(|event| event.key() == "Escape")
                    {
                        mobile_open.set(false);
                    }
                })
            });
            move || drop(listener)
        });
    }
    let close_mobile = {
        let mobile_open = mobile_open.clone();
        Callback::from(move |_: MouseEvent| mobile_open.set(false))
    };
    let toggle = {
        let mobile_open = mobile_open.clone();
        let window = window.clone();
        let desktop_toggle = props.on_drawer_toggle.clone();
        Callback::from(move |event: MouseEvent| {
            if window
                .match_media("(min-width: 768px)")
                .ok()
                .flatten()
                .is_some_and(|query| query.matches())
            {
                desktop_toggle.emit(event);
            } else {
                mobile_open.set(!*mobile_open);
            }
        })
    };
    {
        let content = props.content.clone();
        use_effect_with((props.route.clone(), animate_route), move |(_, animate)| {
            let handle = animate.then(|| {
                StageAnimator::new(clock, content, window).play(
                    StageAnimation::FadeEntrance,
                    0.24,
                    None,
                    None,
                )
            });
            move || drop(handle)
        });
    }
    let standard_navigation_content = {
        if props.game_workspace {
            Html::default()
        } else {
            html! {
                <ShellHeader
                    expanded={if *desktop { props.expanded } else { *mobile_open }}
                    recording_enabled={props.recording_enabled}
                    game_workspace={props.game_workspace}
                    write_hanzi_workspace={props.write_hanzi_workspace}
                    on_drawer_toggle={toggle}
                />
            }
        }
    };
    let shell_classes = classes!(
        "flex",
        "min-h-dvh",
        "flex-col",
        "items-stretch",
        "md:grid",
        "md:grid-rows-[var(--topbar-height)_1fr]",
        "md:items-start",
        if props.practice_setup_workspace {
            "md:h-dvh md:min-h-0 md:overflow-hidden"
        } else if props.courses_workspace {
            "lg:h-dvh lg:min-h-0 lg:overflow-hidden"
        } else {
            ""
        },
        if props.write_hanzi_workspace {
            classes!(
                "writing-desktop:h-dvh",
                "writing-desktop:min-h-0",
                "writing-desktop:overflow-hidden"
            )
        } else {
            Classes::new()
        },
        if props.game_workspace {
            classes!(
                "!flex",
                "!min-h-dvh",
                "!flex-col",
                "lg:!h-dvh",
                "lg:!min-h-0",
                "lg:overflow-hidden"
            )
        } else {
            Classes::new()
        },
        if props.game_workspace {
            "md:grid-cols-1"
        } else if props.expanded {
            "md:grid-cols-[15rem_minmax(0,1fr)]"
        } else {
            "md:grid-cols-[4.5rem_minmax(0,1fr)]"
        },
    );
    let drawer_classes = classes!(
        if props.game_workspace {
            Classes::from("hidden")
        } else {
            classes!("md:flex", if *mobile_open { "flex" } else { "hidden" })
        },
        "fixed",
        "left-0",
        "top-(--topbar-height)",
        "bottom-0",
        "z-40",
        "w-[min(18rem,85vw)]",
        "overflow-y-auto",
        "overscroll-contain",
        "md:z-auto",
        "md:w-full",
        "md:bottom-auto",
        "flex-col",
        "gap-2",
        "border-b",
        "border-line",
        "bg-surface",
        "px-3",
        "py-2",
        "backdrop-blur-[12px]",
        "md:sticky",
        "md:top-(--topbar-height)",
        "md:row-start-2",
        "md:h-[calc(100dvh-var(--topbar-height))]",
        "md:gap-2",
        "md:border-r",
        "md:border-b-0",
        if props.expanded {
            "md:px-3 md:py-2"
        } else {
            "md:px-2 md:py-2"
        },
    );
    let workspace_classes = classes!(
        "flex",
        "min-w-0",
        "flex-1",
        "flex-col",
        if props.game_workspace {
            "md:row-start-1 md:col-start-1 md:min-h-0"
        } else {
            "md:row-start-2 md:col-start-2 md:min-h-[calc(100dvh-var(--topbar-height))]"
        },
        if props.practice_setup_workspace {
            "md:!h-[calc(100dvh-var(--topbar-height))] md:!min-h-0 md:overflow-hidden"
        } else if props.courses_workspace {
            "lg:!h-[calc(100dvh-var(--topbar-height))] lg:!min-h-0 lg:overflow-hidden"
        } else {
            ""
        },
        if props.write_hanzi_workspace {
            classes!(
                "writing-desktop:h-[calc(100dvh-var(--topbar-height))]",
                "writing-desktop:min-h-0",
                "writing-desktop:overflow-hidden"
            )
        } else {
            Classes::new()
        },
        if props.game_workspace {
            classes!(
                "!w-full",
                "!min-w-0",
                "!flex-1",
                "md:!col-span-full",
                "md:!row-span-full",
                "lg:!min-h-0"
            )
        } else {
            Classes::new()
        },
    );
    let content_classes = classes!(
        "w-full",
        "flex-1",
        "px-5",
        "py-6",
        "md:px-[clamp(1.5rem,4vw,4.5rem)]",
        if props.practice_setup_workspace {
            "md:min-h-0 md:overflow-hidden md:!py-3"
        } else if props.courses_workspace {
            "lg:min-h-0 lg:overflow-hidden lg:!py-3"
        } else {
            ""
        },
        if props.write_hanzi_workspace {
            classes!(
                "writing-desktop:!h-full",
                "writing-desktop:!min-h-0",
                "writing-desktop:!overflow-hidden",
                "writing-desktop:!px-3",
                "writing-desktop:!py-2"
            )
        } else {
            Classes::new()
        },
        if props.game_workspace {
            classes!(
                "!p-[clamp(.5rem,1.4vw,1rem)]",
                "lg:!flex",
                "lg:!min-h-0",
                "lg:!overflow-hidden"
            )
        } else {
            Classes::new()
        },
    );
    html! {
        <div
            data-component="app-shell"
            class={shell_classes}
        >
            <a
                data-skip-link=""
                class="fixed top-4 left-4 z-[100] -translate-y-[200%] rounded-lg border border-accent bg-surface px-4 py-[.8rem] text-accent transition-transform duration-150 focus:translate-y-0 motion-reduce:transition-none"
                href="#main-content"
                onclick={props.on_skip.clone()}
            >
                {"Skip to content"}
            </a>
            {standard_navigation_content}
            <SessionReminder route={props.route.clone()} drawer_expanded={props.expanded} />
            <OtherTabIndicator />
            if *mobile_open && !props.game_workspace {
                <button type="button" aria-label="Close navigation" onclick={close_mobile} class="fixed inset-x-0 bottom-0 top-(--topbar-height) z-30 bg-black/50 md:hidden" />
            }
            <aside
                data-component="navigation-drawer"
                id="app-drawer"
                class={drawer_classes}
                aria-label="Zipeek"
            >
                <Navigation
                    collapsed={*desktop && !props.expanded}
                />
            </aside>
            <div
                class={workspace_classes}
            >
                <main
                    data-component="main-content"
                    data-stage-motion={animate_route.then_some("fade")}
                    id="main-content"
                    class={content_classes}
                    tabindex="-1"
                    ref={props.content.clone()}
                >
                    {props.children.clone()}
                </main>
            </div>
        </div>
    }
}
