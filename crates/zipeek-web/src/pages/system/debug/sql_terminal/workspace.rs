use yew::prelude::*;

use super::catalog::InspectorMode;
use super::inspector::InspectorPanel;
use super::inspector_state::{InspectorAction, InspectorState};
use super::query_editor::SqlQueryEditor;
use super::state::WorkspaceState;

#[function_component(SqlTerminal)]
pub(in crate::pages::system::debug) fn sql_terminal() -> Html {
    let workspace = use_reducer(WorkspaceState::default);
    let inspector = use_reducer(InspectorState::default);
    let on_execute = {
        let inspector = inspector.clone();
        Callback::from(move |()| inspector.dispatch(InspectorAction::Mode(InspectorMode::Sql)))
    };

    html! {
        <section data-debug-sql-terminal=""
            class="flex min-h-[32rem] flex-1 flex-col overflow-hidden rounded-xl border border-line bg-raised md:min-h-0">
            <InspectorPanel inspector={inspector} workspace={workspace.clone()} />
            <SqlQueryEditor workspace={workspace} on_execute={on_execute} />
        </section>
    }
}
