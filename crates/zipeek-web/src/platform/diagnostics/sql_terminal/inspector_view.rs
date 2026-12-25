use super::query_editor::SqlQueryEditor;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::IconButton;
use zipeek_ui::navigation::*;
use zipeek_ui::typography::Typography;

use crate::platform::diagnostics::TablePageSize;

use super::catalog::*;
use super::inspector_state::*;
use super::results::render_result;
use super::state::WorkspaceState;
use super::structure::TableStructure;
use super::table_explorer::TableExplorer;
use super::table_preview::TablePreviewGrid;

#[derive(Properties, PartialEq)]
pub struct InspectorViewProps {
    pub(super) inspector: UseReducerHandle<InspectorState>,
    pub(super) workspace: UseReducerHandle<WorkspaceState>,
}

#[function_component(InspectorView)]
pub fn inspector_view(props: &InspectorViewProps) -> Html {
    let inspector = &props.inspector;
    let workspace = &props.workspace;

    let on_select = {
        let inspector = inspector.clone();
        Callback::from(move |table: String| inspector.dispatch(InspectorAction::Select(table)))
    };
    let on_page = {
        let inspector = inspector.clone();
        Callback::from(move |page: usize| inspector.dispatch(InspectorAction::Page(page)))
    };
    let on_page_size = {
        let inspector = inspector.clone();
        Callback::from(move |size: TablePageSize| {
            inspector.dispatch(InspectorAction::PageSize(size))
        })
    };
    let on_sort = {
        let inspector = inspector.clone();
        Callback::from(move |column: String| inspector.dispatch(InspectorAction::Sort(column)))
    };
    let on_refresh = {
        let inspector = inspector.clone();
        Callback::from(move |_: MouseEvent| inspector.dispatch(InspectorAction::Refresh))
    };

    let tables = match &inspector.catalog {
        CatalogStatus::Ready(tables) => tables.clone(),
        _ => Vec::new(),
    };
    let chosen = inspector.selected.clone();
    let displayed_sort = inspector.displayed_sort.clone();

    html! {
        <>
            <div class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden lg:flex-row">
                <TableExplorer
                    tables={tables}
                    selected={chosen.clone()}
                    on_select={on_select}
                />
                <section
                    aria-label="Database inspector"
                    class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-hidden p-2"
                >
                    <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-line pb-2">
                        <div class="flex min-w-0 items-center gap-2">
                            <Icon
                                data={IconData::LUCIDE_TABLE}
                                width="18"
                                height="18"
                            />
                            <h3 class="truncate font-semibold">
                                {if inspector.mode == InspectorMode::Sql {
                                    "SQL"
                                } else {
                                    chosen.as_deref().unwrap_or("Database inspector")
                                }}
                            </h3>
                        </div>
                        <SegmentedControl
                            label="Table display"
                            style={NavigationStyle::Outline}
                            item_class="text-xs"
                            options={[
                                (InspectorMode::Data, "Data", IconData::LUCIDE_TABLE),
                                (InspectorMode::Structure, "Structure", IconData::LUCIDE_LAYERS),
                                (InspectorMode::Sql, "SQL", IconData::LUCIDE_TERMINAL),
                            ].into_iter().map(|(_, label, icon)| NavigationOption { content: Some(html! {
                                <Icon
                                    data={icon}
                                    width="15px"
                                    height="15px"
                                />
                            }), ..NavigationOption::new(label, label) }).collect::<Vec<_>>()}
                            value={match inspector.mode { InspectorMode::Data => "Data", InspectorMode::Structure => "Structure", InspectorMode::Sql => "SQL" }}
                            on_change={{ let inspector = inspector.clone(); Callback::from(move |value: AttrValue| {
                                let mode = match value.as_str() { "Data" => InspectorMode::Data, "Structure" => InspectorMode::Structure, "SQL" => InspectorMode::Sql, _ => return };
                                inspector.dispatch(InspectorAction::Mode(mode));
                            }) }}
                        />
                    </div>
                    <SqlQueryEditor
                        workspace={props.workspace.clone()}
                        visible={inspector.mode == InspectorMode::Sql}
                    />
                    <div class={if inspector.mode == InspectorMode::Sql { "flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden" } else { "hidden" }}>
                        {if let Some(tab) = workspace.tabs.iter().find(|tab| tab.id == workspace.selected) {
                            if let (Some(result), Some(submitted)) = (&tab.result, &tab.submitted) {
                                render_result(result, submitted, tab.id)
                            } else {
                                Html::default()
                            }
                        } else {
                            Html::default()
                        }}
                    </div>
                    {match (&inspector.catalog, inspector.mode, &inspector.result) {
                        (_, InspectorMode::Sql, _) => Html::default(),
                        (CatalogStatus::Loading, _, _) => html! {
                            <p
                                role="status"
                                class={Typography::BodyMuted.class()}
                            >{"Loading database tables"}</p>
                        },
                        (CatalogStatus::Failed(message), _, _) => html! {
                            <div
                                role="alert"
                                class="flex items-center gap-3 text-sm"
                            >
                                <span>{message}</span>
                                <IconButton
                                    on_click={on_refresh.clone()}
                                    label="Retry table discovery"
                                    title="Retry"
                                    class="inline-flex size-9 items-center justify-center rounded-lg border border-line"
                                    icon={IconData::LUCIDE_REFRESH_CW}
                                    width="16"
                                    height="16"
                                />
                            </div>
                        },
                        (CatalogStatus::Ready(tables), _, _) if tables.is_empty() => html! {
                            <p class={Typography::BodyMuted.class()}>{"No database tables found"}</p>
                        },
                        (_, _, InspectorResult::Loading) => html! {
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
                                {"Loading table"}
                            </p>
                        },
                        (_, _, InspectorResult::Failed(message)) => html! {
                            <div
                                role="alert"
                                class="flex items-center gap-3 text-sm text-muted"
                            >
                                <span>{message}</span>
                                <IconButton
                                    on_click={on_refresh.clone()}
                                    label="Retry table preview"
                                    title="Retry"
                                    class="inline-flex size-9 items-center justify-center rounded-lg border border-line"
                                    icon={IconData::LUCIDE_REFRESH_CW}
                                    width="16"
                                    height="16"
                                />
                            </div>
                        },
                        (_, InspectorMode::Data, InspectorResult::Preview(preview)) => html! {
                            <div
                                class="relative flex min-h-0 flex-1 flex-col"
                                aria-busy={inspector.loading.to_string()}
                            >
                                <TablePreviewGrid
                                    key={chosen.as_deref().unwrap_or("").to_string()}
                                    preview={preview.clone()}
                                    table={chosen.clone().unwrap_or_default()}
                                    page={inspector.displayed_page}
                                    sort={displayed_sort.clone()}
                                    page_size={inspector.displayed_page_size}
                                    busy={inspector.loading}
                                    on_page_size={on_page_size}
                                    on_page={on_page}
                                    on_sort={on_sort}
                                />
                                {if inspector.loading {
                                    html! {
                                        <span
                                            role="status"
                                            aria-label="Updating table"
                                            title="Updating table"
                                            class="pointer-events-none absolute right-3 top-2 inline-flex size-6 items-center justify-center rounded-md bg-raised/90 text-muted shadow-sm"
                                        >
                                            <Icon
                                                data={IconData::LUCIDE_REFRESH_CW}
                                                width="14"
                                                height="14"
                                                class="animate-spin motion-reduce:animate-none"
                                            />
                                        </span>
                                    }
                                } else {
                                    Html::default()
                                }}
                            </div>
                        },
                        (_, InspectorMode::Structure, InspectorResult::Structure(details)) => html! {
                            <TableStructure details={details.clone()} />
                        },
                        _ => Html::default(),
                    }}
                </section>
            </div>
        </>
    }
}
