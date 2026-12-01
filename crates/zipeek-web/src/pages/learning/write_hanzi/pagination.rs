use wasm_bindgen::JsCast;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PageAction {
    First,
    Previous,
    Next,
    Last,
}

impl PageAction {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "first" => Some(Self::First),
            "previous" => Some(Self::Previous),
            "next" => Some(Self::Next),
            "last" => Some(Self::Last),
            _ => None,
        }
    }

    fn resolve(self, page: usize, page_count: usize) -> usize {
        let last = page_count.saturating_sub(1);
        match self {
            Self::First => 0,
            Self::Previous => page.min(last).saturating_sub(1),
            Self::Next => page.saturating_add(1).min(last),
            Self::Last => last,
        }
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct PaginationProps {
    pub page: usize,
    pub page_count: usize,
    pub on_change: Callback<usize>,
}

#[function_component(PaginationControls)]
pub(super) fn pagination_controls(props: &PaginationProps) -> Html {
    if props.page_count <= 1 {
        return Html::default();
    }
    let page = props.page.min(props.page_count - 1);
    let on_click = {
        let on_change = props.on_change.clone();
        let page_count = props.page_count;
        Callback::from(move |event: MouseEvent| {
            let Some(button) = event.current_target().and_then(|target| target.dyn_into::<web_sys::Element>().ok()) else {
                return;
            };
            let Some(action) = button.get_attribute("data-page-action").as_deref().and_then(PageAction::parse) else {
                return;
            };
            on_change.emit(action.resolve(page, page_count));
        })
    };
    let button_class = "inline-flex size-9 items-center justify-center rounded-lg border border-line bg-raised disabled:opacity-35";
    html! {
        <nav class="flex shrink-0 items-center justify-between gap-2 border-t border-line pt-2" aria-label="Word results pages">
            <button type="button" data-page-action="first" aria-label="First page" disabled={page == 0} class={button_class} onclick={on_click.clone()}>
                <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="15" height="15" /><Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="15" height="15" />
            </button>
            <button type="button" data-page-action="previous" aria-label="Previous page" disabled={page == 0} class={button_class} onclick={on_click.clone()}>
                <Icon data={IconData::LUCIDE_CHEVRON_LEFT} width="18" height="18" />
            </button>
            <span class="text-xs tabular-nums text-muted" aria-live="polite">{format!("{} / {}", page + 1, props.page_count)}</span>
            <button type="button" data-page-action="next" aria-label="Next page" disabled={page + 1 >= props.page_count} class={button_class} onclick={on_click.clone()}>
                <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="18" height="18" />
            </button>
            <button type="button" data-page-action="last" aria-label="Last page" disabled={page + 1 >= props.page_count} class={button_class} onclick={on_click}>
                <Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="15" height="15" /><Icon data={IconData::LUCIDE_CHEVRON_RIGHT} width="15" height="15" />
            </button>
        </nav>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_actions_bound_indices() {
        assert_eq!(PageAction::Previous.resolve(0, 5), 0);
        assert_eq!(PageAction::Next.resolve(4, 5), 4);
        assert_eq!(PageAction::First.resolve(3, 5), 0);
        assert_eq!(PageAction::Last.resolve(0, 5), 4);
        assert_eq!(PageAction::Next.resolve(0, 0), 0);
    }
}
