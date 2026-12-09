use super::ACTION_CLASSES;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct SetPaginationProps {
    pub page: u32,
    pub pages: u32,
    pub pending: bool,
    pub on_page: Callback<u32>,
}

#[function_component(SetPagination)]
pub fn set_pagination(props: &SetPaginationProps) -> Html {
    let previous = props.page.saturating_sub(1);
    let next = props.page.saturating_add(1);
    let on_previous = props.on_page.reform(move |_: MouseEvent| previous);
    let on_next = props.on_page.reform(move |_: MouseEvent| next);
    if props.pages <= 1 {
        return Html::default();
    }
    html! {
        <nav aria-label="Material set pages" data-component="world-set-pagination"
            class="flex shrink-0 items-center justify-center gap-3 border-t border-line pt-2">
            <button type="button" class={ACTION_CLASSES} title="Previous set page" aria-label="Previous set page"
                disabled={props.pending || props.page == 0} onclick={on_previous}>
                <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18px" height="18px" />
            </button>
            <span class="text-xs tabular-nums text-muted" aria-live="polite">{format!("{} / {}", props.page + 1, props.pages)}</span>
            <button type="button" class={ACTION_CLASSES} title="Next set page" aria-label="Next set page"
                disabled={props.pending || next >= props.pages} onclick={on_next}>
                <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18px" height="18px" />
            </button>
        </nav>
    }
}
