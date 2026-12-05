mod header;
mod other_tab;
mod session_background;
mod session_reminder;
mod workspace;
use self::session_background::SessionBackground;
use self::workspace::Workspace;
use crate::platform::browser::use_browser_document;
use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_router::prelude::*;

use crate::app::routing::Route;

#[derive(Properties, PartialEq)]
pub struct AppShellProps {
    pub children: Children,
}

#[function_component(AppShell)]
pub fn app_shell(props: &AppShellProps) -> Html {
    let cap_document = use_browser_document();
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let content = use_node_ref();
    let route = use_route::<Route>();
    let recording_enabled = {
        let preferences = cap_preferences.clone();
        use_state_eq(move || preferences.recording_enabled().unwrap_or(false))
    };
    {
        let preferences = cap_preferences.clone();
        let notifications = cap_notifications.recording.clone();
        let state = recording_enabled.clone();
        use_effect_with((), move |_| {
            let state_changed = state.clone();
            let preferences = preferences.clone();
            let own_change = notifications.subscribe(move || {
                state_changed.set(preferences.recording_enabled().unwrap_or(false));
            });
            move || drop(own_change)
        });
    }
    {
        let content = content.clone();
        let document = cap_document.clone();
        use_effect_with(route.clone(), move |route| {
            document.set_title(&format!(
                "{} · Zipeek",
                route.as_ref().map_or("Page not found", Route::title)
            ));
            if let Some(element) = content.cast::<HtmlElement>() {
                let options = web_sys::FocusOptions::new();
                options.set_prevent_scroll(true);
                if let Err(error) = element.focus_with_options(&options) {
                    log::warn!("Could not focus route content: {error:?}");
                }
            }
        });
    }
    let write_hanzi_workspace = matches!(route.as_ref(), Some(Route::WriteHanzi));
    let game_workspace =
        matches!(route.as_ref(), Some(Route::Game { slug }) if slug == "crosswords");
    let practice_setup_workspace = matches!(route.as_ref(), Some(Route::PracticeSetup));
    let courses_workspace = matches!(
        route.as_ref(),
        Some(Route::VocabularyCourse | Route::GrammarCourse | Route::PinyinCourse)
    );
    let expanded = use_state_eq(|| true);
    let on_drawer_toggle = {
        let expanded = expanded.clone();
        Callback::from(move |_| expanded.set(!*expanded))
    };
    let onskip = {
        let content = content.clone();
        Callback::from(move |event: MouseEvent| {
            event.prevent_default();
            if let Some(element) = content.cast::<HtmlElement>()
                && let Err(error) = element.focus()
            {
                log::warn!("Could not focus main content: {error:?}");
            }
        })
    };
    if matches!(
        route.as_ref(),
        Some(Route::Docs | Route::DocsArticle { .. })
    ) {
        return html! { <div data-component="docs-shell" class="min-h-dvh bg-surface text-ink">{props.children.clone()}</div> };
    }
    if matches!(route.as_ref(), Some(Route::Game { slug }) if matches!(slug.as_str(), "province-quest" | "icon-pairs"))
    {
        let component = if matches!(route.as_ref(), Some(Route::Game { slug }) if slug == "icon-pairs")
        {
            "icon-pairs-shell"
        } else {
            "province-quest-shell"
        };
        return html! {
            <div data-component={component} data-shell-mode="immersive-game"
                class="relative isolate h-dvh min-h-0 overflow-hidden bg-canvas text-ink"
                id="main-content" tabindex="-1" ref={content}>
                <SessionBackground />
                <div class="relative z-10 h-full min-h-0 overflow-hidden">
                    {props.children.clone()}
                </div>
            </div>
        };
    }
    if matches!(route.as_ref(), Some(Route::LocalPracticeSession { .. })) {
        return html! {
            <div data-component="practice-session-shell" data-shell-mode="practice-session" id="main-content"
                class="relative isolate min-h-dvh bg-canvas text-ink"
                tabindex="-1" ref={content}>
                <SessionBackground />
                <div class="relative z-10">
                    {props.children.clone()}
                </div>
            </div>
        };
    }
    if matches!(
        route.as_ref(),
        Some(
            Route::GrammarLesson { .. }
                | Route::GrammarExpanded { .. }
                | Route::GrammarAssessment { .. }
                | Route::CourseLesson { .. }
        )
    ) {
        return html! {
            <div data-component="course-lesson-shell" data-shell-mode="course-lesson"
                class="relative isolate min-h-dvh bg-canvas text-ink">
                <SessionBackground />
                <main class="relative z-10 min-h-dvh overflow-y-auto px-4 py-6 sm:px-6 sm:py-10" id="main-content" tabindex="-1" ref={content}>
                    {props.children.clone()}
                </main>
            </div>
        };
    }
    html! {
        <Workspace
            route={route}
            {content}
            expanded={*expanded}
            recording_enabled={*recording_enabled}
            {game_workspace}
            {write_hanzi_workspace}
            {practice_setup_workspace}
            {courses_workspace}
            {on_drawer_toggle}
            on_skip={onskip}
        >
            {props.children.clone()}
        </Workspace>
    }
}
