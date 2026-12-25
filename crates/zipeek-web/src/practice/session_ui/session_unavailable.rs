use yew::prelude::*;
use yew_icons::{Icon, IconData};
use yew_router::prelude::*;
use zipeek_application::practice::session::SessionStateError;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

use crate::app::Route;
use crate::practice::session_store::PracticeSessionError;

#[derive(Properties, PartialEq)]
pub struct SessionUnavailableProps {
    pub error: PracticeSessionError,
    pub on_retry: Callback<MouseEvent>,
}

fn recovery_message(error: &PracticeSessionError) -> (&'static str, &'static str, bool) {
    match error {
        PracticeSessionError::State(SessionStateError::InvalidStoredSession) => (
            "Session cannot be restored",
            "The saved format may have changed or the session data may be damaged. Your Word Sets are stored separately.",
            false,
        ),
        PracticeSessionError::CatalogueConfiguration(_) => (
            "Exercise configuration unavailable",
            "The current dictionary no longer admits these exercise settings. Your saved session has been preserved.",
            false,
        ),
        PracticeSessionError::CatalogueRequirements(_) => (
            "Exercise requirements unavailable",
            "The current dictionary no longer admits the requirements of this saved session. Your saved session has been preserved.",
            false,
        ),
        PracticeSessionError::UnregisteredExercise(_) => (
            "Exercise unavailable",
            "This saved session requires an exercise not available in the current product or dictionary. Your saved session has been preserved.",
            false,
        ),
        PracticeSessionError::NotFound
        | PracticeSessionError::State(SessionStateError::InvalidId) => (
            "Session not found",
            "The link may be outdated or its browser data may have been cleared.",
            false,
        ),
        PracticeSessionError::Observation(error) if error.is_conflict() => (
            "Learning history conflict",
            "A saved observation differs from this session. Your session has been preserved.",
            true,
        ),
        PracticeSessionError::Observation(_)
        | PracticeSessionError::State(SessionStateError::EvidenceEncoding(_))
        | PracticeSessionError::Storage(_)
        | PracticeSessionError::Lock(_)
        | PracticeSessionError::BrowserStorage(_) => (
            "Storage unavailable",
            "Check that browser storage is available, then retry.",
            true,
        ),
        PracticeSessionError::State(SessionStateError::OutOfDate)
        | PracticeSessionError::State(SessionStateError::WrongSession) => (
            "Session has changed",
            "Another tab or a newer revision may have replaced this session.",
            true,
        ),
        _ => (
            "Unable to restore session",
            "The saved session could not be restored safely.",
            true,
        ),
    }
}

#[function_component(SessionUnavailable)]
pub fn session_unavailable(props: &SessionUnavailableProps) -> Html {
    let (title, detail, retry_recommended) = recovery_message(&props.error);
    html! {
        <section
            data-component="practice-session-unavailable"
            data-session-error={match &props.error {
            PracticeSessionError::State(SessionStateError::InvalidStoredSession) => "invalid-stored-session",
            PracticeSessionError::UnregisteredExercise(_) => "unregistered-exercise",
            PracticeSessionError::CatalogueConfiguration(_) => "catalogue-configuration",
            PracticeSessionError::CatalogueRequirements(_) => "catalogue-requirements",
            PracticeSessionError::NotFound => "not-found",
            PracticeSessionError::State(SessionStateError::InvalidId) => "invalid-id",
            PracticeSessionError::Observation(error) if error.is_conflict() => "observation-conflict",
            PracticeSessionError::Observation(_)
            | PracticeSessionError::State(SessionStateError::EvidenceEncoding(_))
        | PracticeSessionError::Storage(_)
            | PracticeSessionError::Lock(_)
            | PracticeSessionError::BrowserStorage(_) => "storage",
            PracticeSessionError::State(SessionStateError::OutOfDate) => "out-of-date",
            _ => "other",
        }}
            class="mx-auto w-full max-w-md rounded-2xl border border-line bg-surface/95 p-6 shadow-lg sm:p-8"
        >
            <div
                class="flex flex-col items-center gap-3 text-center"
                role="alert"
                aria-labelledby="session-recovery-heading"
            >
                <div
                    class="grid size-12 place-items-center rounded-xl border border-line bg-raised text-accent"
                    aria-hidden="true"
                >
                    <Icon
                        data={IconData::LUCIDE_ALERT_TRIANGLE}
                        width="24"
                        height="24"
                    />
                </div>
                <h1
                    id="session-recovery-heading"
                    class="text-xl font-semibold text-ink sm:text-2xl"
                >{title}</h1>
                <p class="text-sm leading-6 text-muted">{detail}</p>
                <div class="mt-2 flex flex-wrap items-center justify-center gap-3">
                    <Link<Route> to={Route::PracticeSetup} classes={ButtonVariant::RecoveryBack.class()}>
                        <span
                            title="Back to Practice setup"
                            class="grid size-full place-items-center"
                        >
                            <span aria-hidden="true"><Icon data={IconData::LUCIDE_ARROW_LEFT} width="20" height="20" /></span>
                            <span class="sr-only">{"Back to Practice setup"}</span>
                        </span>
                    </Link<Route>>
                    if retry_recommended {
                        <Button
                            on_click={props.on_retry.clone()}
                            title="Retry session recovery"
                            label="Retry session recovery"
                            variant={ButtonVariant::RecoveryRetry}
                            data={DataAttributes::default().with("data-practice-session-restore-retry", "")}
                        >
                            <span aria-hidden="true"><Icon data={IconData::LUCIDE_REFRESH_CW} width="20" height="20" /></span>
                        </Button>
                    }
                </div>
            </div>
        </section>
    }
}
