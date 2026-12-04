use crate::app::Route;
use yew::prelude::*;
use yew_router::prelude::Link;

#[derive(Properties, PartialEq)]
pub struct PageActionsProps {
    pub busy: bool,
    pub on_regenerate: Callback<MouseEvent>,
}

#[function_component(PageActions)]
pub fn page_actions(props: &PageActionsProps) -> Html {
    html! {
        <div class="flex flex-wrap items-center gap-3">
            <button
                type="button"
                data-image-regenerate="true"
                disabled={props.busy}
                onclick={props.on_regenerate.clone()}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50" title="Check answer" aria-label="Check answer"
            >
                {"Generate another scene"}
            </button>
            <Link<Route> to={Route::Settings} classes="rounded-lg border border-line px-4 py-2">
                {"AI and image server settings"}
            </Link<Route>>
        </div>
    }
}
