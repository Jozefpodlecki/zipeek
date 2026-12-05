use std::{cell::Cell, rc::Rc};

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

    {
        let queries = queries.clone();
        let inspector = inspector.clone();
        use_effect_with(inspector.refresh, move |_| {
            let active = Rc::new(Cell::new(true));
            let pending = active.clone();
            spawn_local(async move {
                let result = queries
                    .list_tables()
                    .await
                    .map_err(|error| error.to_string());
                if pending.get() {
                    inspector.dispatch(InspectorAction::CatalogLoaded(result));
                }
            });
            move || active.set(false)
        });
    }

    {
        let queries = queries.clone();
        let inspector = inspector.clone();
        let dependencies = inspector.request();
        use_effect_with(dependencies, move |request| {
            let active = Rc::new(Cell::new(true));
            if request.mode != InspectorMode::Sql {
                inspector.dispatch(InspectorAction::Loading(request.clone()));
                if let Some(table) = request.table.clone() {
                    let pending = active.clone();
                    let request = request.clone();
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
                        if pending.get() {
                            inspector.dispatch(InspectorAction::Loaded(
                                request,
                                result.unwrap_or_else(|error| {
                                    InspectorResult::Failed(error.to_string())
                                }),
                            ));
                        }
                    });
                }
            }
            move || active.set(false)
        });
    }

    html! {
        <InspectorView inspector={props.inspector.clone()} workspace={props.workspace.clone()} />
    }
}
