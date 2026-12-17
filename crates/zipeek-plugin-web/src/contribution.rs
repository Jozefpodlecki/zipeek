#[cfg(all(target_arch = "wasm32", feature = "practice"))]
use crate::practice::ExerciseRenderRequest;
use yew::Html;
use yew_icons::IconData;
use zipeek_plugin_core::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkspaceLayout {
    Standard,
    Compact,
}

pub struct PluginRoute {
    pub id: &'static str,
    pub path: &'static str,
    pub aliases: &'static [&'static str],
    pub title: &'static str,
    pub workspace: WorkspaceLayout,
    pub render: fn() -> Html,
    pub requires_word_sets: bool,
    pub lexical_entry_action: Option<LexicalEntryAction>,
}

impl PluginRoute {
    pub fn matches_path(&self, path: &str) -> bool {
        self.path == path || self.aliases.contains(&path)
    }
}

pub struct LexicalEntryAction {
    pub label: &'static str,
    pub icon: IconData,
    pub query_parameter: &'static str,
}

pub struct LexicalEntryActionLink {
    pub id: String,
    pub href: String,
    pub label: &'static str,
    pub icon: IconData,
}

pub struct NavigationContribution {
    pub id: &'static str,
    pub label: &'static str,
    pub icon: IconData,
    pub route_id: &'static str,
    pub additional_active_routes: &'static [&'static str],
    pub default_visible: bool,
}

impl NavigationContribution {
    pub fn is_active(&self, route_id: &str) -> bool {
        self.route_id == route_id || self.additional_active_routes.contains(&route_id)
    }
}

#[cfg(all(target_arch = "wasm32", feature = "practice"))]
pub type ExerciseRenderer = fn(&ExerciseRenderRequest<'_>) -> Html;

#[derive(Clone, Copy)]
pub struct WebExerciseContribution {
    pub contract: ExerciseContribution,
    #[cfg(all(target_arch = "wasm32", feature = "practice"))]
    pub render: ExerciseRenderer,
}

#[derive(Clone, Copy)]
pub struct WebPlugin {
    pub descriptor: PluginDescriptor,
    pub routes: &'static [PluginRoute],
    pub navigation: &'static [NavigationContribution],
    pub exercises: &'static [WebExerciseContribution],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservedRoute {
    Exact(&'static str),
    Subtree(&'static str),
}

impl ReservedRoute {
    pub fn matches(self, path: &str) -> bool {
        match self {
            Self::Exact(reserved) => reserved == path,
            Self::Subtree(reserved) => {
                reserved == "/" || reserved == path || path.strip_prefix(reserved).is_some_and(|tail| tail.starts_with('/'))
            }
        }
    }
}
