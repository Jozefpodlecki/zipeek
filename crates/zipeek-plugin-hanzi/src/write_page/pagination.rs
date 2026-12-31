use yew::prelude::*;
use zipeek_ui::navigation::*;

#[derive(Properties, PartialEq)]
pub struct PaginationProps {
    pub page: usize,
    pub page_count: usize,
    pub has_more: bool,
    pub loading: bool,
    pub on_change: Callback<usize>,
}

#[function_component(PaginationControls)]
pub fn pagination_controls(props: &PaginationProps) -> Html {
    let position = PagePosition {
        index: props.page.min(props.page_count.saturating_sub(1)),
        count: props.page_count,
    };
    html! {
        <Pagination
            {position}
            on_change={props.on_change.clone()}
            label="Word results pages"
            class="flex shrink-0 items-center justify-center gap-2 border-t border-line pt-2"
            button_class="inline-flex size-8 items-center justify-center rounded-lg border border-line bg-raised disabled:opacity-35"
            mode={if props.has_more { PaginationMode::PreviousNext } else { PaginationMode::FirstLast }}
            has_more={props.has_more}
            disabled={props.loading}
            action_markers={true}
        />
    }
}
