use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::technical_details::TechnicalDetails;

#[derive(Properties, PartialEq)]
pub struct InlineErrorProps {
    pub message: AttrValue,
    pub code: &'static str,
    pub details: String,
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
}

#[function_component(InlineError)]
pub fn inline_error(props: &InlineErrorProps) -> Html {
    html! {
        <div class="min-w-0 space-y-2 rounded-lg border border-line bg-surface p-3 text-sm" data-component="inline-error">
            <div class="flex items-start gap-2" role="alert">
                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} class="shrink-0 text-accent" width="18px" height="18px" />
                <p class="min-w-0 font-medium text-ink">{props.message.clone()}</p>
            </div>
            if let Some(on_retry) = props.on_retry.clone() {
                <button
                    type="button"
                    onclick={on_retry}
                    class="min-h-10 rounded-lg border border-line px-3 text-sm text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                >
                    {"Try again"}
                </button>
            }
            <TechnicalDetails code={props.code} details={props.details.clone()} />
        </div>
    }
}
