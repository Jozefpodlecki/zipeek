use std::collections::BTreeSet;
use std::iter;

use zipeek_plugin_core::{PluginRegistrationError, PluginRegistry, is_valid_code};

use crate::contribution::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WebRegistrationError {
    Plugin(PluginRegistrationError),
    InvalidRouteId(String),
    DuplicateRouteId(String),
    InvalidPath(String),
    ReservedPath(String),
    DuplicatePath(String),
    EmptyTitle(String),
    InvalidNavigationId(String),
    DuplicateNavigationId(String),
    EmptyLabel(String),
    UnknownNavigationRoute(String),
    ConflictingNavigationRoute(String),
}

pub struct ResolvedRoute<'a> {
    pub plugin_code: &'static str,
    pub route: &'a PluginRoute,
}

pub struct RegisteredNavigation<'a> {
    pub plugin_code: &'static str,
    pub contribution: &'a NavigationContribution,
}

impl RegisteredNavigation<'_> {
    pub fn destination_id(&self) -> String {
        format!("{}.{}", self.plugin_code, self.contribution.id)
    }
}

pub struct WebPluginRegistry {
    plugins: Vec<WebPlugin>,
    portable: PluginRegistry,
    reserved_routes: &'static [ReservedRoute],
}

impl WebPluginRegistry {
    pub fn new(reserved_routes: &'static [ReservedRoute]) -> Self {
        Self {
            plugins: Vec::new(),
            portable: PluginRegistry::default(),
            reserved_routes,
        }
    }

    pub fn portable(&self) -> &PluginRegistry {
        &self.portable
    }

    pub fn register(&mut self, plugin: WebPlugin) -> Result<(), WebRegistrationError> {
        if self.portable.contains(plugin.descriptor.code) {
            return Err(WebRegistrationError::Plugin(PluginRegistrationError::DuplicateCode(
                plugin.descriptor.code.to_owned(),
            )));
        }
        self.validate_contributions(&plugin)?;
        self.portable
            .register(plugin.descriptor)
            .map_err(WebRegistrationError::Plugin)?;
        self.plugins.push(plugin);
        Ok(())
    }

    pub fn resolve_path(&self, path: &str) -> Option<ResolvedRoute<'_>> {
        self.plugins.iter().find_map(|plugin| {
            plugin.routes.iter().find(|route| route.matches_path(path)).map(|route| ResolvedRoute {
                plugin_code: plugin.descriptor.code,
                route,
            })
        })
    }

    pub fn route(&self, plugin_code: &str, route_id: &str) -> Option<&PluginRoute> {
        self.plugins.iter().find(|plugin| plugin.descriptor.code == plugin_code)?
            .routes.iter().find(|route| route.id == route_id)
    }

    pub fn navigation(&self) -> impl Iterator<Item = RegisteredNavigation<'_>> {
        self.plugins.iter().flat_map(|plugin| {
            plugin.navigation.iter().map(move |contribution| RegisteredNavigation {
                plugin_code: plugin.descriptor.code,
                contribution,
            })
        })
    }

    fn validate_contributions(&self, plugin: &WebPlugin) -> Result<(), WebRegistrationError> {
        let mut route_ids = BTreeSet::new();
        let mut paths = BTreeSet::new();
        for route in plugin.routes {
            if !is_valid_code(route.id) {
                return Err(WebRegistrationError::InvalidRouteId(route.id.to_owned()));
            }
            if !route_ids.insert(route.id) {
                return Err(WebRegistrationError::DuplicateRouteId(route.id.to_owned()));
            }
            if route.title.trim().is_empty() {
                return Err(WebRegistrationError::EmptyTitle(route.id.to_owned()));
            }
            for path in iter::once(route.path).chain(route.aliases.iter().copied()) {
                if !valid_path(path) {
                    return Err(WebRegistrationError::InvalidPath(path.to_owned()));
                }
                if self.reserved_routes.iter().any(|reserved| reserved.matches(path)) {
                    return Err(WebRegistrationError::ReservedPath(path.to_owned()));
                }
                if !paths.insert(path) || self.resolve_path(path).is_some() {
                    return Err(WebRegistrationError::DuplicatePath(path.to_owned()));
                }
            }
        }
        let mut navigation_ids = BTreeSet::new();
        let mut active_routes = BTreeSet::new();
        for item in plugin.navigation {
            if !is_valid_code(item.id) {
                return Err(WebRegistrationError::InvalidNavigationId(item.id.to_owned()));
            }
            if !navigation_ids.insert(item.id) {
                return Err(WebRegistrationError::DuplicateNavigationId(item.id.to_owned()));
            }
            if item.label.trim().is_empty() {
                return Err(WebRegistrationError::EmptyLabel(item.id.to_owned()));
            }
            for route_id in iter::once(item.route_id).chain(item.additional_active_routes.iter().copied()) {
                if !route_ids.contains(route_id) {
                    return Err(WebRegistrationError::UnknownNavigationRoute(route_id.to_owned()));
                }
                if !active_routes.insert(route_id) {
                    return Err(WebRegistrationError::ConflictingNavigationRoute(route_id.to_owned()));
                }
            }
        }
        Ok(())
    }
}

