use js_sys::encode_uri_component;
use serde_json::Value;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::services::database::{TableColumn, TablePreview, TableSort, TABLE_PAGE_SIZE};

use super::super::sql::as_csv_with_columns;

pub(super) fn cell_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Null => "NULL".into(),
        other => other.to_string(),
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct PreviewProps {
    pub preview: TablePreview,
    pub page: usize,
    pub sort: Option<TableSort>,
    pub on_page: Callback<usize>,
    pub on_sort: Callback<String>,
}

#[function_component(TablePreviewGrid)]
pub(super) fn table_preview_grid(props: &PreviewProps) -> Html {
    let inspected = use_state(|| None::<(String, String)>);

    let previous = {
        let on_page = props.on_page.clone();
        let page = props.page;
        Callback::from(move |_: MouseEvent| on_page.emit(page.saturating_sub(1)))
    };
    let next = {
        let on_page = props.on_page.clone();
        let page = props.page;
        Callback::from(move |_: MouseEvent| on_page.emit(page.saturating_add(1)))
    };
    let close_inspector = {
        let inspected = inspected.clone();
        Callback::from(move |_: MouseEvent| inspected.set(None))
    };
    let export = format!(
        "data:text/csv;charset=utf-8,{}",
        encode_uri_component(&as_csv_with_columns(&props.preview.rows, &props.preview.columns))
    );

    html! {
        <div data-debug-table-preview="" class="flex min-h-0 flex-1 flex-col gap-2">
            <div class="min-h-0 flex-1 overflow-auto rounded-lg border border-line">
                <table class="min-w-full border-collapse text-left text-xs">
                    <thead class="sticky top-0 z-[1] bg-raised">
                        <tr>
                            {for props.preview.columns.iter().map(|column| {
                                let active = props.sort.as_ref().filter(|sort| sort.column == column.as_str());
                                let aria_sort = match active {
                                    Some(sort) if sort.descending => "descending",
                                    Some(_) => "ascending",
                                    None => "none",
                                };
                                let sort_icon = match active {
                                    Some(sort) if sort.descending => IconData::LUCIDE_ARROW_DOWN,
                                    Some(_) => IconData::LUCIDE_ARROW_UP,
                                    None => IconData::LUCIDE_ARROW_UP_DOWN,
                                };
                                let on_sort = props.on_sort.clone();
                                let name = column.clone();
                                let onclick = Callback::from(move |_: MouseEvent| on_sort.emit(name.clone()));
                                html! {
                                    <th key={column.clone()} scope="col" aria-sort={aria_sort}
                                        class="whitespace-nowrap border-b border-line p-0">
                                        <button type="button" {onclick} aria-label={format!("Sort by {column}")}
                                            title={format!("Sort by {column}")}
                                            class="flex min-h-10 w-full items-center justify-between gap-3 px-3 text-left font-semibold hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                                            <span>{column}</span>
                                            <Icon data={sort_icon} width="13" height="13" class={if active.is_some() { "text-foreground" } else { "text-muted" }} />
                                        </button>
                                    </th>
                                }
                            })}
                        </tr>
                    </thead>
                    <tbody>
                        {for props.preview.rows.iter().enumerate().map(|(index, row)| html! {
                            <tr key={index} class="border-b border-line/60 even:bg-surface/40 hover:bg-accent-soft/40">
                                {for props.preview.columns.iter().map(|column| {
                                    let value = row.get(column).map(cell_text).unwrap_or_default();
                                    let inspected = inspected.clone();
                                    let name = column.clone();
                                    let content = value.clone();
                                    let onclick = Callback::from(move |_: MouseEvent| inspected.set(Some((name.clone(), content.clone()))));
                                    html! {
                                        <td key={column.clone()} class="max-w-64 p-0">
                                            <button type="button" {onclick} title="Inspect complete cell value"
                                                class="block min-h-9 w-full truncate px-3 py-2 text-left focus-visible:outline-2 focus-visible:outline-accent">
                                                {value}
                                            </button>
                                        </td>
                                    }
                                })}
                            </tr>
                        })}
                    </tbody>
                </table>
                {if props.preview.rows.is_empty() {
                    html! { <p role="status" class="p-4 text-sm text-muted">{"No rows in this table page"}</p> }
                } else {
                    Html::default()
                }}
            </div>
            <div class="flex shrink-0 items-center justify-between gap-2 text-xs text-muted">
                <span role="status" data-debug-table-page="">
                    {if props.preview.rows.is_empty() {
                        format!("{} rows total · Page {}", props.preview.total_rows, props.page + 1)
                    } else {
                        format!(
                            "{}-{} of {} rows · Page {}",
                            props.page.saturating_mul(TABLE_PAGE_SIZE).saturating_add(1),
                            props.page.saturating_mul(TABLE_PAGE_SIZE).saturating_add(props.preview.rows.len()),
                            props.preview.total_rows,
                            props.page + 1,
                        )
                    }}
                </span>
                <div class="flex items-center gap-1">
                    <a href={export} download="zipeek-table-preview.csv" title="Export displayed rows as CSV"
                        aria-label="Export displayed rows as CSV"
                        class="inline-flex size-9 items-center justify-center rounded-lg border border-line hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_DOWNLOAD} width="16" height="16" />
                    </a>
                    <button type="button" aria-label="Previous table page" title="Previous page" disabled={props.page == 0}
                        onclick={previous} class="inline-flex size-9 items-center justify-center rounded-lg border border-line disabled:opacity-35 focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="17" height="17" />
                    </button>
                    <button type="button" aria-label="Next table page" title="Next page" disabled={!props.preview.has_more}
                        onclick={next} class="inline-flex size-9 items-center justify-center rounded-lg border border-line disabled:opacity-35 focus-visible:outline-2 focus-visible:outline-accent">
                        <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="17" height="17" />
                    </button>
                </div>
            </div>
            {if let Some((name, value)) = &*inspected {
                html! {
                    <section aria-label="Full cell value" class="shrink-0 rounded-lg border border-line bg-raised p-3 shadow-lg">
                        <div class="flex items-center justify-between gap-2">
                            <strong class="min-w-0 truncate text-sm">{name}</strong>
                            <button type="button" onclick={close_inspector} aria-label="Close cell inspector"
                                class="inline-flex size-8 items-center justify-center rounded-md border border-line focus-visible:outline-2 focus-visible:outline-accent">
                                <Icon data={IconData::LUCIDE_X} width="15" height="15" />
                            </button>
                        </div>
                        <pre class="mt-2 max-h-40 overflow-auto whitespace-pre-wrap break-all text-xs">{value}</pre>
                    </section>
                }
            } else {
                Html::default()
            }}
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct StructureProps {
    pub columns: Vec<TableColumn>,
}

#[function_component(TableStructure)]
pub(super) fn table_structure(props: &StructureProps) -> Html {
    html! {
        <div data-debug-table-structure="" class="min-h-0 flex-1 overflow-auto rounded-lg border border-line">
            <table class="w-full border-collapse text-left text-sm">
                <thead class="sticky top-0 bg-raised">
                    <tr>
                        <th scope="col" class="p-3">{"Column"}</th>
                        <th scope="col" class="p-3">{"Type"}</th>
                        <th scope="col" class="p-3">{"Nullable"}</th>
                    </tr>
                </thead>
                <tbody>
                    {for props.columns.iter().map(|column| html! {
                        <tr key={column.ordinal} class="border-t border-line hover:bg-accent-soft/40">
                            <td class="p-3 font-mono">{&column.name}</td>
                            <td class="p-3 font-mono">{&column.data_type}</td>
                            <td class="p-3">{if column.nullable { "Yes" } else { "No" }}</td>
                        </tr>
                    })}
                </tbody>
            </table>
        </div>
    }
}
