use crate::platform::diagnostics::DatabaseDebugService;
use crate::shared::request_lifecycle::use_request_scope;

use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::platform::diagnostics::use_database_debug_service;

use super::catalog::{InspectorMode, InspectorResult};
use super::inspector_state::{InspectorAction, InspectorState};
use super::inspector_view::InspectorView;
use super::state::WorkspaceState;

#[derive(Properties, PartialEq)]
pub struct InspectorProps {
    pub(super) inspector: UseReducerHandle<InspectorState>,
    pub(super) workspace: UseReducerHandle<WorkspaceState>,
}

#[function_component(InspectorPanel)]
pub fn inspector_panel(props: &InspectorProps) -> Html {
    let queries = use_database_debug_service();
    let inspector = props.inspector.clone();

    use_inspector_catalog(queries.clone(), inspector.clone());
    use_inspector_request(queries, inspector);

    html! {
        <InspectorView inspector={props.inspector.clone()} workspace={props.workspace.clone()} />
    }
}

#[hook]
fn use_inspector_catalog(
    queries: DatabaseDebugService,
    inspector: UseReducerHandle<InspectorState>,
) {
    let requests = use_request_scope();
    use_effect_with((queries, inspector.refresh), move |(queries, _)| {
        let ticket = requests.begin();
        let queries = queries.clone();
        spawn_local(async move {
            let result = queries
                .list_tables()
                .await
                .map_err(|error| error.to_string());
            if ticket.complete() {
                inspector.dispatch(InspectorAction::CatalogLoaded(result));
            }
        });
        move || requests.invalidate()
    });
}

#[hook]
fn use_inspector_request(
    queries: DatabaseDebugService,
    inspector: UseReducerHandle<InspectorState>,
) {
    let requests = use_request_scope();
    use_effect_with((queries, inspector.request()), move |(queries, request)| {
        let ticket = requests.begin();
        if request.mode != InspectorMode::Sql {
            inspector.dispatch(InspectorAction::Loading(request.clone()));
            if let Some(table) = request.table.clone() {
                let request = request.clone();
                let queries = queries.clone();
                spawn_local(async move {
                    let result = match request.mode {
                        InspectorMode::Data => queries
                            .preview_table(
                                &table,
                                request.page,
                                request.size,
                                request.sort.as_ref(),
                            )
                            .await
                            .map(InspectorResult::Preview),
                        InspectorMode::Structure => queries
                            .table_structure(&table)
                            .await
                            .map(InspectorResult::Structure),
                        InspectorMode::Sql => return,
                    };
                    if ticket.complete() {
                        inspector.dispatch(InspectorAction::Loaded(
                            request,
                            result
                                .unwrap_or_else(|error| InspectorResult::Failed(error.to_string())),
                        ));
                    }
                });
            }
        }
        move || requests.invalidate()
    });
}
