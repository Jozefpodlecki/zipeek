use super::cell_interactions::CellAction;
use super::cell_interactions::*;
use serde_json::{Map, Value};
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::display::*;
use zipeek_ui::typography::Typography;

use super::export::ExportButtons;
use crate::platform::diagnostics::sql::MAX_ROWS;
use zipeek_services::file_export::ExportSource;

use super::pagination::Pagination;
use super::state::QueryResult;
use crate::platform::diagnostics::TablePageSize;

pub fn render_result(result: &QueryResult, statement: &str, query_id: u64) -> Html {
    match result {
        QueryResult::Running => {
            html! {
                <p
                    role="status"
                    class="flex items-center gap-2 text-sm text-muted"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="16"
                        height="16"
                        class="animate-spin motion-reduce:animate-none"
                    />
                    {"Executing query"}
                </p>
            }
        }
        QueryResult::Failed(message) => {
            html! {
                <p
                    role="alert"
                    data-debug-sql-error=""
                    class="flex items-start gap-2 text-sm text-foreground"
                >
                    <Icon
                        data={IconData::LUCIDE_ALERT_TRIANGLE}
                        width="17"
                        height="17"
                    />
                    {message}
                </p>
            }
        }
        QueryResult::Ready(rows) if rows.is_empty() => {
            html! {
                <p
                    role="status"
                    class={Typography::BodyMuted.class()}
                >
                    {"No rows returned"}
                </p>
            }
        }
        QueryResult::Ready(rows) => {
            let columns: Vec<String> = rows[0].keys().cloned().collect();
            html! {
                <div
                    data-debug-sql-results=""
                    class="flex min-h-0 min-w-0 flex-1 flex-col gap-2"
                >
                    <div class="flex shrink-0 flex-wrap items-center justify-between gap-2">
                        <span
                            role="status"
                            class={Typography::Caption.class()}
                        >{format!("{} rows (limit {MAX_ROWS})", rows.len())}</span>
                        <ExportButtons
                            statement={statement.to_owned()}
                            name={format!("query-{query_id}")}
                            columns={columns.clone()}
                            source={ExportSource::QueryResults}
                        />
                    </div>
                    <QueryResultGrid
                        key={format!("{query_id}-{statement}")}
                        rows={rows.clone()}
                        columns={columns}
                    />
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
    let pagination = use_state(|| (0_usize, TablePageSize::default()));
    let (page, size) = *pagination;
    let last = props.rows.len().saturating_sub(1) / size.rows();
    let page = page.min(last);
    let start = page * size.rows();
    let on_page = {
        let pagination = pagination.clone();
        Callback::from(move |page: usize| pagination.set((page.min(last), size)))
    };
    let on_size = {
        let pagination = pagination.clone();
        Callback::from(move |size: TablePageSize| pagination.set((0, size)))
    };
    {
        let dispatcher = state.dispatcher();
        use_effect_with((props.rows.clone(), page, size), move |_| {
            dispatcher.dispatch(CellAction::Clear)
        });
    }
    html! {
        <>
            <div class="min-h-0 flex-1 overflow-auto border border-line">
                <DataTable style={TableStyle::SqlGrid}>
                    <thead class="sticky top-0 bg-raised"><tr>{for props.columns.iter().map(|column| html! {
                        <th
                            key={column.clone()}
                            class="whitespace-nowrap border-b border-line p-2"
                        >
                            {column}
                        </th>
                    })}</tr></thead>
                    <tbody>{for props.rows.iter().skip(start).take(size.rows()).enumerate().map(|(index, row)| {
                        let row = Rc::new(row.clone());
                        html! {
                            <tr
                                key={index}
                                class="hover:bg-raised"
                            >{for props.columns.iter().map(|column| html! {
                                <GridCell
                                    key={column.clone()}
                                    row_index={index}
                                    row={row.clone()}
                                    column={column.clone()}
                                    state={state.clone()}
                                    copy={copy.clone()}
                                />
                            })}</tr>
                        }
                    })}</tbody>
                </DataTable>
            </div>
            <Pagination
                {page}
                {size}
                total={props.rows.len() as u64}
                {on_page}
                {on_size}
            />
            <CellOverlay
                {state}
                {copy}
            />
        </>
    }
}
