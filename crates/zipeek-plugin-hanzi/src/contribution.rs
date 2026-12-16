use crate::exercises::{render_build, render_write as render_write_exercise};
use crate::studio::{HanziStudio, StudioMode};
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_plugin_core::{ExerciseContribution, PluginDescriptor};
use zipeek_plugin_web::{LexicalEntryAction, NavigationContribution, PluginRoute, WebExerciseContribution, WebPlugin, WorkspaceLayout};

const HANZI_ROUTES: &[PluginRoute] = &[
    PluginRoute {
        id: "write",
        path: StudioMode::Write.path(),
        aliases: &["/write-hanzi"],
        title: "Hanzi Studio",
        workspace: WorkspaceLayout::Compact,
        render: render_write,
        requires_word_sets: true,
        lexical_entry_action: Some(LexicalEntryAction {
            label: StudioMode::Write.label(),
            icon: IconData::LUCIDE_FILE_TEXT,
            query_parameter: StudioMode::WORD_ID_QUERY,
        }),
    },
    PluginRoute {
        id: "recognize",
        path: StudioMode::Recognize.path(),
        aliases: &["/recognize-hanzi"],
        title: "Hanzi Studio",
        workspace: WorkspaceLayout::Compact,
        render: render_recognize,
        requires_word_sets: true,
        lexical_entry_action: None,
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

const HANZI_EXERCISES: &[WebExerciseContribution] = &[
    WebExerciseContribution {
        contract: ExerciseContribution {
            implementation_code: "write-hanzi",
            contract_version: 1,
        },
        render: render_write_exercise,
    },
    WebExerciseContribution {
        contract: ExerciseContribution {
            implementation_code: "build-hanzi",
            contract_version: 1,
        },
        render: render_build,
    },
];

pub const HANZI_PLUGIN: WebPlugin = WebPlugin {
    descriptor: PluginDescriptor { code: "hanzi", name: "Hanzi" },
    routes: HANZI_ROUTES,
    navigation: HANZI_NAVIGATION,
    exercises: HANZI_EXERCISES,
};

fn render_write() -> Html {
    html! { <HanziStudio mode={StudioMode::Write} /> }
}

fn render_recognize() -> Html {
    html! { <HanziStudio mode={StudioMode::Recognize} /> }
}
