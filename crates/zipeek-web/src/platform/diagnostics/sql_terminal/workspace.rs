use yew::prelude::*;

use super::inspector::InspectorPanel;
use super::inspector_state::InspectorState;
use super::state::WorkspaceState;

#[function_component(SqlTerminal)]
pub fn sql_terminal() -> Html {
    let workspace = use_reducer(WorkspaceState::default);
    let inspector = use_reducer(InspectorState::default);
    html! {
        <section
            data-debug-sql-terminal=""
            class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden border border-line bg-raised"
        >
            <InspectorPanel
                inspector={inspector}
                workspace={workspace}
            />
        </section>
    }
}
