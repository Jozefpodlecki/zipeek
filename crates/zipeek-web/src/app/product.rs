use crate::hanzi::{HanziStudio, StudioMode};
use crate::word_sets::WordSetsProvider;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_core::PluginDescriptor;
use zipeek_plugin_web::*;

const RESERVED_ROUTES: &[ReservedRoute] = &[
    ReservedRoute::Exact("/"),
    ReservedRoute::Exact("/sentences"),
    ReservedRoute::Exact("/record"),
    ReservedRoute::Exact("/discover"),
    ReservedRoute::Subtree("/practice"),
    ReservedRoute::Subtree("/games"),
    ReservedRoute::Exact("/translate-sentence"),
    ReservedRoute::Subtree("/browse"),
    ReservedRoute::Exact("/themes"),
    ReservedRoute::Exact("/courses"),
    ReservedRoute::Exact("/stats"),
    ReservedRoute::Exact("/settings"),
    ReservedRoute::Exact("/debug"),
    ReservedRoute::Subtree("/docs"),
    ReservedRoute::Exact("/profile"),
    ReservedRoute::Exact("/404"),
];

const HANZI_ROUTES: &[PluginRoute] = &[
    PluginRoute {
        id: "write",
        path: "/hanzi-studio",
        aliases: &["/write-hanzi"],
        title: "Hanzi Studio",
        workspace: WorkspaceLayout::Compact,
        render: render_write,
    },
    PluginRoute {
        id: "recognize",
        path: "/hanzi-studio/recognize",
        aliases: &["/recognize-hanzi"],
        title: "Hanzi Studio",
        workspace: WorkspaceLayout::Compact,
        render: render_recognize,
    },
];

const HANZI_NAVIGATION: &[NavigationContribution] = &[NavigationContribution {
    id: "studio",
    label: "Hanzi Studio",
    icon: IconData::LUCIDE_PEN_TOOL,
    route_id: "write",
    additional_active_routes: &["recognize"],
    default_visible: true,
}];

pub const DEFAULT_DRAWER_ORDER: &[&str] = &[
    "core.home", "core.profile", "core.stats", "core.practice", "core.courses", "core.browse",
    "hanzi.studio", "core.sentences", "core.games", "core.record", "core.discover",
    "core.settings", "core.docs",
];

fn render_write() -> Html {
    html! { <WordSetsProvider><HanziStudio mode={StudioMode::Write} /></WordSetsProvider> }
}

fn render_recognize() -> Html {
    html! { <WordSetsProvider><HanziStudio mode={StudioMode::Recognize} /></WordSetsProvider> }
}

fn registry() -> WebPluginRegistry {
    let mut registry = WebPluginRegistry::new(RESERVED_ROUTES);
    registry.register(WebPlugin {
        descriptor: PluginDescriptor { code: "hanzi", name: "Hanzi" },
        routes: HANZI_ROUTES,
        navigation: HANZI_NAVIGATION,
    }).expect("valid Mandarin plugin contributions");
    registry
}

thread_local! {
    static WEB_PLUGINS: WebPluginRegistry = registry();
}

pub fn with_web_plugins<T>(read: impl FnOnce(&WebPluginRegistry) -> T) -> T {
    WEB_PLUGINS.with(read)
}
