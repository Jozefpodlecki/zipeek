use crate::dictionary::state::PAGE_SIZE;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::IconButton;
use zipeek_ui::navigation::PagePosition;

#[derive(Properties, PartialEq)]
pub struct BrowsePaginationProps {
    pub offset: u32,
    pub total: u32,
    pub disabled: bool,
    pub on_first: Callback<MouseEvent>,
    pub on_previous: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
    pub on_last: Callback<MouseEvent>,
}

#[function_component(BrowsePagination)]
pub fn browse_pagination(props: &BrowsePaginationProps) -> Html {
    let position = PagePosition {
        index: (props.offset / PAGE_SIZE) as usize,
        count: props.total.div_ceil(PAGE_SIZE) as usize,
    };
    let start = props.disabled || position.at_start();
    let end = props.disabled || position.at_end();
    let style = "grid size-8 place-items-center rounded-lg border border-line bg-surface disabled:opacity-40 hover:border-accent";
    html! {
        <nav
            data-component="browse-pagination"
            class="flex items-center justify-center gap-2"
            aria-label="Browse pages"
        >
            <IconButton
                class={style}
                disabled={start}
                label="First page"
                title="First page"
                on_click={props.on_first.clone()}
                data={DataAttributes::default().with("data-browse-first", "")}
                icon={IconData::LUCIDE_CHEVRONS_LEFT}
                width="16px"
                height="16px"
            />
            <IconButton
                class={style}
                disabled={start}
                label="Previous page"
                title="Previous page"
                on_click={props.on_previous.clone()}
                data={DataAttributes::default().with("data-browse-previous", "")}
                icon={IconData::LUCIDE_CHEVRON_LEFT}
                width="16px"
                height="16px"
            />
            <div
                class="min-w-24 text-center text-sm tabular-nums text-muted"
                aria-live="polite"
            ><span data-browse-page="">{position.label()}</span><span class="block text-xs">{format!("{} entries", props.total)}</span></div>
            <IconButton
                class={style}
                disabled={end}
                label="Next page"
                title="Next page"
                on_click={props.on_next.clone()}
                data={DataAttributes::default().with("data-browse-next", "")}
                icon={IconData::LUCIDE_CHEVRON_RIGHT}
                width="16px"
                height="16px"
            />
            <IconButton
                class={style}
                disabled={end}
                label="Last page"
                title="Last page"
                on_click={props.on_last.clone()}
                data={DataAttributes::default().with("data-browse-last", "")}
                icon={IconData::LUCIDE_CHEVRONS_RIGHT}
                width="16px"
                height="16px"
            />
        </nav>
    }
}
