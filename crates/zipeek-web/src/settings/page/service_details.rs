use js_sys::Date;
use wasm_bindgen::JsValue;
use yew::prelude::*;
use zipeek_local_tls::service::*;
use zipeek_plugin_web::presentation::use_copy_diagnostics;
use zipeek_services::process::*;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::CopyButton;
use zipeek_ui::display::*;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::overlay::*;

struct ServiceDiagnostics {
    reported: Vec<DescriptionItem>,
    runtime: Vec<DescriptionItem>,
    identity: Vec<DescriptionItem>,
}

impl ServiceDiagnostics {
    fn new(status: &ServiceStatus) -> Self {
        let reported = vec![
            DescriptionItem::new("Last reported phase", Self::phase_label(status.phase)),
            DescriptionItem::new(
                "Last reported health",
                if status.healthy {
                    "Healthy"
                } else {
                    "Not ready"
                },
            ),
            DescriptionItem::new("Ownership", Self::ownership_label(status)),
        ];
        let mut runtime = Vec::new();
        let mut identity = Vec::new();
        if let Some(pid) = status.pid {
            runtime.push(DescriptionItem::new("Owned PID", pid.to_string()));
        }
        if let Some(health) = &status.health {
            let service = &health.identity;
            let readiness = match health.status {
                ServiceHealthStatus::Ready => "Ready",
                ServiceHealthStatus::Stopping => "Stopping",
            };
            runtime.extend([
                DescriptionItem::new("Backend", health.backend.clone()),
                DescriptionItem::new("Version", service.version.clone()),
                DescriptionItem::new("Protocol", service.protocol_version.to_string()),
                DescriptionItem::new("Endpoint readiness", readiness),
                DescriptionItem::new(
                    "Initialized (UTC)",
                    Self::initialized(service.started_at_unix_ms),
                ),
                DescriptionItem::new(
                    "Since start (calc.)",
                    Self::uptime(service.started_at_unix_ms),
                ),
            ]);
            if status.pid != Some(service.process_id) {
                identity.push(DescriptionItem::new(
                    "Reported PID",
                    service.process_id.to_string(),
                ));
            }
            identity.push(DescriptionItem::new(
                "Instance ID",
                service.instance_id.as_str().to_owned(),
            ));
            if let ServiceOwnership::Managed { owner_id } = &health.ownership {
                identity.push(DescriptionItem::new(
                    "Reported owner ID",
                    owner_id.as_str().to_owned(),
                ));
            }
        }
        if let Some(path) = &status.executable {
            let filename = path.rsplit(['/', '\\']).next().unwrap_or(path.as_str());
            identity.push(DescriptionItem::new("Executable", filename.to_owned()));
            identity.push(DescriptionItem::new("Executable path", path.clone()));
        }
        if let Some(path) = &status.model_path {
            identity.push(DescriptionItem::new("Configured model path", path.clone()));
        }
        if let Some(failure) = &status.failure {
            identity.push(DescriptionItem::new(
                "Reported failure",
                failure.details.clone(),
            ));
        }
        if let Some(error) = &status.acquisition_error {
            identity.push(DescriptionItem::new("Acquisition", error.clone()));
        }
        if !status.message.is_empty() {
            identity.push(DescriptionItem::new(
                "Registry message",
                status.message.clone(),
            ));
        }
        Self {
            reported,
            runtime,
            identity,
        }
    }

    const fn phase_label(phase: ServicePhase) -> &'static str {
        match phase {
            ServicePhase::Stopped => "Stopped",
            ServicePhase::Starting => "Starting",
            ServicePhase::Running => "Running",
            ServicePhase::Stopping => "Stopping",
            ServicePhase::Failed => "Failed",
            ServicePhase::External => "External",
            ServicePhase::Reconnected => "Acquired",
            ServicePhase::Unreachable => "Unreachable",
        }
    }

    fn ownership_label(status: &ServiceStatus) -> &'static str {
        if status.owned {
            return if status.phase == ServicePhase::Reconnected {
                "Acquired by this Zipeek instance"
            } else {
                "Managed by this Zipeek instance"
            };
        }
        match status.health.as_ref().map(|health| &health.ownership) {
            Some(ServiceOwnership::Unmanaged) => "Unmanaged",
            Some(ServiceOwnership::Managed { .. }) => "Managed (reported, not owned here)",
            Some(ServiceOwnership::Unavailable) => "Unavailable",
            None => "Not verified",
        }
    }

    fn initialized(timestamp_ms: u64) -> String {
        let date = Date::new(&JsValue::from_f64(timestamp_ms as f64));
        if !date.get_time().is_finite() || timestamp_ms == 0 {
            return "Unavailable".into();
        }
        date.to_iso_string()
            .as_string()
            .map(|value| value.replace('T', " ").replace('Z', ""))
            .unwrap_or_else(|| "Unavailable".into())
    }

    fn uptime(timestamp_ms: u64) -> String {
        let now = Date::now() as u64;
        if timestamp_ms == 0 || now < timestamp_ms {
            return "Unavailable".into();
        }
        duration_label(now - timestamp_ms)
    }

    fn copy_text(&self, props: &ServiceDetailsProps) -> String {
        let mut lines = vec![
            props.label.to_string(),
            format!("Status: {}", props.current_status),
        ];
        if let Some(error) = &props.operation_error {
            lines.push(error.clone());
        }
        if let Some(error) = &props.check_error {
            lines.push(format!("Health check error: {error}"));
        }
        if props.snapshot_pending {
            lines.push("Runtime values are from the last reported status".into());
        }
        lines.extend(
            self.reported
                .iter()
                .chain(&self.runtime)
                .chain(&self.identity)
                .map(|item| format!("{}: {}", item.label, item.value)),
        );
        lines.join("\n")
    }
}

