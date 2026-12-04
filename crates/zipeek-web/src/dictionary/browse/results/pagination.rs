use crate::dictionary::state::PAGE_SIZE;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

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
    let page_count = props.total.div_ceil(PAGE_SIZE);
    let current = if page_count == 0 {
        0
    } else {
        props.offset / PAGE_SIZE + 1
    };
    let start = props.disabled || current <= 1;
    let end = props.disabled || current >= page_count;
    let style = "grid size-10 place-items-center rounded-lg border border-line bg-surface disabled:opacity-40 hover:border-accent";
    html! {
        <nav data-component="browse-pagination" class="flex items-center justify-center gap-2" aria-label="Browse pages">
            <button type="button" data-browse-first="" class={style} disabled={start} aria-label="First page" title="First page" onclick={props.on_first.clone()}><Icon data={IconData::LUCIDE_CHEVRONS_LEFT} width="20px" height="20px" /></button>
            <button type="button" data-browse-previous="" class={style} disabled={start} aria-label="Previous page" title="Previous page" onclick={props.on_previous.clone()}><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="20px" height="20px" /></button>
            <div class="min-w-24 text-center text-sm tabular-nums text-muted" aria-live="polite"><span data-browse-page="">{format!("{current} / {page_count}")}</span><span class="block text-xs">{format!("{} entries", props.total)}</span></div>
            <button type="button" data-browse-next="" class={style} disabled={end} aria-label="Next page" title="Next page" onclick={props.on_next.clone()}><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="20px" height="20px" /></button>
            <button type="button" data-browse-last="" class={style} disabled={end} aria-label="Last page" title="Last page" onclick={props.on_last.clone()}><Icon data={IconData::LUCIDE_CHEVRONS_RIGHT} width="20px" height="20px" /></button>
        </nav>
    }
}
