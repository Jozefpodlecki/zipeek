use super::query_editor::SqlQueryEditor;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::diagnostics::TablePageSize;

use super::catalog::{InspectorMode, InspectorResult};
use super::inspector_state::{CatalogStatus, InspectorAction, InspectorState};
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
                <TableExplorer tables={tables} selected={chosen.clone()} on_select={on_select} />
                <section aria-label="Database inspector" class="flex min-h-0 min-w-0 flex-1 flex-col gap-2 overflow-hidden p-2">
                    <div class="flex shrink-0 flex-wrap items-center justify-between gap-2 border-b border-line pb-2">
                        <div class="flex min-w-0 items-center gap-2">
                            <Icon data={IconData::LUCIDE_TABLE} width="18" height="18" />
                            <h3 class="truncate font-semibold">
                                {if inspector.mode == InspectorMode::Sql {
                                    "SQL"
                                } else {
                                    chosen.as_deref().unwrap_or("Database inspector")
                                }}
                            </h3>
                        </div>
                        <div role="tablist" aria-label="Table display" class="flex items-center gap-1">
                            {for [
                                (InspectorMode::Data, "Data", IconData::LUCIDE_TABLE),
                                (InspectorMode::Structure, "Structure", IconData::LUCIDE_LAYERS),
                                (InspectorMode::Sql, "SQL", IconData::LUCIDE_TERMINAL),
                            ].into_iter().map(|(choice, label, icon)| {
                                let selected_mode = inspector.clone();
                                let onclick = Callback::from(move |_: MouseEvent| {
                                    selected_mode.dispatch(InspectorAction::Mode(choice));
                                });
                                html! {
                                    <button key={label} type="button" role="tab"
                                        aria-selected={(inspector.mode == choice).to_string()} aria-label={label} title={label} {onclick}
                                        class={classes!(
                                            "inline-flex", "min-h-9", "items-center", "gap-2",
                                            "rounded-lg", "border", "px-3", "text-xs", "font-medium",
                                            "focus-visible:outline-2", "focus-visible:outline-accent",
                                            if inspector.mode == choice { "border-accent bg-accent-soft" } else { "border-line hover:bg-surface" },
                                        )}>
                                        <Icon data={icon} width="15" height="15" />
                                    </button>
                                }
                            })}
                        </div>
                    </div>
                    <SqlQueryEditor workspace={props.workspace.clone()} visible={inspector.mode == InspectorMode::Sql} />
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
                            <p role="status" class="text-sm text-muted">{"Loading database tables"}</p>
                        },
                        (CatalogStatus::Failed(message), _, _) => html! {
                            <div role="alert" class="flex items-center gap-3 text-sm">
                                <span>{message}</span>
                                <button type="button" onclick={on_refresh.clone()}
                                    aria-label="Retry table discovery" title="Retry"
                                    class="inline-flex size-9 items-center justify-center rounded-lg border border-line">
                                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" />
                                </button>
                            </div>
                        },
                        (CatalogStatus::Ready(tables), _, _) if tables.is_empty() => html! {
                            <p class="text-sm text-muted">{"No database tables found"}</p>
                        },
                        (_, _, InspectorResult::Loading) => html! {
                            <p role="status" class="flex items-center gap-2 text-sm text-muted">
                                <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16"
                                    class="animate-spin motion-reduce:animate-none" />
                                {"Loading table"}
                            </p>
                        },
                        (_, _, InspectorResult::Failed(message)) => html! {
                            <div role="alert" class="flex items-center gap-3 text-sm text-muted">
                                <span>{message}</span>
                                <button type="button" onclick={on_refresh.clone()}
                                    aria-label="Retry table preview" title="Retry"
                                    class="inline-flex size-9 items-center justify-center rounded-lg border border-line">
                                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="16" height="16" />
                                </button>
                            </div>
                        },
                        (_, InspectorMode::Data, InspectorResult::Preview(preview)) => html! {
                            <div class="relative flex min-h-0 flex-1 flex-col" aria-busy={inspector.loading.to_string()}>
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
                                        <span role="status" aria-label="Updating table" title="Updating table"
                                            class="pointer-events-none absolute right-3 top-2 inline-flex size-6 items-center justify-center rounded-md bg-raised/90 text-muted shadow-sm">
                                            <Icon data={IconData::LUCIDE_REFRESH_CW} width="14" height="14"
                                                class="animate-spin motion-reduce:animate-none" />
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
