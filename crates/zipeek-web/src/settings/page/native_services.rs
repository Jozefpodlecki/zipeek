use super::service_details::ServiceDetails;
use crate::platform::service_management::*;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_local_tls::service::ServiceKind;
use zipeek_plugin_web::presentation::TechnicalDetails;
use zipeek_services::process::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;

#[derive(Clone, PartialEq, Properties)]
pub struct NativeServicePanelProps {
    pub service: ServiceHandle,
    #[prop_or_default]
    pub compact: bool,
}

impl NativeServicePanelProps {
    fn title(&self) -> &'static str {
        self.service.label()
    }

    fn icon(&self) -> IconData {
        match self.service.kind {
            ServiceKind::Ai => IconData::LUCIDE_CPU,
            ServiceKind::Image => IconData::LUCIDE_IMAGE,
            ServiceKind::Speech => IconData::LUCIDE_MIC,
        }
    }

    fn failure(&self) -> Option<&ServiceFailure> {
        let service = &self.service;
        let phase = service.status.as_ref().map(|status| status.phase);
        if service.busy || matches!(phase, Some(ServicePhase::Starting | ServicePhase::Stopping)) {
            return None;
        }
        service.error.as_ref().or_else(|| {
            service
                .status
                .as_ref()
                .and_then(|status| status.failure.as_ref())
        })
    }
}

#[derive(Clone, Copy)]
enum CardPhase<'a> {
    Starting,
    Stopping,
    Running,
    Acquired,
    ExternalReady,
    ExternalUnverified,
    Unreachable,
    Failed(Option<ServiceFailureKind>),
    CheckFailed,
    Stopped,
    Availability(&'a ServiceAvailability),
}

impl<'a> CardPhase<'a> {
    fn from_service(service: &'a ServiceHandle, failure: Option<&ServiceFailure>) -> Self {
        let phase = service.status.as_ref().map(|status| status.phase);
        match service.operation {
            Some(ServiceOperation::Starting) => return Self::Starting,
            Some(ServiceOperation::Stopping) => return Self::Stopping,
            None => {}
        }
        if matches!(&service.availability, ServiceAvailability::Failed(_)) {
            return Self::CheckFailed;
        }
        if phase == Some(ServicePhase::Starting) {
            return Self::Starting;
        }
        if phase == Some(ServicePhase::Stopping) {
            return Self::Stopping;
        }
        if service.is_running() {
            return if phase == Some(ServicePhase::Reconnected) {
                Self::Acquired
            } else {
                Self::Running
            };
        }
        if phase == Some(ServicePhase::External) {
            return if service.status.as_ref().is_some_and(|status| status.healthy) {
                Self::ExternalReady
            } else {
                Self::ExternalUnverified
            };
        }
        if phase == Some(ServicePhase::Unreachable) {
            return Self::Unreachable;
        }
        if failure.is_some() || phase == Some(ServicePhase::Failed) {
            return Self::Failed(failure.map(|failure| failure.kind));
        }
        if phase == Some(ServicePhase::Stopped) {
            return Self::Stopped;
        }
        Self::Availability(&service.availability)
    }

