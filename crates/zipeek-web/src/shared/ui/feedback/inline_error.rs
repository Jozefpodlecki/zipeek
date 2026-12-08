use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::technical_details::TechnicalDetails;

#[derive(Properties, PartialEq)]
pub struct InlineErrorProps {
    pub message: AttrValue,
    #[prop_or_default]
    pub description: Option<AttrValue>,
    pub code: &'static str,
    pub details: String,
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
}

#[function_component(InlineError)]
pub fn inline_error(props: &InlineErrorProps) -> Html {
    html! {
        <div class="min-w-0 space-y-2 rounded-lg border border-danger-border bg-danger-surface p-3 text-sm" data-component="inline-error" data-error-code={props.code}>
            <div class="flex items-start gap-2" role="alert">
                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} class="shrink-0 text-danger" width="18px" height="18px" />
                <div class="min-w-0 space-y-1">
                    <p class="font-medium text-ink">{props.message.clone()}</p>
                    if let Some(description) = &props.description {
                        <p class="text-sm leading-relaxed text-muted">{description.clone()}</p>
                    }
                </div>
            </div>
            if let Some(on_retry) = props.on_retry.clone() {
                <button
                    type="button"
                    onclick={on_retry}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon data={IconData::LUCIDE_REFRESH_CW} width="16px" height="16px" />
                    {"Try again"}
                </button>
            }
            <TechnicalDetails code={props.code} details={props.details.clone()} />
        </div>
    }
}
