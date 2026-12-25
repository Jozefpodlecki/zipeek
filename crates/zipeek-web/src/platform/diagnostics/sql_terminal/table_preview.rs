use super::cell_interactions::*;
use std::rc::Rc;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::Button;
use zipeek_ui::display::DataTable;

use super::pagination::Pagination;
use crate::platform::diagnostics::TablePageSize;
use crate::platform::diagnostics::TablePreview;
use crate::platform::diagnostics::TableSort;

use super::export::ExportButtons;
use zipeek_services::file_export::ExportSource;

#[derive(Properties, PartialEq)]
pub struct PreviewProps {
    pub preview: TablePreview,
    pub table: String,
    pub page: usize,
    pub page_size: TablePageSize,
    pub busy: bool,
    pub on_page_size: Callback<TablePageSize>,
    pub sort: Option<TableSort>,
    pub on_page: Callback<usize>,
    pub on_sort: Callback<String>,
}

#[function_component(TablePreviewGrid)]
pub fn table_preview_grid(props: &PreviewProps) -> Html {
    let cell_state = use_reducer_eq(CellInteractionState::default);
    let copy = use_cell_copy();
    {
        let dispatcher = cell_state.dispatcher();
        use_effect_with(
            (
                props.table.clone(),
                props.page,
                props.page_size,
                props.sort.clone(),
            ),
            move |_| dispatcher.dispatch(CellAction::Clear),
        );
    }

    html! {
        <div
            data-debug-table-preview=""
            class="flex min-h-0 flex-1 flex-col gap-2"
        >
            <div class="min-h-0 flex-1 overflow-auto border border-line">
                <DataTable class="min-w-full border-collapse text-left text-xs">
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
                                    <th
                                        key={column.clone()}
                                        scope="col"
                                        aria-sort={aria_sort}
                                        class="whitespace-nowrap border-b border-line p-0"
                                    >
                                        <Button
                                            on_click={onclick}
                                            disabled={props.busy}
                                            label={format!("Sort by {column}")}
                                            title={format!("Sort by {column}")}
                                            class="flex min-h-8 w-full items-center justify-between gap-3 px-3 text-left font-semibold hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                                        >
                                            <span>{column}</span>
                                            <Icon
                                                data={sort_icon}
                                                width="13"
                                                height="13"
                                                class={if active.is_some() { "text-foreground" } else { "text-muted" }}
                                            />
                                        </Button>
                                    </th>
                                }
                            })}
                        </tr>
                    </thead>
                    <tbody>
                        {for props.preview.rows.iter().enumerate().map(|(index, row)| {
                            let row = Rc::new(row.clone());
                            html! {
                                <tr
                                    key={index}
                                    class="border-b border-line/60 even:bg-surface/40 hover:bg-accent-soft/40"
                                >
                                    {for props.preview.columns.iter().map(|column| html! {
                                        <GridCell
                                            key={column.clone()}
                                            row_index={index}
                                            row={row.clone()}
                                            column={column.clone()}
                                            state={cell_state.clone()}
                                            copy={copy.clone()}
                                        />
                                    })}
                                </tr>
                            }
                        })}
                    </tbody>
                </DataTable>
                {if props.preview.rows.is_empty() {
                    html! {
                        <p
                            role="status"
                            class="p-4 text-sm text-muted"
                        >
                            {"No rows in this table page"}
                        </p>
                    }
                } else {
                    Html::default()
                }}
            </div>
            <Pagination
                page={props.page}
                size={props.page_size}
                total={props.preview.total_rows}
                busy={props.busy}
                on_page={props.on_page.clone()}
                on_size={props.on_page_size.clone()}
            >
                <ExportButtons
                    statement={format!("SELECT * FROM \"{}\"", props.table)}
                    name={props.table.clone()}
                    columns={props.preview.columns.clone()}
                    source={ExportSource::TablePreview}
                />
            </Pagination>
            <CellOverlay
                state={cell_state}
                {copy}
            />
        </div>
    }
}
