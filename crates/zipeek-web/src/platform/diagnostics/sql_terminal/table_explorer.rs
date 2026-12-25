use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::IconButton;
use zipeek_ui::input::TextField;
use zipeek_ui::interaction::*;

use crate::platform::diagnostics::CatalogTable;

use super::catalog::matching_tables;

#[derive(Properties, PartialEq)]
pub struct TableExplorerProps {
    pub tables: Vec<CatalogTable>,
    pub selected: Option<String>,
    pub on_select: Callback<String>,
}

#[function_component(TableExplorer)]
pub fn table_explorer(props: &TableExplorerProps) -> Html {
    let filter = use_state(String::new);
    let collapsed = use_disclosure(false);
    let toggle = toggle_disclosure(&collapsed);
    let filtered = matching_tables(&props.tables, &filter);
    let has_matches = !filtered.is_empty();
    let on_filter = {
        let filter = filter.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<HtmlInputElement>() {
                filter.set(input.value());
            }
        })
    };

    html! {
        <aside
            aria-label="Database tables"
            class={classes!("flex", "min-h-0", "shrink-0", "flex-col", "gap-2", "border-b", "border-line", "p-2", "lg:border-b-0", "lg:border-r", if *collapsed { "lg:w-12" } else { "max-h-[30%] lg:max-h-none lg:w-64" })}
        >
            <div class="flex shrink-0 items-center gap-2 text-sm font-semibold">
                if !*collapsed {
                    <Icon
                        data={IconData::LUCIDE_DATABASE}
                        width="18"
                        height="18"
                    />
                    <span class="flex-1">{"Tables"}</span>
                }
                <IconButton
                    on_click={toggle}
                    expanded={(!*collapsed).to_string()}
                    label={if *collapsed { "Expand tables" } else { "Collapse tables" }}
                    title={if *collapsed { "Expand tables" } else { "Collapse tables" }}
                    class="ml-auto inline-flex size-7 shrink-0 items-center justify-center rounded-md hover:bg-accent-soft focus-visible:outline-2 focus-visible:outline-accent"
                    icon={if *collapsed { IconData::LUCIDE_CHEVRON_RIGHT } else { IconData::LUCIDE_CHEVRON_LEFT }}
                    width="16"
                    height="16"
                />
            </div>
            <div class={if *collapsed { "hidden" } else { "flex min-h-0 flex-1 flex-col gap-2" }}>
            <TextField
                label="Filter database tables"
                value={(*filter).clone()}
                on_input={on_filter}
                placeholder="Filter tables..."
                class="min-h-9 shrink-0 w-full rounded-lg border border-line bg-surface px-3 text-sm focus-visible:outline-2 focus-visible:outline-accent"
            />
            <nav
                aria-label="Tables"
                data-debug-table-list=""
                class="min-h-0 flex-1 space-y-0.5 overflow-y-auto overscroll-contain"
            >
                {for filtered.into_iter().map(|table| {
                    let name = table.name;
                    let kind = table.kind;
                    let active = props.selected.as_deref() == Some(name.as_str());
                    let on_select = props.on_select.clone();
                    let chosen = name.clone();
                    let onclick = Callback::from(move |_: MouseEvent| on_select.emit(chosen.clone()));
                    html! {
                        <button
                            key={name.clone()}
                            type="button"
                            data-debug-table={name.clone()}
                            title={format!("{name} · {kind}")}
                            {onclick}
                            aria-current={active.then_some("true")}
                            class={classes!(
                                "flex", "min-h-7", "w-full", "items-center", "gap-2",
                                "rounded-md", "px-2", "text-left", "text-xs",
                                "focus-visible:outline-2", "focus-visible:outline-accent",
                                if active { "bg-brand-action text-white" } else { "hover:bg-accent-soft" },
                            )}
                        >
                            <Icon
                                data={IconData::LUCIDE_TABLE}
                                width="16"
                                height="16"
                            />
                            <span class="min-w-0 truncate">{name}</span>
                        </button>
                    }
                })}
                {if !props.tables.is_empty() && !has_matches {
                    html! {
                        <p
                            role="status"
                            class="px-2 py-3 text-sm text-muted"
                        >
                            {"No matching tables"}
                        </p>
                    }
                } else {
                    Html::default()
                }}
            </nav>
            </div>
        </aside>
    }
}
