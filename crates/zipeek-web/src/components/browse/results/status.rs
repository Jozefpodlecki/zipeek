use yew::prelude::*;
use yew_icons::{Icon, IconData};
use gloo::timers::callback::Timeout;

#[function_component(BrowseLoading)]
pub(super) fn browse_loading() -> Html {
    let visible = use_state(|| false);
    {
        let visible = visible.clone();
        use_effect_with((), move |_| {
            let timer = Timeout::new(350, move || visible.set(true));
            move || drop(timer)
        });
    }
    if !*visible { return Html::default(); }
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
pub(super) fn browse_empty() -> Html {
    html! {
        <p
            data-browse-empty=""
            data-component="browse-empty"
            role="status"
            class="flex h-full flex-col items-center justify-center gap-2 text-muted"
        >
            <Icon data={IconData::LUCIDE_SEARCH} width="32px" height="32px" />
            {"No matches"}
        </p>
    }
}

#[derive(Properties, PartialEq)]
pub(super) struct BrowseErrorProps {
    pub message: String,
    pub on_retry: Callback<MouseEvent>,
    pub can_retry: bool,
    pub show_regeneration_tip: bool,
}

#[function_component(BrowseError)]
pub(super) fn browse_error(props: &BrowseErrorProps) -> Html {
    let regeneration_tip = if !props.show_regeneration_tip {
        Html::default()
    } else {
        html! {
            <p
                class="text-sm text-muted"
            >
                {"If the dictionary is missing Browse tables, run cargo make db-generate, db-install and db-browse-check, then reload."}
            </p>
        }
    };
    let retry_button = if !props.can_retry {
        Html::default()
    } else {
        html! {
            <button
                type="button"
                class="min-h-11 rounded border border-line px-4"
                onclick={props.on_retry.clone()}
            >
                {"Retry"}
            </button>
        }
    };

    html! {
        <div
            role="alert"
            data-browse-error=""
            data-component="browse-error"
            class="flex flex-col gap-3 rounded-lg border border-line p-4"
        >
            <p>
                {format!("Search failed: {}", props.message)}
            </p>
            {regeneration_tip}
            {retry_button}
        </div>
    }
}
