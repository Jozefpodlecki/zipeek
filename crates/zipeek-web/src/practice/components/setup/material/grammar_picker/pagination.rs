use yew::prelude::*;
use yew_icons::IconData;
use zipeek_ui::button::IconButton;
use zipeek_ui::config::CONFIG_CHOICE_CLASS;

#[derive(Properties, PartialEq)]
pub struct GrammarPaginationProps {
    pub page: usize,
    pub page_size: usize,
    pub total: usize,
    pub open: bool,
    pub on_previous: Callback<MouseEvent>,
    pub on_next: Callback<MouseEvent>,
}

#[function_component(GrammarPagination)]
pub fn grammar_pagination(props: &GrammarPaginationProps) -> Html {
    let end = ((props.page + 1) * props.page_size).min(props.total);
    let range = if props.total == 0 {
        "0".to_owned()
    } else {
        format!(
            "{}–{end} / {}",
            props.page * props.page_size + 1,
            props.total
        )
    };
    html! {
        <div class="flex items-center justify-between gap-2 p-2 text-xs text-muted">
            <IconButton
                class={CONFIG_CHOICE_CLASS}
                label="Previous page"
                title="Previous page"
                on_click={props.on_previous.clone()}
                disabled={!props.open || props.page == 0}
                icon={IconData::LUCIDE_CHEVRON_LEFT}
                width="16px"
                height="16px"
            />
            <span>{range}</span>
            <IconButton
                class={CONFIG_CHOICE_CLASS}
                label="Next page"
                title="Next page"
                on_click={props.on_next.clone()}
                disabled={!props.open || end >= props.total}
                icon={IconData::LUCIDE_CHEVRON_RIGHT}
                width="16px"
                height="16px"
            />
        </div>
    }
}
