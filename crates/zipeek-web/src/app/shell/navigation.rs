use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;
use std::iter::once;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::app::product::{DEFAULT_DRAWER_ORDER, with_web_plugins};
use crate::app::routing::Route;
use zipeek_application::preferences::{DrawerDestination, Preferences};

fn active(current: Option<&Route>, destination: &Route) -> bool {
    match destination {
        Route::Browse => matches!(current, Some(Route::Browse | Route::BrowseEntry { .. })),
        Route::Games => matches!(current, Some(Route::Games | Route::Game { .. })),
        Route::Docs => matches!(current, Some(Route::Docs | Route::DocsArticle { .. })),
        Route::PracticeSetup => matches!(
            current,
            Some(Route::PracticeSetup | Route::LocalPracticeSession { .. })
        ),
        _ => current == Some(destination),
    }
}

#[derive(Clone, PartialEq)]
pub enum NavigationTarget {
    Core(Route),
    Plugin { path: &'static str, active_paths: Vec<&'static str> },
}

impl NavigationTarget {
    fn path(&self) -> String {
        match self {
            Self::Core(route) => route.to_path(),
            Self::Plugin { path, .. } => (*path).to_owned(),
        }
    }

    fn is_active(&self, current: Option<&Route>, path: Option<&str>) -> bool {
        match self {
            Self::Core(route) => active(current, route),
            Self::Plugin { active_paths, .. } => path.is_some_and(|path| active_paths.iter().any(|active| *active == path)),
        }
    }
}

pub struct NavigationItemConfig {
    pub destination: DrawerDestination,
    pub target: NavigationTarget,
    pub label: &'static str,
    pub icon: IconData,
    pub default_visible: bool,
}

impl NavigationItemConfig {
    pub fn required(&self) -> bool {
        matches!(self.destination.as_str(), "core.profile" | "core.settings")
    }

    pub fn visible(&self, preferences: &Preferences) -> bool {
        self.required() || preferences.drawer_visible(&self.destination, self.default_visible)
    }
}

const CORE_NAVIGATION_ITEMS: &[(&str, Route, &str, IconData)] = &[
    ("core.home", Route::Home, "Home", IconData::LUCIDE_HOME),
    ("core.profile", Route::Profile, "Profile", IconData::LUCIDE_USER),
    ("core.stats", Route::Stats, "Stats", IconData::LUCIDE_LAYOUT_GRID),
    ("core.practice", Route::PracticeSetup, "Practice", IconData::LUCIDE_REFRESH_CW),
    ("core.courses", Route::Courses, "Courses", IconData::LUCIDE_GRADUATION_CAP),
    ("core.browse", Route::Browse, "Browse", IconData::LUCIDE_BOOK_OPEN),
    ("core.sentences", Route::Sentences, "Sentences", IconData::LUCIDE_FILE_TEXT),
    ("core.games", Route::Games, "Games", IconData::LUCIDE_GAMEPAD),
    ("core.record", Route::Record, "Record", IconData::LUCIDE_MIC),
    ("core.discover", Route::Discover, "Discover", IconData::LUCIDE_SHUFFLE),
    ("core.settings", Route::Settings, "Settings", IconData::LUCIDE_SETTINGS),
    ("core.docs", Route::Docs, "Docs", IconData::LUCIDE_INFO),
];

pub fn ordered_drawer_items(order: &[DrawerDestination]) -> Vec<NavigationItemConfig> {
    let mut remaining: Vec<_> = CORE_NAVIGATION_ITEMS.iter().map(|(id, route, label, icon)| {
        NavigationItemConfig {
            destination: DrawerDestination::new(*id),
            target: NavigationTarget::Core(route.clone()),
            label: *label,
            icon: *icon,
            default_visible: true,
        }
    }).collect();
    with_web_plugins(|registry| {
        for nav in registry.navigation() {
            let contribution = nav.contribution;
            let route = registry.route(nav.plugin_code, contribution.route_id).expect("validated navigation route");
            let active_paths = once(contribution.route_id)
                .chain(contribution.additional_active_routes.iter().copied())
                .flat_map(|id| {
                    let route = registry.route(nav.plugin_code, id).expect("validated active route");
                    once(route.path).chain(route.aliases.iter().copied())
                }).collect();
            remaining.push(NavigationItemConfig {
                destination: DrawerDestination::new(nav.destination_id()),
                target: NavigationTarget::Plugin { path: route.path, active_paths },
                label: contribution.label,
                icon: contribution.icon,
                default_visible: contribution.default_visible,
            });
        }
    });
    let mut items = Vec::with_capacity(remaining.len());
    for id in order.iter().map(DrawerDestination::as_str).chain(DEFAULT_DRAWER_ORDER.iter().copied()) {
        if let Some(index) = remaining.iter().position(|item| item.destination.as_str() == id) {
            items.push(remaining.remove(index));
        }
    }
    items.extend(remaining);
    items
}