    const fn failure_label(kind: ServiceFailureKind) -> &'static str {
        match kind {
            ServiceFailureKind::Start => "Failed to start",
            ServiceFailureKind::Stop => "Failed to stop",
            ServiceFailureKind::Exit => "Exited unexpectedly",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Starting => "Starting",
            Self::Stopping => "Stopping",
            Self::Running => "Running · Managed",
            Self::Acquired => "Running · Acquired",
            Self::ExternalReady => "Ready · External",
            Self::ExternalUnverified => "External · Unverified",
            Self::Unreachable => "Unreachable",
            Self::Failed(Some(kind)) => Self::failure_label(kind),
            Self::Failed(None) => "Failed",
            Self::CheckFailed => "Check failed",
            Self::Stopped => "Stopped",
            Self::Availability(availability) => availability.label(),
        }
    }

    const fn tone(self) -> &'static str {
        match self {
            Self::Starting | Self::Stopping | Self::Running | Self::Acquired => "accent",
            Self::Unreachable | Self::Failed(_) | Self::CheckFailed => "danger",
            _ => "muted",
        }
    }

    const fn icon(self) -> IconData {
        match self {
            Self::Starting | Self::Stopping => IconData::LUCIDE_REFRESH_CW,
            Self::Running | Self::Acquired | Self::ExternalReady => IconData::LUCIDE_CHECK,
            Self::ExternalUnverified | Self::Unreachable | Self::Failed(_) | Self::CheckFailed => {
                IconData::LUCIDE_ALERT_TRIANGLE
            }
            Self::Stopped => IconData::LUCIDE_SQUARE,
            Self::Availability(availability) => match availability {
                ServiceAvailability::Available => IconData::LUCIDE_CHECK,
                ServiceAvailability::Unavailable => IconData::LUCIDE_SQUARE,
                _ => IconData::LUCIDE_REFRESH_CW,
            },
        }
    }

    const fn external(self) -> bool {
        matches!(self, Self::ExternalReady | Self::ExternalUnverified)
    }

    const fn spinning(self) -> bool {
        matches!(self, Self::Starting | Self::Stopping)
    }
}

