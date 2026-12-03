use std::rc::Rc;
use super::cell_interactions::{CellAction, CellInteractionState, CellOverlay, GridCell, use_cell_copy};
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::database::queries::TableColumn;
use crate::platform::database::queries::TablePreview;
use crate::platform::database::queries::TableSort;
use crate::platform::database::queries::TABLE_PAGE_SIZE;

use super::export::ExportButtons;
use zipeek_services::file_export::ExportSource;

#[derive(Properties, PartialEq)]
pub(super) struct PreviewProps {
    pub preview: TablePreview,
    pub table: String,
    pub page: usize,
    pub sort: Option<TableSort>,
    pub on_page: Callback<usize>,
    pub on_sort: Callback<String>,
}

#[function_component(TablePreviewGrid)]
pub(super) fn table_preview_grid(props: &PreviewProps) -> Html {
    let cell_state = use_reducer_eq(CellInteractionState::default);
    let copy = use_cell_copy();
    {
        let dispatcher = cell_state.dispatcher();
        use_effect_with((props.table.clone(), props.page, props.sort.clone()), move |_| dispatcher.dispatch(CellAction::Clear));
    }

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
                        {for props.preview.rows.iter().enumerate().map(|(index, row)| {
                            let row = Rc::new(row.clone());
                            html! {
                                <tr key={index} class="border-b border-line/60 even:bg-surface/40 hover:bg-accent-soft/40">
                                    {for props.preview.columns.iter().map(|column| html! {
                                        <GridCell key={column.clone()} row_index={index} row={row.clone()} column={column.clone()} state={cell_state.clone()} copy={copy.clone()} />
                                    })}
                                </tr>
                            }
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
                    <ExportButtons statement={format!("SELECT * FROM \"{}\"", props.table)} name={props.table.clone()} columns={props.preview.columns.clone()} source={ExportSource::TablePreview} />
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
            <CellOverlay state={cell_state} {copy} />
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
