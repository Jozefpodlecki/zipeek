use super::cell_interactions::{CellInteractionState, CellOverlay, GridCell, use_cell_copy};
use serde_json::{Map, Value};
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::export::ExportButtons;
use crate::platform::diagnostics::sql::MAX_ROWS;
use zipeek_services::file_export::ExportSource;

use super::state::QueryResult;

pub fn render_result(result: &QueryResult, statement: &str, query_id: u64) -> Html {
    match result {
        QueryResult::Running => {
            html! { <p role="status" class="flex items-center gap-2 text-sm text-muted"><Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" class="animate-spin motion-reduce:animate-none" />{"Executing query"}</p> }
        }
        QueryResult::Failed(message) => {
            html! { <p role="alert" data-debug-sql-error="" class="flex items-start gap-2 text-sm text-foreground"><Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="17" height="17" />{message}</p> }
        }
        QueryResult::Ready(rows) if rows.is_empty() => {
            html! { <p role="status" class="text-sm text-muted">{"No rows returned"}</p> }
        }
        QueryResult::Ready(rows) => {
            let columns: Vec<String> = rows[0].keys().cloned().collect();
            html! {
                <div data-debug-sql-results="" class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span role="status" class="text-xs text-muted">{format!("{} rows (limit {MAX_ROWS})", rows.len())}</span>
                        <ExportButtons statement={statement.to_owned()} name={format!("query-{query_id}")} columns={columns.clone()} source={ExportSource::QueryResults} />
                    </div>
                    <QueryResultGrid key={format!("{query_id}-{statement}")} rows={rows.clone()} columns={columns} />
                </div>
            }
        }
    }
}

#[derive(Properties, PartialEq)]
struct QueryResultGridProps {
    rows: Vec<Map<String, Value>>,
    columns: Vec<String>,
}

#[function_component(QueryResultGrid)]
fn query_result_grid(props: &QueryResultGridProps) -> Html {
    let state = use_reducer_eq(CellInteractionState::default);
    let copy = use_cell_copy();
    {
        let dispatcher = state.dispatcher();
        use_effect_with(props.rows.clone(), move |_| {
            dispatcher.dispatch(super::cell_interactions::CellAction::Clear)
        });
    }
    html! {
        <>
            <div class="overflow-x-auto rounded-md border border-line">
                <table class="w-full border-collapse text-left text-xs">
                    <thead class="sticky top-0 bg-raised"><tr>{for props.columns.iter().map(|column| html! { <th key={column.clone()} class="whitespace-nowrap border-b border-line p-2">{column}</th> })}</tr></thead>
                    <tbody>{for props.rows.iter().enumerate().map(|(index, row)| {
                        let row = Rc::new(row.clone());
                        html! {
                            <tr key={index} class="hover:bg-raised">{for props.columns.iter().map(|column| html! {
                                <GridCell key={column.clone()} row_index={index} row={row.clone()} column={column.clone()} state={state.clone()} copy={copy.clone()} />
                            })}</tr>
                        }
                    })}</tbody>
                </table>
            </div>
            <CellOverlay {state} {copy} />
        </>
    }
}
