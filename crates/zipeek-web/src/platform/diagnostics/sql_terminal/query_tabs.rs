use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::button::IconButton;
use zipeek_ui::navigation::TabButton;

use super::state::*;

#[derive(Properties, PartialEq)]
pub struct QueryTabsProps {
    pub tabs: Vec<QueryTab>,
    pub selected: u64,
    pub on_new: Callback<()>,
    pub on_select: Callback<u64>,
    pub on_close: Callback<u64>,
}

#[function_component(QueryTabs)]
pub fn query_tabs(props: &QueryTabsProps) -> Html {
    let on_new = {
        let callback = props.on_new.clone();
        Callback::from(move |_: MouseEvent| callback.emit(()))
    };
    html! {
        <div
            role="tablist"
            aria-label="SQL query tabs"
            class="flex min-h-10 shrink-0 items-center gap-1 overflow-x-auto"
        >
            {for props.tabs.iter().map(|tab| {
                let id = tab.id;
                let active = props.selected == id;
                let on_select = props.on_select.clone();
                let on_close = props.on_close.clone();
                let select = Callback::from(move |()| on_select.emit(id));
                let close = Callback::from(move |_: MouseEvent| on_close.emit(id));
                html! {
                    <div
                        key={id}
                        class={classes!(
                        "flex", "shrink-0", "items-center", "rounded-md",
                        if active { "bg-accent-soft" } else { "hover:bg-surface" }
                    )}
                    >
                        <TabButton
                            id={format!("sql-query-tab-{id}")}
                            controls="sql-query-panel"
                            selected={active}
                            on_select={select}
                            class="flex min-h-9 items-center gap-2 px-3 text-sm font-medium focus-visible:outline-2 focus-visible:outline-accent"
                        >
                            <Icon
                                data={IconData::LUCIDE_FILE_CODE}
                                width="16"
                                height="16"
                            />
                            {format!("Query {id}")}
                            {if matches!(&tab.result, Some(QueryResult::Running)) {
                                html! {
                                    <Icon
                                        data={IconData::LUCIDE_REFRESH_CW}
                                        width="13"
                                        height="13"
                                        class="animate-spin motion-reduce:animate-none"
                                    />
                                }
                            } else { Html::default() }}
                        </TabButton>
                        {if props.tabs.len() > 1 {
                            html! {
                                <IconButton
                                    label={format!("Close Query {id}")}
                                    on_click={close}
                                    class="flex size-8 items-center justify-center rounded-md text-muted hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent"
                                    icon={IconData::LUCIDE_X}
                                    width="14"
                                    height="14"
                                />
                            }
                        } else { Html::default() }}
                    </div>
                }
            })}
            <IconButton
                on_click={on_new}
                label="New SQL query tab"
                title="New query"
                class="flex size-9 shrink-0 items-center justify-center rounded-md text-muted hover:bg-surface hover:text-foreground focus-visible:outline-2 focus-visible:outline-accent"
                icon={IconData::LUCIDE_PLUS}
                width="17"
                height="17"
            />
        </div>
    }
}
