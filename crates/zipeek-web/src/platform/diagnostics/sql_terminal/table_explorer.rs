use yew::prelude::*;
use yew_icons::{Icon, IconData};

use crate::platform::database::queries::CatalogTable;

use super::catalog::matching_tables;

#[derive(Properties, PartialEq)]
pub(super) struct TableExplorerProps {
    pub tables: Vec<CatalogTable>,
    pub selected: Option<String>,
    pub on_select: Callback<String>,
}

#[function_component(TableExplorer)]
pub(super) fn table_explorer(props: &TableExplorerProps) -> Html {
    let filter = use_state(String::new);
    let filtered = matching_tables(&props.tables, &filter);
    let has_matches = !filtered.is_empty();
    let on_filter = {
        let filter = filter.clone();
        Callback::from(move |event: InputEvent| {
            if let Some(input) = event.target_dyn_into::<web_sys::HtmlInputElement>() {
                filter.set(input.value());
            }
        })
    };

    html! {
        <aside aria-label="Database tables" class="flex min-h-0 flex-col gap-3 border-b border-line p-3 lg:w-64 lg:shrink-0 lg:border-b-0 lg:border-r">
            <h3 class="flex items-center gap-2 text-sm font-semibold">
                <Icon data={IconData::LUCIDE_DATABASE} width="18" height="18" />
                {"Database tables"}
            </h3>
            <input aria-label="Filter database tables" value={(*filter).clone()} oninput={on_filter}
                placeholder="Filter tables..."
                class="min-h-9 w-full rounded-lg border border-line bg-surface px-3 text-sm focus-visible:outline-2 focus-visible:outline-accent" />
            <nav aria-label="Tables" class="max-h-48 space-y-1 overflow-y-auto lg:max-h-none lg:min-h-0 lg:flex-1">
                {for filtered.into_iter().map(|table| {
                    let name = table.name;
                    let kind = table.kind;
                    let active = props.selected.as_deref() == Some(name.as_str());
                    let on_select = props.on_select.clone();
                    let chosen = name.clone();
                    let onclick = Callback::from(move |_: MouseEvent| on_select.emit(chosen.clone()));
                    html! {
                        <button key={name.clone()} type="button" data-debug-table={name.clone()}
                            title={kind} {onclick} aria-current={active.then_some("true")}
                            class={classes!(
                                "flex", "min-h-9", "w-full", "items-center", "gap-2",
                                "rounded-lg", "px-3", "text-left", "text-sm",
                                "focus-visible:outline-2", "focus-visible:outline-accent",
                                if active { "bg-brand-action text-white" } else { "hover:bg-accent-soft" },
                            )}>
                            <Icon data={IconData::LUCIDE_TABLE} width="16" height="16" />
                            <span class="min-w-0 truncate">{name}</span>
                        </button>
                    }
                })}
                {if !props.tables.is_empty() && !has_matches {
                    html! { <p role="status" class="px-2 py-3 text-sm text-muted">{"No matching tables"}</p> }
                } else {
                    Html::default()
                }}
            </nav>
        </aside>
    }
}
