use crate::button::Button;
use crate::typography::Typography;
use yew::prelude::*;
use yew_icons::{Icon, IconData};

#[derive(Properties, PartialEq)]
pub struct ErrorStateViewProps {
    pub title: AttrValue,
    pub message: AttrValue,
    pub code: &'static str,
    pub on_retry: Option<Callback<MouseEvent>>,
    pub retry_icon_only: bool,
    pub diagnostics: Option<Html>,
    pub details: Option<Html>,
}

#[function_component(ErrorStateView)]
pub fn error_state_view(props: &ErrorStateViewProps) -> Html {
    html! {
        <div
            class="flex flex-col items-center gap-4 px-5 py-8 text-center"
            data-component="error-state"
            data-error-code={props.code}
        >
            <div
                class="flex size-12 items-center justify-center rounded-full bg-danger-surface text-danger"
                aria-hidden="true"
            >
                <Icon
                    data={IconData::LUCIDE_ALERT_TRIANGLE}
                    width="26px"
                    height="26px"
                />
            </div>
            <div
                role="alert"
                class="max-w-md space-y-2"
            >
                <h2
                    class="text-xl font-semibold text-ink"
                >
                    {props.title.clone()}
                </h2>
                <p
                    class={Typography::RelaxedMuted.class()}
                >
                    {props.message.clone()}
                </p>
            </div>
            if props.on_retry.is_some() || props.diagnostics.is_some() {
                <div class="flex flex-wrap items-center justify-center gap-2">
                    if let Some(on_retry) = props.on_retry.clone() {
                        <Button
                            on_click={on_retry}
                            label="Try again"
                            title="Try again"
                            class={if props.retry_icon_only {
                                "grid size-11 place-items-center rounded-lg bg-brand-action text-white cursor-theme-pointer hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-accent"
                            } else {
                                "inline-flex min-h-11 items-center gap-2 rounded-lg bg-brand-action px-4 font-semibold text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-accent"
                            }}
                        >
                            <Icon
                                data={IconData::LUCIDE_REFRESH_CW}
                                width="18px"
                                height="18px"
                            />
                            if !props.retry_icon_only { {"Try again"} }
                        </Button>
                    }
                    if let Some(diagnostics) = &props.diagnostics { {diagnostics.clone()} }
                </div>
            }
            if let Some(details) = &props.details {
                <div class="w-full max-w-lg">
                    {details.clone()}
                </div>
            }
        </div>
    }
}