fn valid_path(path: &str) -> bool {
    path.strip_prefix('/').is_some_and(|tail| tail.split('/').all(is_valid_code))
}

#[cfg(test)]
mod tests {
    use super::*;
    use yew::Html;
    use yew_icons::IconData;
    use zipeek_plugin_core::{ExercisePluginAvailability, PluginDescriptor};

    fn render() -> Html {
        Html::default()
    }

    const ROUTES: &[PluginRoute] = &[
        PluginRoute {
            id: "write",
            path: "/hanzi-studio",
            aliases: &["/write-hanzi"],
            title: "Hanzi Studio",
            workspace: WorkspaceLayout::Compact,
            render,
        },
        PluginRoute {
            id: "recognize",
            path: "/hanzi-studio/recognize",
            aliases: &["/recognize-hanzi"],
            title: "Hanzi Studio",
            workspace: WorkspaceLayout::Compact,
            render,
        },
    ];
    const NAVIGATION: &[NavigationContribution] = &[NavigationContribution {
        id: "studio",
        label: "Hanzi Studio",
        icon: IconData::LUCIDE_PEN_TOOL,
        route_id: "write",
        additional_active_routes: &["recognize"],
        default_visible: true,
    }];
    const RESERVED: &[ReservedRoute] = &[
        ReservedRoute::Exact("/"),
        ReservedRoute::Subtree("/practice"),
        ReservedRoute::Subtree("/browse"),
    ];

    fn plugin(code: &'static str, routes: &'static [PluginRoute], navigation: &'static [NavigationContribution]) -> WebPlugin {
        WebPlugin {
            descriptor: PluginDescriptor { code, name: code },
            routes,
            navigation,
        }
    }

    #[test]
    fn resolves_canonical_and_alias_paths_and_drawer_membership() {
        let mut registry = WebPluginRegistry::new(RESERVED);
        registry.register(plugin("hanzi", ROUTES, NAVIGATION)).unwrap();
        let route = registry.resolve_path("/recognize-hanzi").unwrap();
        assert_eq!(route.plugin_code, "hanzi");
        assert_eq!(route.route.id, "recognize");
        assert_eq!(route.route.workspace, WorkspaceLayout::Compact);
        assert_eq!(registry.route("hanzi", "write").unwrap().path, "/hanzi-studio");
        let nav = registry.navigation().next().unwrap();
        assert_eq!(nav.destination_id(), "hanzi.studio");
        assert!(nav.contribution.is_active(route.route.id));
        assert!(registry.resolve_path("/unknown").is_none());
        assert_eq!(registry.portable().exercise_availability(true, Some("hanzi")), ExercisePluginAvailability::Available);
    }

    #[test]
    fn rejects_conflicting_registration_without_leaking_plugin_ownership() {
        let mut registry = WebPluginRegistry::new(RESERVED);
        registry.register(plugin("hanzi", ROUTES, NAVIGATION)).unwrap();
        assert_eq!(registry.register(plugin("other", ROUTES, NAVIGATION)), Err(WebRegistrationError::DuplicatePath("/hanzi-studio".to_owned())));
        assert_eq!(registry.portable().exercise_availability(true, Some("other")), ExercisePluginAvailability::MissingOwner("other".to_owned()));
        assert_eq!(registry.navigation().count(), 1);
        assert_eq!(registry.register(plugin("hanzi", ROUTES, NAVIGATION)), Err(WebRegistrationError::Plugin(PluginRegistrationError::DuplicateCode("hanzi".to_owned()))));
    }

    #[test]
    fn rejects_reserved_subtrees_and_unknown_navigation_targets() {
        const CONFLICT: &[PluginRoute] = &[PluginRoute {
            id: "feature",
            path: "/feature",
            aliases: &["/practice/session"],
            title: "Feature",
            workspace: WorkspaceLayout::Standard,
            render,
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert_eq!(registry.register(plugin("other", CONFLICT, &[])), Err(WebRegistrationError::ReservedPath("/practice/session".to_owned())));
        assert_eq!(registry.register(plugin("other", &[], NAVIGATION)), Err(WebRegistrationError::UnknownNavigationRoute("write".to_owned())));
        assert!(!registry.portable().contains("other"));
        assert!(!ReservedRoute::Subtree("/practice").matches("/practice-tools"));
        assert!(registry.resolve_path("/feature").is_none());
    }

    #[test]
    fn rejects_duplicate_aliases_and_noncanonical_paths() {
        const DUPLICATE: &[PluginRoute] = &[PluginRoute {
            id: "feature",
            path: "/feature",
            aliases: &["/feature"],
            title: "Feature",
            workspace: WorkspaceLayout::Standard,
            render,
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert_eq!(registry.register(plugin("other", DUPLICATE, &[])), Err(WebRegistrationError::DuplicatePath("/feature".to_owned())));
        for path in ["/", "feature", "/feature/", "/feature//item", "/feature?x=1", "/feature#x", "/../feature", "/%66eature"] {
            assert!(!valid_path(path), "{path}");
        }
        assert!(valid_path("/feature/item-2"));
    }
}
