use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::IconButton;
use zipeek_ui::display::DataTable;

use crate::platform::diagnostics::TableStructureDetails;

use super::cell_interactions::use_cell_copy;

#[derive(Properties, PartialEq)]
pub struct StructureProps {
    pub details: TableStructureDetails,
}

#[function_component(TableStructure)]
pub fn table_structure(props: &StructureProps) -> Html {
    let copy = use_cell_copy();
    html! {
        <div
            data-debug-table-structure=""
            class="flex min-h-0 flex-1 flex-col gap-2"
        >
            <div class="flex shrink-0 items-center gap-2 text-xs text-muted">
                <Icon
                    data={IconData::LUCIDE_TABLE}
                    width="15"
                    height="15"
                />
                {format!("{} columns · {} rows", props.details.columns.len(), props.details.total_rows)}
            </div>
            <div class="min-h-0 flex-1 overflow-auto">
            <DataTable class="w-full border-collapse border border-line text-left text-sm">
                <thead class="sticky top-0 bg-raised">
                    <tr>
                        <th
                            scope="col"
                            class="p-2"
                        >{"Column"}</th>
                        <th
                            scope="col"
                            class="p-2"
                        >{"Type"}</th>
                        <th
                            scope="col"
                            class="p-2"
                        >{"Nullable"}</th>
                    </tr>
                </thead>
                <tbody>
                    {for props.details.columns.iter().map(|column| html! {
                        <tr
                            key={column.ordinal}
                            class="border-t border-line hover:bg-accent-soft/40"
                        >
                            <td class="p-2 font-mono">
                                <span class="inline-flex items-center gap-2">
                                    <Icon
                                        data={if column.data_type.contains("INT") || column.data_type.starts_with("DECIMAL") || column.data_type == "DOUBLE" || column.data_type == "FLOAT" { IconData::LUCIDE_HASH } else { IconData::LUCIDE_FILE_CODE }}
                                        width="14"
                                        height="14"
                                        class="text-muted"
                                    />
                                    {&column.name}
                                </span>
                            </td>
                            <td class="p-2 font-mono">{&column.data_type}</td>
                            <td class="p-2">
                                <span
                                    title={if column.nullable { "Nullable" } else { "Not nullable" }}
                                    aria-label={if column.nullable { "Nullable" } else { "Not nullable" }}
                                >
                                    <Icon
                                        data={if column.nullable { IconData::LUCIDE_CHECK } else { IconData::LUCIDE_X }}
                                        width="15"
                                        height="15"
                                    />
                                </span>
                            </td>
                        </tr>
                    })}
                </tbody>
            </DataTable>
                {if !props.details.constraints.is_empty() {
                    html! {
                        <section class="mt-3 space-y-1">
                            <h4 class="flex items-center gap-2 text-sm font-medium"><Icon data={IconData::LUCIDE_KEY} width="15" height="15" />{"Constraints"}</h4>
                            {for props.details.constraints.iter().map(|constraint| html! {
                                <div class="break-words border-b border-line p-2 font-mono text-xs">
                                    {constraint}
                                </div>
                            })}
                        </section>
                    }
                } else { Html::default() }}
                {if !props.details.indexes.is_empty() {
                    html! {
                        <section class="mt-3 space-y-1">
                            <h4 class="flex items-center gap-2 text-sm font-medium"><Icon data={IconData::LUCIDE_LAYERS} width="15" height="15" />{"Indexes"}</h4>
                            {for props.details.indexes.iter().map(|index| html! {
                                <div class="break-words border-b border-line p-2 font-mono text-xs">
                                    {index}
                                </div>
                            })}
                        </section>
                    }
                } else { Html::default() }}
                {if let Some(ddl) = &props.details.ddl {
                    let sql = ddl.clone();
                    let copy = copy.clone();
                    let onclick = Callback::from(move |_: MouseEvent| copy.emit(sql.clone()));
                    html! {
                        <section
                            class="mt-3 space-y-1"
                            data-debug-table-ddl=""
                        >
                            <div class="flex items-center justify-between">
                                <h4 class="flex items-center gap-2 text-sm font-medium"><Icon data={IconData::LUCIDE_FILE_CODE} width="15" height="15" />{"DDL"}</h4>
                                <IconButton
                                    label="Copy DDL"
                                    title="Copy DDL"
                                    on_click={onclick}
                                    class="inline-flex size-8 items-center justify-center rounded-md hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                                    icon={IconData::LUCIDE_COPY}
                                    width="15"
                                    height="15"
                                />
                            </div>
                            <pre class="overflow-auto whitespace-pre-wrap border border-line bg-surface p-2 text-xs">{ddl}</pre>
                        </section>
                    }
                } else { Html::default() }}
            </div>
        </div>
    }
}
