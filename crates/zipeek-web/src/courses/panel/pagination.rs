use super::ACTION_CLASSES;
use yew::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::navigation::*;

#[derive(Properties, PartialEq)]
pub struct SetPaginationProps {
    pub page: u32,
    pub pages: u32,
    pub pending: bool,
    pub on_page: Callback<u32>,
}

#[function_component(SetPagination)]
pub fn set_pagination(props: &SetPaginationProps) -> Html {
    let position = PagePosition {
        index: props.page as usize,
        count: props.pages as usize,
    };
    let on_change = props.on_page.reform(|page: usize| page as u32);
    let data = DataAttributes::default().with("data-component", "world-set-pagination");
    html! {
        <Pagination
            {position}
            {on_change}
            {data}
            label="Material set pages"
            class="flex shrink-0 items-center justify-center gap-3 border-t border-line pt-2"
            button_class={ACTION_CLASSES}
            disabled={props.pending}
            titles={true}
            previous_label="Previous set page"
            next_label="Next set page"
            icon_size="18px"
        />
    }
}
