use crate::settings::use_preferences_service;
use crate::shared::notifications::use_notification_bus;

use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;

use crate::app::routing::Route;

fn active(current: Option<&Route>, destination: &Route) -> bool {
    match destination {
        Route::Browse => matches!(current, Some(Route::Browse | Route::BrowseEntry { .. })),
        Route::Games => matches!(current, Some(Route::Games | Route::Game { .. })),
        Route::Courses => matches!(
            current,
            Some(
                Route::Courses
                    | Route::GrammarCourse
                    | Route::VocabularyCourse
                    | Route::CharactersCourse
                    | Route::PinyinCourse
                    | Route::CourseLesson { .. }
                    | Route::GrammarLesson { .. }
                    | Route::GrammarExpanded { .. }
                    | Route::GrammarAssessment { .. }
            )
        ),
        Route::Docs => matches!(current, Some(Route::Docs | Route::DocsArticle { .. })),
        Route::PracticeSetup => matches!(
            current,
            Some(Route::PracticeSetup | Route::LocalPracticeSession { .. })
        ),
        _ => current == Some(destination),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum DrawerDestination {
    Home,
    Profile,
    Stats,
    PracticeSetup,
    Courses,
    Browse,
    WriteHanzi,
    RecognizeHanzi,
    Sentences,
    Games,
    Record,
    Discover,
    Settings,
    Docs,
}

pub struct NavigationItemConfig {
    pub destination: DrawerDestination,
    pub route: Route,
    pub label: &'static str,
    pub icon: IconData,
}

const NAVIGATION_ITEMS: [NavigationItemConfig; 14] = [
    NavigationItemConfig {
        destination: DrawerDestination::Home,
        route: Route::Home,
        label: "Home",
        icon: IconData::LUCIDE_HOME,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Profile,
        route: Route::Profile,
        label: "Profile",
        icon: IconData::LUCIDE_USER,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Stats,
        route: Route::Stats,
        label: "Stats",
        icon: IconData::LUCIDE_LAYOUT_GRID,
    },
    NavigationItemConfig {
        destination: DrawerDestination::PracticeSetup,
        route: Route::PracticeSetup,
        label: "Practice",
        icon: IconData::LUCIDE_REFRESH_CW,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Courses,
        route: Route::Courses,
        label: "Courses",
        icon: IconData::LUCIDE_GRADUATION_CAP,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Browse,
        route: Route::Browse,
        label: "Browse",
        icon: IconData::LUCIDE_BOOK_OPEN,
    },
    NavigationItemConfig {
        destination: DrawerDestination::WriteHanzi,
        route: Route::WriteHanzi,
        label: "Write Hanzi",
        icon: IconData::LUCIDE_FILE_TEXT,
    },
    NavigationItemConfig {
        destination: DrawerDestination::RecognizeHanzi,
        route: Route::RecognizeHanzi,
        label: "Recognize Hanzi",
        icon: IconData::LUCIDE_SCAN_LINE,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Sentences,
        route: Route::Sentences,
        label: "Sentences",
        icon: IconData::LUCIDE_FILE_TEXT,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Games,
        route: Route::Games,
        label: "Games",
        icon: IconData::LUCIDE_GAMEPAD,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Record,
        route: Route::Record,
        label: "Record",
        icon: IconData::LUCIDE_MIC,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Discover,
        route: Route::Discover,
        label: "Discover",
        icon: IconData::LUCIDE_SHUFFLE,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Settings,
        route: Route::Settings,
        label: "Settings",
        icon: IconData::LUCIDE_SETTINGS,
    },
    NavigationItemConfig {
        destination: DrawerDestination::Docs,
        route: Route::Docs,
        label: "Docs",
        icon: IconData::LUCIDE_INFO,
    },
];

pub fn ordered_drawer_items(order: &[DrawerDestination]) -> Vec<NavigationItemConfig> {
    let mut remaining: Vec<_> = NAVIGATION_ITEMS.into_iter().collect();
    let mut items = Vec::with_capacity(remaining.len());
    for destination in order {
        if let Some(index) = remaining
            .iter()
            .position(|item| item.destination == *destination)
        {
            items.push(remaining.remove(index));
        }
    }
    items.extend(remaining);
    items
}

#[derive(Properties, PartialEq)]
pub struct NavigationItemProps {
    pub route: Route,
    pub label: &'static str,
    pub icon: IconData,
    pub collapsed: bool,
}

#[function_component(NavigationItem)]
fn navigation_item(props: &NavigationItemProps) -> Html {
    let current = use_route::<Route>();
    let selected = active(current.as_ref(), &props.route);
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
            href={format!("#{}", props.route.to_path())}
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

pub fn drawer_item_is_required(route: &Route) -> bool {
    matches!(route, Route::Profile | Route::Settings)
}

pub fn drawer_item_visible(route: &Route, hidden: &[String]) -> bool {
    drawer_item_is_required(route) || !hidden.iter().any(|key| key == &route.to_path())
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
            {for ordered_drawer_items(&settings.drawer_order).into_iter().filter(|item| drawer_item_visible(&item.route, &settings.hidden_drawer_items)).map(|item| html! {
                <NavigationItem
                    key={item.label}
                    route={item.route.clone()}
                    label={item.label}
                    icon={item.icon}
                    collapsed={props.collapsed}
                />
            })}
            {debug_navigation}
        </nav>
    }
}
