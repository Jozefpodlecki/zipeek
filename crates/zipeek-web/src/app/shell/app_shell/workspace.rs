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
    let animate_route = matches!(
        props.route.as_ref(),
        Some(
            Route::Home | Route::Browse | Route::Sentences | Route::TranslateSentence
                | Route::Discover | Route::Record | Route::Profile | Route::Stats
                | Route::Settings | Route::Games | Route::RecognizeHanzi | Route::Debug
        )
    );
    {
        let content = props.content.clone();
        use_effect_with((props.route.clone(), animate_route), move |(_, animate)| {
            let handle = animate.then(|| {
                StageAnimator::new(clock, content, window)
                    .play(StageAnimation::Entrance, 0.24, None, None)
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
                    expanded={props.expanded}
                    recording_enabled={props.recording_enabled}
                    game_workspace={props.game_workspace}
                    write_hanzi_workspace={props.write_hanzi_workspace}
                    on_drawer_toggle={props.on_drawer_toggle.clone()}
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
            "hidden"
        } else {
            "flex"
        },
        "w-full",
        "flex-col",
        "gap-2",
        "border-b",
        "border-line",
        "bg-surface",
        "px-3",
        "py-3",
        "backdrop-blur-[12px]",
        "md:sticky",
        "md:top-(--topbar-height)",
        "md:row-start-2",
        "md:h-[calc(100dvh-var(--topbar-height))]",
        "md:gap-8",
        "md:border-r",
        "md:border-b-0",
        if props.expanded {
            "md:p-5"
        } else {
            "md:px-2 md:py-5"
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
            <aside
                data-component="navigation-drawer"
                id="app-drawer"
                class={drawer_classes}
                aria-label="Zipeek"
            >
                <Navigation
                    collapsed={!props.expanded}
                />
            </aside>
            <div
                class={workspace_classes}
            >
                <main
                    data-component="main-content"
                    data-stage-motion={animate_route.then_some("")}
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
