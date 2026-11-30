use js_sys::encode_uri_component;
use serde_json::Value;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::pages::system::debug::sql::{MAX_ROWS, as_csv};

use super::state::QueryResult;

pub(super) fn render_result(result: &QueryResult) -> Html {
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
            let csv_url = format!(
                "data:text/csv;charset=utf-8,{}",
                encode_uri_component(&as_csv(rows))
            );
            html! {
                <div data-debug-sql-results="" class="space-y-3">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                        <span role="status" class="text-xs text-muted">{format!("{} rows (limit {MAX_ROWS})", rows.len())}</span>
                        <a data-debug-sql-export="" href={csv_url} download="zipeek-dictionary-preview.csv" title="Export displayed rows as CSV" aria-label="Export displayed rows as CSV" class="inline-flex size-9 items-center justify-center rounded-md border border-line hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_DOWNLOAD} width="16" height="16" />
                        </a>
                    </div>
                    <div class="overflow-x-auto rounded-md border border-line">
                        <table class="w-full border-collapse text-left text-xs">
                            <thead class="sticky top-0 bg-raised"><tr>{for columns.iter().map(|column| html! { <th class="whitespace-nowrap border-b border-line p-2">{column}</th> })}</tr></thead>
                            <tbody>{for rows.iter().map(|row| html! {
                                <tr class="hover:bg-raised">{for columns.iter().map(|column| html! {
                                    <td class="max-w-64 truncate border-b border-line p-2" title={row.get(column).map(display_cell).unwrap_or_default()}>{row.get(column).map(display_cell).unwrap_or_default()}</td>
                                })}</tr>
                            })}</tbody>
                        </table>
                    </div>
                </div>
            }
        }
    }
}

fn display_cell(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

