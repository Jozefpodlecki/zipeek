use yew::prelude::*;
use yew_icons::{Icon, IconData};

use super::technical_details::TechnicalDetails;
use super::{ErrorPresentation, ErrorRecovery};

#[derive(Properties, PartialEq)]
pub struct ErrorStateProps {
    pub error: ErrorPresentation,
    #[prop_or_default]
    pub on_retry: Option<Callback<MouseEvent>>,
    #[prop_or_default]
    pub retry_icon_only: bool,
}

#[function_component(ErrorState)]
pub fn error_state(props: &ErrorStateProps) -> Html {
    let error = &props.error;
    let retry = match error.recovery {
        ErrorRecovery::Retry | ErrorRecovery::RetryAndDiagnostics => props.on_retry.clone(),
        _ => None,
    };
    let diagnostics = matches!(
        error.recovery,
        ErrorRecovery::Diagnostics | ErrorRecovery::RetryAndDiagnostics
    );
    html! {
        <div
            class="flex flex-col items-center gap-4 px-5 py-8 text-center"
            data-component="error-state"
            data-error-code={error.code}
        >
            <div
                class="flex size-12 items-center justify-center rounded-full bg-danger-surface text-danger"
                aria-hidden="true"
            >
                <Icon data={IconData::LUCIDE_ALERT_TRIANGLE} width="26px" height="26px" />
            </div>
            <div role="alert" class="max-w-md space-y-2">
                <h2 class="text-xl font-semibold text-ink">{error.title.clone()}</h2>
                <p class="text-sm leading-relaxed text-muted">{error.message.clone()}</p>
            </div>
            if retry.is_some() || diagnostics {
                <div class="flex flex-wrap items-center justify-center gap-2">
                    if let Some(on_retry) = retry {
                        <button
                            type="button"
                            onclick={on_retry}
                            aria-label="Try again"
                            title="Try again"
                            class={if props.retry_icon_only {
                                "grid size-11 place-items-center rounded-lg bg-brand-action text-white cursor-theme-pointer hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-accent"
                            } else {
                                "inline-flex min-h-11 items-center gap-2 rounded-lg bg-brand-action px-4 font-semibold text-white hover:bg-brand-hover focus-visible:outline-2 focus-visible:outline-accent"
                            }}
                        >
                            <Icon data={IconData::LUCIDE_REFRESH_CW} width="18px" height="18px" />
                            if !props.retry_icon_only { {"Try again"} }
                        </button>
                    }
                    if diagnostics {
                        <a
                            href="#/debug"
                            class="inline-flex min-h-11 items-center rounded-lg border border-line px-4 text-ink hover:border-accent focus-visible:outline-2 focus-visible:outline-accent"
                        >
                            {"Diagnostics"}
                        </a>
                    }
                </div>
            }
            if let Some(details) = &error.details {
                <div class="w-full max-w-lg">
                    <TechnicalDetails code={error.code} details={details.clone()} />
                </div>
            }
        </div>
    }
}
