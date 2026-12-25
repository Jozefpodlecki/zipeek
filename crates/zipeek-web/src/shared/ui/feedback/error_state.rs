use yew::prelude::*;
use zipeek_ui::feedback::ErrorStateView;

use zipeek_plugin_web::presentation::TechnicalDetails;
use super::*;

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
    let diagnostics = diagnostics.then(|| html! {
        <a
            href="#/debug"
            class="inline-flex min-h-11 items-center rounded-lg border border-line px-4 text-ink hover:border-accent focus-visible:outline-2 focus-visible:outline-accent"
        >{"Diagnostics"}</a>
    });
    let details = error.details.as_ref().map(|details| {
        html! {
            <TechnicalDetails
                code={error.code}
                details={details.clone()}
            />
        }
    });
    html! { <ErrorStateView title={error.title.clone()} message={error.message.clone()} code={error.code}
    on_retry={retry} retry_icon_only={props.retry_icon_only} {diagnostics} {details} /> }
}