#[function_component(NativeServicePanel)]
pub fn native_service_panel(props: &NativeServicePanelProps) -> Html {
    let service = &props.service;
    let label = props.title();
    let failure = props.failure();
    let phase = CardPhase::from_service(service, failure);
    let checking = matches!(service.availability, ServiceAvailability::Checking);
    let starting = matches!(phase, CardPhase::Starting);
    let stopping = matches!(phase, CardPhase::Stopping);
    let phase_icon_class = if phase.spinning() {
        "animate-spin motion-reduce:animate-none"
    } else {
        ""
    };
    let probe_error = match &service.availability {
        ServiceAvailability::Failed(message) => Some(message.as_str()),
        _ => None,
    };
    let failure_label = if service.error.is_some() {
        "Last management error"
    } else {
        "Reported service failure"
    };
    let diagnostic_failure = failure.map(|failure| {
        format!(
            "{}: {}: {}",
            failure_label,
            CardPhase::failure_label(failure.kind),
            failure.details
        )
    });
    let details = failure
        .map(|failure| failure.details.as_str())
        .or(probe_error);
    let summary = details.map(|message| {
        let first = message.lines().next().unwrap_or(message);
        first.split(". Searched:").next().unwrap_or(first)
    });
    let failure_prefix = failure
        .filter(|failure| !matches!(phase, CardPhase::Failed(Some(kind)) if kind == failure.kind))
        .map(|failure| CardPhase::failure_label(failure.kind));
    let start_label = if failure.is_some() || matches!(phase, CardPhase::Failed(_)) {
        "Retry start"
    } else {
        "Start service"
    };
    let on_refresh = service.refresh.reform(|_: MouseEvent| ());
    let on_start = service.start.reform(|_: MouseEvent| ());
    let on_stop = service.stop.reform(|_: MouseEvent| ());
    let start_icon = if starting {
        IconData::LUCIDE_REFRESH_CW
    } else {
        IconData::LUCIDE_PLAY
    };
    let stop_icon = if stopping {
        IconData::LUCIDE_REFRESH_CW
    } else {
        IconData::LUCIDE_SQUARE
    };
    let refresh_icon_class = if checking {
        "animate-spin motion-reduce:animate-none"
    } else {
        ""
    };
    let start_icon_class = if starting { phase_icon_class } else { "" };
    let stop_icon_class = if stopping { phase_icon_class } else { "" };
    html! {
        <section
            data-ui="service-card"
            data-compact={props.compact.to_string()}
            data-native-service={service.name()}
            aria-label={label}
            aria-busy={service.busy.to_string()}
            class="min-w-0 rounded-xl border border-line bg-surface p-3 data-[compact=true]:rounded-lg data-[compact=true]:bg-raised/50 data-[compact=true]:py-2"
        >
            <div class="flex min-w-0 flex-wrap items-center justify-between gap-3">
                <div class="flex min-w-0 flex-1 items-center gap-3">
                    if !props.compact {
                        <span
                            class="grid size-9 shrink-0 place-items-center rounded-lg bg-raised text-accent"
                            aria-hidden="true"
                        >
                            <Icon
                                data={props.icon()}
                                width="19px"
                                height="19px"
                            />
                        </span>
                    }
                    <div class="min-w-0 space-y-1">
                        if !props.compact {
                            <h3 class="break-words font-semibold text-ink">{label}</h3>
                        }
                        <div
                            role="status"
                            aria-live="polite"
                        >
                            <span
                                data-tone={phase.tone()}
                                class="inline-flex items-center gap-1.5 text-xs font-medium text-muted data-[tone=accent]:text-accent data-[tone=danger]:text-danger"
                            >
                                <Icon
                                    data={phase.icon()}
                                    width="14px"
                                    height="14px"
                                    class={phase_icon_class}
                                />
                                {phase.label()}
                            </span>
                        </div>
                    </div>
                </div>
                <div class="flex flex-wrap items-center gap-2 max-sm:w-full sm:justify-end">
                    if let Some(status) = service.status.as_ref() {
                        <ServiceDetails
                            label={label}
                            status={status.clone()}
                            current_status={phase.label()}
                            tone={phase.tone()}
                            operation_error={diagnostic_failure.clone()}
                            snapshot_pending={service.operation.is_some() || checking || probe_error.is_some()}
                            checking={checking}
                            check_error={probe_error.map(str::to_owned)}
                        />
                    }
                    <IconButton
                        on_click={on_refresh}
                        disabled={!service.can_refresh()}
                        label={format!("Check {label} health")}
                        title="Check health"
                        variant={ButtonVariant::RaisedIcon}
                        class="max-lg:size-12"
                        data={DataAttributes::default().with("data-service-health", service.name())}
                        icon={IconData::LUCIDE_REFRESH_CW}
                        icon_class={refresh_icon_class}
                    />
                    if service.supports_start_stop() {
                        if !props.compact || service.can_start() || starting {
                            <IconButton
                                on_click={on_start}
                                disabled={!service.can_start()}
                                title={start_label}
                                label={format!("Start {label}")}
                                variant={ButtonVariant::RaisedIcon}
                                class="max-lg:size-12"
                                data={DataAttributes::default().with("data-service-start", service.name())}
                                icon={start_icon}
                                icon_class={start_icon_class}
                            />
                        }
                        if !props.compact || service.can_stop() || stopping {
                            <IconButton
                                on_click={on_stop}
                                disabled={!service.can_stop()}
                                title="Stop service"
                                label={format!("Stop {label}")}
                                variant={ButtonVariant::RaisedIcon}
                                class="max-lg:size-12"
                                data={DataAttributes::default().with("data-service-stop", service.name())}
                                icon={stop_icon}
                                icon_class={stop_icon_class}
                            />
                        }
                    }
                </div>
            </div>
            if let Some(message) = details {
                <div class="mt-3 space-y-2">
                    <p
                        class="break-words text-sm text-danger"
                        role="alert"
                        data-service-error={service.name()}
                    >
                        if let Some(prefix) = failure_prefix {
                            {format!("{prefix}: ")}
                        }
                        {summary.unwrap_or(message)}
                    </p>
                    <TechnicalDetails
                        code="SERVICE_LIFECYCLE"
                        details={message.to_owned()}
                    />
                </div>
            } else if phase.external() {
                if let Some(message) = service.status.as_ref().and_then(|status| status.acquisition_error.as_deref()) {
                    <p
                        class="mt-3 break-words text-sm text-muted"
                        data-service-acquisition-error={service.name()}
                    >
                        {message}
                    </p>
                }
            } else if matches!(phase, CardPhase::Unreachable) {
                if let Some(status) = &service.status {
                    <p class="mt-3 break-words text-sm text-muted">{status.message.clone()}</p>
                }
            }
        </section>
    }
}
