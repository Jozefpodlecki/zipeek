use crate::app::Route;
use yew::prelude::*;
use yew_router::prelude::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;

#[derive(Properties, PartialEq)]
pub struct PageActionsProps {
    pub busy: bool,
    pub on_regenerate: Callback<MouseEvent>,
}

#[function_component(PageActions)]
pub fn page_actions(props: &PageActionsProps) -> Html {
    html! {
        <div class="flex flex-wrap items-center gap-3">
            <Button
                disabled={props.busy}
                on_click={props.on_regenerate.clone()}
                class="inline-flex size-11 items-center justify-center rounded-lg bg-brand-action text-white disabled:opacity-50"
                title="Check answer"
                label="Check answer"
                data={DataAttributes::default().with("data-image-regenerate", "true")}
            >
                {"Generate another scene"}
            </Button>
            <Link<Route> to={Route::Settings} classes="rounded-lg border border-line px-4 py-2">
                {"AI and image server settings"}
            </Link<Route>>
        </div>
    }
}