#[derive(Properties, PartialEq)]
pub struct ServiceDetailsProps {
    pub label: AttrValue,
    pub status: ServiceStatus,
    pub current_status: &'static str,
    pub tone: &'static str,
    #[prop_or_default]
    pub operation_error: Option<String>,
    #[prop_or_default]
    pub check_error: Option<String>,
    pub snapshot_pending: bool,
    pub checking: bool,
}

#[function_component(ServiceDetails)]
pub fn service_details(props: &ServiceDetailsProps) -> Html {
    let details = ServiceDiagnostics::new(&props.status);
    let on_copy = use_copy_diagnostics(details.copy_text(props));
    let health = if props.status.healthy {
        "Healthy"
    } else {
        "Not ready"
    };
    html! {
        <InfoPopover
            title={props.label.clone()}
            label={format!("Information about {}", props.label)}
            density={InfoPopoverDensity::Compact}
            data={DataAttributes::default().with("data-service-identity", props.status.service.name())}
        >
            <section
                class="min-w-0 space-y-1 text-sm"
                aria-label="Current service status"
            >
                <div class="flex min-w-0 flex-wrap items-baseline gap-x-2 gap-y-0.5">
                    <p
                        data-part="current-status"
                        data-tone={props.tone}
                        class="min-w-0 font-semibold [overflow-wrap:anywhere] data-[tone=accent]:text-accent data-[tone=danger]:text-danger"
                    >
                        {props.current_status}
                    </p>
                    <p class="min-w-0 text-muted [overflow-wrap:anywhere]">
                        {format!("Last reported health: {health}")}
                    </p>
                </div>
                if props.checking {
                    <p class="text-muted">{"Checking health…"}</p>
                }
                if let Some(error) = &props.check_error {
                    <p
                        class="text-danger [overflow-wrap:anywhere]"
                        role="alert"
                    >
                        {format!("Health check: {}", error.lines().next().unwrap_or(error))}
                    </p>
                }
                if let Some(error) = &props.operation_error {
                    <p class="text-danger [overflow-wrap:anywhere]">
                        {error.lines().next().unwrap_or(error).to_owned()}
                    </p>
                }
                if let Some(error) = &props.status.acquisition_error {
                    <p class="text-muted [overflow-wrap:anywhere]">{error.clone()}</p>
                }
                if props.status.phase == ServicePhase::Unreachable && !props.status.message.is_empty() {
                    <p class="text-muted [overflow-wrap:anywhere]">{props.status.message.clone()}</p>
                }
            </section>
            if !details.runtime.is_empty() {
                <section
                    class="min-w-0 border-t border-line pt-1"
                    aria-label="Last reported runtime information"
                >
                    if props.snapshot_pending {
                        <h4 class="mb-1 text-xs text-muted">{"Last reported runtime"}</h4>
                    }
                    <DescriptionList
                        items={details.runtime}
                        density={DescriptionListDensity::Compact}
                    />
                </section>
            }
            <DisclosurePanel
                summary={html! { <span class="min-w-0 [overflow-wrap:anywhere]">{"Process identity and reported status"}</span> }}
                class="min-w-0 border-t border-line pt-1"
                summary_class="min-h-8 cursor-theme-pointer rounded-md text-sm font-medium focus-visible:outline-2 focus-visible:outline-accent max-lg:min-h-12"
                data={DataAttributes::default().with("data-part", "process-identity")}
            >
                <DescriptionList
                    items={details.reported.into_iter().chain(details.identity).collect::<Vec<_>>()}
                    density={DescriptionListDensity::Compact}
                />
            </DisclosurePanel>
            <CopyButton
                label="Copy diagnostics"
                {on_copy}
            />
        </InfoPopover>
    }
}
