use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::state::{QueryResult, QueryTab};

#[derive(Properties, PartialEq)]
pub(super) struct QueryTabsProps {
    pub tabs: Vec<QueryTab>,
    pub selected: u64,
    pub on_new: Callback<()>,
    pub on_select: Callback<u64>,
    pub on_close: Callback<u64>,
}

#[function_component(QueryTabs)]
pub(super) fn query_tabs(props: &QueryTabsProps) -> Html {
    let on_new = {
        let callback = props.on_new.clone();
        Callback::from(move |_: MouseEvent| callback.emit(()))
    };
    html! {
        <div role="tablist" aria-label="SQL query tabs" class="flex min-h-10 items-center gap-1 overflow-x-auto border-b border-line pb-2">
            {for props.tabs.iter().map(|tab| {
                let id = tab.id;
                let active = props.selected == id;
                let on_select = props.on_select.clone();
                let on_close = props.on_close.clone();
                let select = Callback::from(move |_: MouseEvent| on_select.emit(id));
                let close = Callback::from(move |_: MouseEvent| on_close.emit(id));
                html! {
                    <div key={id} class={classes!(
                        "flex", "shrink-0", "items-center", "rounded-md",
                        if active { "bg-accent-soft" } else { "hover:bg-surface" }
                    )}>
                        <button type="button" role="tab" aria-selected={active.to_string()} onclick={select}
                            class="flex min-h-9 items-center gap-2 px-3 text-sm font-medium focus-visible:outline-2 focus-visible:outline-accent">
                            <Icon data={IconData::LUCIDE_FILE_CODE} width="16" height="16" />
                            {format!("Query {id}")}
                            {if matches!(&tab.result, Some(QueryResult::Running)) {
                                html! { <Icon data={IconData::LUCIDE_REFRESH_CW} width="13" height="13" class="animate-spin motion-reduce:animate-none" /> }
                            } else { Html::default() }}
                        </button>
                        {if props.tabs.len() > 1 {
                            html! {
                                <button type="button" aria-label={format!("Close Query {id}")} onclick={close}
                                    class="flex size-8 items-center justify-center rounded-md text-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent">
                                    <Icon data={IconData::LUCIDE_X} width="14" height="14" />
                                </button>
                            }
                        } else { Html::default() }}
                    </div>
                }
            })}
            <button type="button" onclick={on_new} aria-label="New SQL query tab" title="New query"
                class="flex size-9 shrink-0 items-center justify-center rounded-md text-muted hover:bg-surface hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent">
                <Icon data={IconData::LUCIDE_PLUS} width="17" height="17" />
            </button>
        </div>
    }
}