#[derive(Properties, PartialEq)]
pub struct NavigationItemProps {
    pub target: NavigationTarget,
    pub label: &'static str,
    pub icon: IconData,
    pub collapsed: bool,
}

#[function_component(NavigationItem)]
fn navigation_item(props: &NavigationItemProps) -> Html {
    let current = use_route::<Route>();
    let location = use_location();
    let selected = props.target.is_active(current.as_ref(), location.as_ref().map(|location| location.path()));
    let label = if props.collapsed {
        Html::default()
    } else {
        html! {
            <span>
                {props.label}
            </span>
        }
    };

    let element_classes_1 = classes!(
        "flex",
        "min-h-10",
        "flex-1",
        "items-center",
        "justify-start",
        "gap-3",
        "rounded-[.65rem]",
        "px-[.6rem]",
        "py-1.5",
        "text-[.8rem]",
        "font-semibold",
        "no-underline",
        "transition-colors",
        "duration-150",
        "motion-reduce:transition-none",
        "md:min-h-10",
        "md:py-1.5",
        "md:text-sm",
        if selected {
            "bg-brand-action text-white shadow-sm"
        } else {
            "text-muted hover:bg-raised hover:text-ink"
        },
        if props.collapsed {
            "md:justify-center md:px-2"
        } else {
            "md:justify-start md:gap-[.9rem] md:px-[.9rem]"
        },
    );
    html! {
        <a
            href={format!("#{}", props.target.path())}
            data-navigation-link=""
            class={element_classes_1}
            aria-current={if selected { "page" } else { "false" }}
            title={props.label}
        >
            <span
                aria-hidden="true"
                class="inline-flex shrink-0 items-center justify-center"
            >
                <Icon
                    data={props.icon}
                    width="19px"
                    height="19px"
                />
            </span>
            {label}
        </a>
    }
}

#[derive(Properties, PartialEq)]
pub struct NavigationProps {
    #[prop_or_default]
    pub collapsed: bool,
}

#[function_component(Navigation)]
pub fn navigation(props: &NavigationProps) -> Html {
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let preferences = cap_preferences.clone();
    let settings = use_state(move || preferences.read());
    {
        let preferences = cap_preferences.clone();
        let notifications = cap_notifications.navigation.clone();
        let settings = settings.clone();
        use_effect_with((), move |_| {
            let reload = {
                let settings = settings.clone();
                move || settings.set(preferences.read())
            };
            let subscription = notifications.subscribe(reload);
            move || drop(subscription)
        });
    }
    let debug_navigation = if cfg!(debug_assertions) {
        let debug_label = if props.collapsed {
            Html::default()
        } else {
            html! {
                <span>
                    {"Debug"}
                </span>
            }
        };
        html! {
            <a
                data-debug-navigation=""
                href="#/debug"
                class="flex min-h-10 items-center gap-3 rounded-lg px-3 py-1.5 text-sm text-muted hover:bg-raised"
                title="Development diagnostics"
            >
                <Icon
                    data={IconData::LUCIDE_TERMINAL}
                    width="19px"
                    height="19px"
                />
                {debug_label}
            </a>
        }
    } else {
        Html::default()
    };

    html! {
        <nav
            data-component="main-navigation"
            class="flex flex-col gap-1"
            aria-label="Main navigation"
        >
            {for ordered_drawer_items(&settings.drawer_order).into_iter().filter(|item| item.visible(&settings)).map(|item| html! {
                <NavigationItem
                    key={item.destination.as_str().to_owned()}
                    target={item.target}
                    label={item.label}
                    icon={item.icon}
                    collapsed={props.collapsed}
                />
            })}
            {debug_navigation}
        </nav>
    }
}
