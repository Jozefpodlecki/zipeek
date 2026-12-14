use super::service_actions::{ServiceCapability, ServiceOwnership};
use crate::platform::service_management::ServiceAvailability;
use crate::platform::service_management::ServiceHandle;
use crate::platform::service_management::ServiceOperation;
use crate::shared::ui::TechnicalDetails;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_services::process::{ServiceFailureKind, ServicePhase};
use zipeek_local_tls::service::ServiceOwnership as ProcessOwnership;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::{ButtonVariant, IconButton};

#[derive(Clone, PartialEq, Properties)]
pub struct NativeServicePanelProps {
    pub service: ServiceHandle,
    #[prop_or_default]
    pub compact: bool,
}

#[function_component(NativeServicePanel)]
pub fn native_service_panel(props: &NativeServicePanelProps) -> Html {
    let service = &props.service;
    let owner = if service.managed {
        ServiceOwnership::Managed
    } else {
        ServiceOwnership::External
    };
    let on_start = {
        let action = service.start.clone();
        Callback::from(move |_: MouseEvent| action.emit(()))
    };
    let on_stop = {
        let action = service.stop.clone();
        Callback::from(move |_: MouseEvent| action.emit(()))
    };
    let on_refresh = {
        let action = service.refresh.clone();
        Callback::from(move |_: MouseEvent| action.emit(()))
    };
    let (label, icon) = match service.name {
        "ai" => ("Language AI", IconData::LUCIDE_CPU),
        "image" => ("Image generation", IconData::LUCIDE_IMAGE),
        "speech" => ("Speech", IconData::LUCIDE_MIC),
        _ => ("Local service", IconData::LUCIDE_SERVER),
    };
    let checking = matches!(&service.availability, ServiceAvailability::Checking);
    let starting = service.operation == Some(ServiceOperation::Starting);
    let stopping = service.operation == Some(ServiceOperation::Stopping);
    let phase = service.status.as_ref().map(|status| status.phase);
    let running = matches!(phase, Some(ServicePhase::Running | ServicePhase::Reconnected))
        && service.status.as_ref().is_some_and(|status| status.healthy);
    let external = phase == Some(ServicePhase::External);
    let failure = if service.busy || matches!(phase, Some(ServicePhase::Starting | ServicePhase::Stopping)) {
        None
    } else {
        service.error.as_ref().or_else(|| {
            service
                .status
                .as_ref()
                .and_then(|status| status.failure.as_ref())
        })
    };
    let failure_label = failure.map(|failure| match failure.kind {
        ServiceFailureKind::Start => "Failed to start",
        ServiceFailureKind::Stop => "Failed to stop",
        ServiceFailureKind::Exit => "Exited unexpectedly",
    });
    let probe_error = match &service.availability {
        ServiceAvailability::Failed(message) => Some(message.as_str()),
        _ => None,
    };
    let (phase_label, phase_color, phase_icon) = if starting || phase == Some(ServicePhase::Starting) {
        ("Starting", "text-accent", IconData::LUCIDE_REFRESH_CW)
    } else if stopping || phase == Some(ServicePhase::Stopping) {
        ("Stopping", "text-accent", IconData::LUCIDE_REFRESH_CW)
    } else if running {
        (
            if phase == Some(ServicePhase::Reconnected) {
                "Acquired"
            } else {
                "Running"
            },
            "text-accent",
            IconData::LUCIDE_CHECK,
        )
    } else if external {
        ("External", "text-muted", IconData::LUCIDE_ALERT_TRIANGLE)
    } else if phase == Some(ServicePhase::Unreachable) {
        (
            "Unreachable",
            "text-danger",
            IconData::LUCIDE_ALERT_TRIANGLE,
        )
    } else if failure.is_some() || phase == Some(ServicePhase::Failed) {
        (
            failure_label.unwrap_or("Failed"),
            "text-danger",
            IconData::LUCIDE_ALERT_TRIANGLE,
        )
    } else if probe_error.is_some() {
        (
            "Check failed",
            "text-danger",
            IconData::LUCIDE_ALERT_TRIANGLE,
        )
    } else if phase == Some(ServicePhase::Stopped) {
        ("Stopped", "text-muted", IconData::LUCIDE_SQUARE)
    } else {
        let icon = match service.availability {
            ServiceAvailability::Available => IconData::LUCIDE_CHECK,
            ServiceAvailability::Unavailable => IconData::LUCIDE_SQUARE,
            _ => IconData::LUCIDE_REFRESH_CW,
        };
        (service.availability.label(), "text-muted", icon)
    };
    let acquisition_error = service.status.as_ref().and_then(|status| status.acquisition_error.as_deref());
    let identity_details = service.status.as_ref().and_then(|status| {
        let health = status.health.as_ref()?;
        let ownership = match &health.ownership {
            ProcessOwnership::Unmanaged => "Unmanaged".to_owned(),
            ProcessOwnership::Managed { owner_id } => {
                format!("Managed ({})", owner_id.as_str())
            }
            ProcessOwnership::Unavailable => "Unavailable".to_owned(),
        };
        Some(format!(
            "Backend: {}\nPID: {}\nVersion: {}\nProtocol: {}\nInstance: {}\nService initialized (Unix ms): {}\nExecutable: {}\nOwnership: {}",
            health.backend,
            health.identity.process_id,
            health.identity.version,
            health.identity.protocol_version,
            health.identity.instance_id.as_str(),
            health.identity.started_at_unix_ms,
            status.executable.as_deref().unwrap_or("Unverified"),
            ownership,
        ))
    });
    let details = failure
        .map(|failure| failure.details.as_str())
        .or(probe_error);
    let summary = details.map(|message| {
        let first = message.lines().next().unwrap_or(message);
        first.split(". Searched:").next().unwrap_or(first)
    });

    let container = if props.compact {
        "rounded-lg border border-line bg-raised/50 px-3 py-2"
    } else {
        "rounded-xl border border-line bg-surface p-3 sm:p-4"
    };
    let start_label = if failure.is_some() || phase == Some(ServicePhase::Failed) {
        "Retry start"
    } else {
        "Start service"
    };
    html! {
        <section class={container} aria-label={label} data-native-service={service.name} aria-busy={service.busy.to_string()}>
            <div class="flex flex-col gap-4 sm:flex-row sm:items-center sm:justify-between">
                <div class="flex min-w-0 items-start gap-3">
                    if !props.compact {
                        <span class="grid size-9 shrink-0 place-items-center rounded-lg bg-raised text-accent" aria-hidden="true">
                            <Icon data={icon} width="19px" height="19px" />
                        </span>
                    }
                    <div class="min-w-0 space-y-1">
                        if !props.compact { <h3 class="font-semibold text-ink">{label}</h3> }
                        <div class="flex flex-wrap items-center gap-2 pt-1" role="status" aria-live="polite">
                            <span class={classes!("inline-flex", "items-center", "gap-1.5", "text-xs", "font-medium", phase_color)}>
                                <Icon data={phase_icon} width="14px" height="14px" class={if starting || stopping || phase == Some(ServicePhase::Starting) || phase == Some(ServicePhase::Stopping) {"animate-spin motion-reduce:animate-none"} else {""}} />
                                {phase_label}
                            </span>
                        </div>
                    </div>
                </div>
                <div class="flex shrink-0 flex-wrap items-center gap-2 sm:justify-end">
                    <IconButton on_click={on_refresh} disabled={checking || service.busy} label={format!("Check {label} health")} title="Check health" variant={ButtonVariant::RaisedIcon} data={DataAttributes::default().with("data-service-health", service.name)} icon={IconData::LUCIDE_REFRESH_CW} width="16px" height="16px" icon_class={if checking {"animate-spin motion-reduce:animate-none"} else {""}} />
                    if owner.supports(ServiceCapability::Start) && owner.supports(ServiceCapability::Stop) {
                        if !props.compact || service.can_start() || starting {
                            <IconButton on_click={on_start} disabled={!service.can_start()} title={start_label} label={format!("Start {label}")} variant={ButtonVariant::RaisedIcon} data={DataAttributes::default().with("data-service-start", service.name)} icon={if starting {IconData::LUCIDE_REFRESH_CW} else {IconData::LUCIDE_PLAY}} width="16px" height="16px" icon_class={if starting {"animate-spin motion-reduce:animate-none"} else {""}} />
                        }
                        if !props.compact || service.can_stop() || stopping {
                            <IconButton on_click={on_stop} disabled={!service.can_stop()} title="Stop service" label={format!("Stop {label}")} variant={ButtonVariant::RaisedIcon} data={DataAttributes::default().with("data-service-stop", service.name)} icon={if stopping {IconData::LUCIDE_REFRESH_CW} else {IconData::LUCIDE_SQUARE}} width="16px" height="16px" icon_class={if stopping {"animate-spin motion-reduce:animate-none"} else {""}} />
                        }
                    }
                </div>
            </div>
            if let Some(message) = details {
                <div class="mt-3 space-y-2">
                    <p class="break-words text-sm text-danger" role="alert" data-service-error={service.name}>
                        if let Some(label) = failure_label.filter(|label| *label != phase_label) {
                            {format!("{label}: ")}
                        }
                        {summary.unwrap_or(message)}
                    </p>
                    <TechnicalDetails code="SERVICE_LIFECYCLE" details={message.to_owned()} />
                </div>
            } else if external {
                if let Some(message) = acquisition_error {
                    <p class="mt-3 break-words text-sm text-muted" data-service-acquisition-error={service.name}>{message}</p>
                }
            } else if phase == Some(ServicePhase::Unreachable) {
                if let Some(status) = &service.status {
                    <p class="mt-3 text-sm text-muted">{status.message.clone()}</p>
                }
            }
            if let Some(details) = identity_details {
                <div class="mt-2" data-service-identity={service.name}>
                    <TechnicalDetails code="SERVICE_IDENTITY" details={details} />
                </div>
            }
        </section>
    }
}
