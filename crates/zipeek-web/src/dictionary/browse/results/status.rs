use crate::dictionary::browse_failure::BrowseFailure;
use crate::shared::ui::ErrorState;
use gloo::timers::callback::Timeout;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::feedback::EmptyState;

#[function_component(BrowseLoading)]
pub fn browse_loading() -> Html {
    let visible = use_state(|| false);
    {
        let visible = visible.clone();
        use_effect_with((), move |_| {
            let timer = Timeout::new(350, move || visible.set(true));
            move || drop(timer)
        });
    }
    if !*visible {
        return Html::default();
    }
    html! {
        <p
            role="status"
            data-component="browse-loading"
            class="pointer-events-none absolute right-3 top-3 flex items-center justify-center rounded-full bg-canvas p-2 text-muted"
            aria-label="Loading"
        >
            <span class="motion-safe:animate-spin"><Icon data={IconData::LUCIDE_REFRESH_CW} width="24px" height="24px" /></span>
        </p>
    }
}

#[function_component(BrowseEmpty)]
pub fn browse_empty() -> Html {
    html! {
        <div
            data-browse-empty=""
            data-component="browse-empty"
        >
            <EmptyState
                title="No matches"
                message="Try another search term or adjust your filters."
            />
        </div>
    }
}

#[derive(Properties, PartialEq)]
pub struct BrowseErrorProps {
    pub failure: BrowseFailure,
    pub on_retry: Callback<MouseEvent>,
}

#[function_component(BrowseError)]
pub fn browse_error(props: &BrowseErrorProps) -> Html {
    html! {
        <div
            data-browse-error=""
            data-component="browse-error"
        >
            <ErrorState
                error={props.failure.presentation()}
                on_retry={Some(props.on_retry.clone())}
            />
        </div>
    }
}
