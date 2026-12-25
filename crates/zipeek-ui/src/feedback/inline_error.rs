use crate::button::Button;
use crate::typography::Typography;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct InlineErrorViewProps {
    pub message: AttrValue,
    pub description: Option<AttrValue>,
    pub code: &'static str,
    pub details: Html,
    pub on_retry: Option<Callback<MouseEvent>>,
}

#[function_component(InlineErrorView)]
pub fn inline_error_view(props: &InlineErrorViewProps) -> Html {
    html! {
        <div
            class="min-w-0 space-y-2 rounded-lg border border-danger-border bg-danger-surface p-3 text-sm"
            data-component="inline-error"
            data-error-code={props.code}
        >
            <div
                class="flex items-start gap-2"
                role="alert"
            >
                <Icon
                    data={IconData::LUCIDE_ALERT_TRIANGLE}
                    class="shrink-0 text-danger"
                    width="18px"
                    height="18px"
                />
                <div class="min-w-0 space-y-1">
                    <p class="font-medium text-ink">{props.message.clone()}</p>
                    if let Some(description) = &props.description {
                        <p class={Typography::RelaxedMuted.class()}>{description.clone()}</p>
                    }
                </div>
            </div>
            if let Some(on_retry) = props.on_retry.clone() {
                <Button
                    on_click={on_retry}
                    class="inline-flex min-h-10 items-center gap-2 rounded-lg border border-line px-3 text-sm text-ink hover:bg-raised focus-visible:outline-2 focus-visible:outline-accent"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="16px"
                        height="16px"
                    />
                    {"Try again"}
                </Button>
            }
            {props.details.clone()}
        </div>
    }
}
