use std::collections::BTreeSet;
use std::iter;

use zipeek_plugin_core::{ExercisePluginAvailability, PluginRegistrationError, PluginRegistry, is_valid_code};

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
    InvalidActionQueryParameter(String),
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

    pub fn admits_exercise(&self, owner: Option<&str>, implementation: &str, version: u32) -> bool {
        self.portable.exercise_availability(true, owner, implementation, version)
            == ExercisePluginAvailability::Available
    }

    #[cfg(all(target_arch = "wasm32", feature = "practice"))]
    pub fn exercise_renderer(&self, owner: &str, implementation: &str, version: u32) -> Option<ExerciseRenderer> {
        if !self.admits_exercise(Some(owner), implementation, version) {
            return None;
        }
        self.plugins.iter().find(|plugin| plugin.descriptor.code == owner)?
            .exercises.iter().find(|exercise| exercise.contract.implementation_code == implementation)
            .map(|exercise| exercise.render)
    }

    pub fn register(&mut self, plugin: WebPlugin) -> Result<(), WebRegistrationError> {
        if self.portable.contains(plugin.descriptor.code) {
            return Err(WebRegistrationError::Plugin(PluginRegistrationError::DuplicateCode(
                plugin.descriptor.code.to_owned(),
            )));
        }
        self.validate_contributions(&plugin)?;
        let contracts: Vec<_> = plugin.exercises.iter().map(|exercise| exercise.contract).collect();
        self.portable
            .register(plugin.descriptor, &contracts)
            .map_err(WebRegistrationError::Plugin)?;
        self.plugins.push(plugin);
        Ok(())
    }

    pub fn resolve_path(&self, path: &str) -> Option<ResolvedRoute<'static>> {
        self.plugins.iter().find_map(|plugin| {
            let routes = plugin.routes;
            routes
                .iter()
                .find(|route| route.matches_path(path))
                .map(|route| ResolvedRoute {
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

    pub fn lexical_entry_actions(
        &self,
        entry_id: i32,
    ) -> impl Iterator<Item = LexicalEntryActionLink> + '_ {
        self.plugins.iter().flat_map(move |plugin| {
            plugin.routes.iter().filter_map(move |route| {
                let action = route.lexical_entry_action.as_ref()?;
                if entry_id <= 0 {
                    return None;
                }
                Some(LexicalEntryActionLink {
                    id: format!("{}.{}", plugin.descriptor.code, route.id),
                    href: format!("#{}?{}={entry_id}", route.path, action.query_parameter),
                    label: action.label,
                    icon: action.icon,
                })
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
            if let Some(action) = &route.lexical_entry_action {
                if action.label.trim().is_empty() {
                    return Err(WebRegistrationError::EmptyLabel(route.id.to_owned()));
                }
                let parameter = action.query_parameter;
                if parameter.is_empty()
                    || !parameter.bytes().all(|byte| {
                        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_'
                    })
                {
                    return Err(WebRegistrationError::InvalidActionQueryParameter(
                        parameter.to_owned(),
                    ));
                }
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
    use zipeek_plugin_core::{ExerciseContribution, PluginDescriptor};

    fn render() -> Html {
        Html::default()
    }

    fn render_write() -> Html {
        yew::html! { {"write"} }
    }

    fn render_recognize() -> Html {
        yew::html! { {"recognize"} }
    }

    const ROUTES: &[PluginRoute] = &[
        PluginRoute {
            id: "write",
            path: "/hanzi-studio",
            aliases: &["/write-hanzi"],
            title: "Hanzi Studio",
            workspace: WorkspaceLayout::Compact,
            render: render_write,
            requires_word_sets: true,
            lexical_entry_action: Some(LexicalEntryAction {
                label: "Write",
                icon: IconData::LUCIDE_PENCIL,
                query_parameter: "word_id",
            }),
        },
        PluginRoute {
            id: "recognize",
            path: "/hanzi-studio/recognize",
            aliases: &["/recognize-hanzi"],
            title: "Hanzi Studio",
            workspace: WorkspaceLayout::Compact,
            render: render_recognize,
            requires_word_sets: true,
            lexical_entry_action: None,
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
            exercises: &[],
        }
    }

    #[test]
    fn exercise_registration_is_atomic_with_routes() {
        const EXERCISES: &[WebExerciseContribution] = &[WebExerciseContribution {
            contract: ExerciseContribution { implementation_code: "write-hanzi", contract_version: 1 },
            #[cfg(all(target_arch = "wasm32", feature = "practice"))]
            render: |_| yew::Html::default(),
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        let mut hanzi = plugin("hanzi", ROUTES, NAVIGATION);
        hanzi.exercises = EXERCISES;
        assert!(!registry.admits_exercise(Some("hanzi"), "write-hanzi", 1));
        registry.register(hanzi).unwrap();
        assert!(registry.admits_exercise(Some("hanzi"), "write-hanzi", 1));
        assert!(!registry.admits_exercise(Some("hanzi"), "write-hanzi", 2));
        let mut other = plugin("other", &[], &[]);
        other.exercises = EXERCISES;
        assert_eq!(registry.register(other), Err(WebRegistrationError::Plugin(
            PluginRegistrationError::DuplicateExercise("write-hanzi".to_owned())
        )));
        assert!(!registry.portable().contains("other"));
        assert!(registry.admits_exercise(Some("hanzi"), "write-hanzi", 1));
    }

    #[cfg(all(target_arch = "wasm32", feature = "practice"))]
    #[test]
    fn renderer_resolution_checks_owner_identity_and_version() {
        const EXERCISES: &[WebExerciseContribution] = &[WebExerciseContribution {
            contract: ExerciseContribution { implementation_code: "write-hanzi", contract_version: 1 },
            render: |_| Html::default(),
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert!(registry.exercise_renderer("hanzi", "write-hanzi", 1).is_none());
        let mut contribution = plugin("hanzi", ROUTES, NAVIGATION);
        contribution.exercises = EXERCISES;
        registry.register(contribution).unwrap();
        assert!(registry.exercise_renderer("hanzi", "write-hanzi", 1).is_some());
        assert!(registry.exercise_renderer("hanzi", "write-hanzi", 2).is_none());
        assert!(registry.exercise_renderer("other", "write-hanzi", 1).is_none());
        assert!(registry.exercise_renderer("hanzi", "build-hanzi", 1).is_none());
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
        assert_eq!(registry.portable().exercise_availability(true, Some("hanzi"), "write-hanzi", 1), ExercisePluginAvailability::MissingImplementation("write-hanzi".to_owned()));
    }

    #[test]
    fn route_metadata_and_renderer_are_available_only_after_registration() {
        let mut registry = WebPluginRegistry::new(RESERVED);
        for route in ROUTES {
            assert!(registry.resolve_path(route.path).is_none());
            for alias in route.aliases {
                assert!(registry.resolve_path(alias).is_none());
            }
        }
        registry.register(plugin("hanzi", ROUTES, NAVIGATION)).unwrap();
        for route in ROUTES {
            for path in iter::once(route.path).chain(route.aliases.iter().copied()) {
                let resolved = registry.resolve_path(path).unwrap();
                assert!(std::ptr::eq(resolved.route, route));
                assert_eq!(resolved.route.title, route.title);
                assert_eq!(resolved.route.workspace, WorkspaceLayout::Compact);
                assert_eq!((resolved.route.render)(), yew::html! { {route.id} });
            }
        }
        assert!(registry.resolve_path("/hanzi-studio/missing").is_none());
        assert!(registry.resolve_path("/hanzi-studio?word_id=17").is_none());
        assert!(registry.resolve_path("/browse/17").is_none());
    }

    #[test]
    fn lexical_actions_and_route_capabilities_follow_registration() {
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert_eq!(registry.lexical_entry_actions(17).count(), 0);
        registry.register(plugin("hanzi", ROUTES, NAVIGATION)).unwrap();
        let actions: Vec<_> = registry.lexical_entry_actions(17).collect();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].id, "hanzi.write");
        assert_eq!(actions[0].href, "#/hanzi-studio?word_id=17");
        assert_eq!(actions[0].label, "Write");
        assert_eq!(registry.lexical_entry_actions(0).count(), 0);
        assert_eq!(registry.lexical_entry_actions(-1).count(), 0);
        assert!(registry.resolve_path("/write-hanzi").unwrap().route.requires_word_sets);
    }

    #[test]
    fn rejects_invalid_lexical_action_without_registering_plugin() {
        const INVALID: &[PluginRoute] = &[PluginRoute {
            id: "feature",
            path: "/feature",
            aliases: &[],
            title: "Feature",
            workspace: WorkspaceLayout::Standard,
            render,
            requires_word_sets: false,
            lexical_entry_action: Some(LexicalEntryAction {
                label: "Write",
                icon: IconData::LUCIDE_PENCIL,
                query_parameter: "word&id",
            }),
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert_eq!(registry.register(plugin("other", INVALID, &[])), Err(WebRegistrationError::InvalidActionQueryParameter("word&id".to_owned())));
        assert!(!registry.portable().contains("other"));
        assert_eq!(registry.lexical_entry_actions(17).count(), 0);
    }

    #[test]
    fn rejects_conflicting_registration_without_leaking_plugin_ownership() {
        let mut registry = WebPluginRegistry::new(RESERVED);
        registry.register(plugin("hanzi", ROUTES, NAVIGATION)).unwrap();
        assert_eq!(registry.register(plugin("other", ROUTES, NAVIGATION)), Err(WebRegistrationError::DuplicatePath("/hanzi-studio".to_owned())));
        assert_eq!(registry.portable().exercise_availability(true, Some("other"), "write-hanzi", 1), ExercisePluginAvailability::MissingOwner("other".to_owned()));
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
            requires_word_sets: false,
            lexical_entry_action: None,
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
            requires_word_sets: false,
            lexical_entry_action: None,
        }];
        let mut registry = WebPluginRegistry::new(RESERVED);
        assert_eq!(registry.register(plugin("other", DUPLICATE, &[])), Err(WebRegistrationError::DuplicatePath("/feature".to_owned())));
        for path in ["/", "feature", "/feature/", "/feature//item", "/feature?x=1", "/feature#x", "/../feature", "/%66eature"] {
            assert!(!valid_path(path), "{path}");
        }
        assert!(valid_path("/feature/item-2"));
    }
}
