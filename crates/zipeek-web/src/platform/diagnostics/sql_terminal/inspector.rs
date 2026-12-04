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
        let dependencies = (
            inspector.selected.clone(),
            inspector.page,
            inspector.mode,
            inspector.sort.clone(),
            inspector.refresh,
        );
        use_effect_with(dependencies, move |(selected, page, mode, sort, _)| {
            let active = Rc::new(Cell::new(true));
            if *mode != InspectorMode::Sql {
                inspector.dispatch(InspectorAction::Loading);
                if let Some(table) = selected.clone() {
                    let pending = active.clone();
                    let page = *page;
                    let mode = *mode;
                    let sort = sort.clone();
                    spawn_local(async move {
                        let result = match mode {
                            InspectorMode::Data => queries
                                .preview_table(&table, page, sort.as_ref())
                                .await
                                .map(InspectorResult::Preview),
                            InspectorMode::Structure => queries
                                .table_columns(&table)
                                .await
                                .map(InspectorResult::Structure),
                            InspectorMode::Sql => return,
                        };
                        if pending.get() {
                            inspector.dispatch(InspectorAction::Loaded(result.unwrap_or_else(
                                |error| InspectorResult::Failed(error.to_string()),
                            )));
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
