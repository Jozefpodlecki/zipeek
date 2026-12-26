use crate::platform::ai::use_ai_runtime;
use crate::platform::service_hooks::use_native_ai;
use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::ai_configuration::ExternalAiEndpoint;
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_services::ai::AiHealthReport;
use zipeek_ui::button::*;
use zipeek_ui::input::*;
use zipeek_ui::layout::PanelStyle;
use zipeek_ui::overlay::InfoPopover;
use zipeek_ui::typography::Typography;

#[derive(Clone, PartialEq, Eq)]
enum HealthState {
    Idle,
    Checking,
    Report(AiHealthReport),
    Failed(String),
}

impl HealthState {
    fn label(&self) -> &str {
        match self {
            Self::Idle => "Not checked",
            Self::Checking => "Checking API...",
            Self::Report(report) => match report {
                AiHealthReport::Reachable { .. } => "Reachable",
                AiHealthReport::NoModels => "Reachable, no models available",
                AiHealthReport::Unreachable { .. } => "Unreachable",
                AiHealthReport::Timeout => "Timed out",
                AiHealthReport::AuthenticationRequired => "Authentication required",
                AiHealthReport::Incompatible { .. } => "Incompatible response",
                AiHealthReport::Rejected { .. } => "Request rejected",
                AiHealthReport::InvalidConfiguration { .. } => "Invalid configuration",
            },
            Self::Failed(_) => "Check failed",
        }
    }
    fn message(&self) -> Option<&str> {
        match self {
            Self::Report(
                AiHealthReport::Unreachable { message }
                | AiHealthReport::Incompatible { message }
                | AiHealthReport::Rejected { message }
                | AiHealthReport::InvalidConfiguration { message },
            )
            | Self::Failed(message) => Some(message),
            _ => None,
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct ExternalAiServicePanelProps {
    pub active: bool,
}

#[function_component(ExternalAiServicePanel)]
pub fn external_ai_service_panel(props: &ExternalAiServicePanelProps) -> Html {
    let cap_ai = use_ai_runtime();
    let cap_native_ai = use_native_ai();
    let cap_notifications = use_notification_bus();
    let initial = cap_ai.external_configuration().url;
    let initial_saved = initial.clone();
    let saved = use_state(move || initial_saved);
    let draft = use_state(move || initial);
    let state = use_state(|| HealthState::Idle);
    let error = use_state(|| None::<String>);
    let request_scope = use_request_scope();
    let parsed = ExternalAiEndpoint::parse(&draft);
    let dirty = draft.as_str() != saved.as_str();
    let checking = *state == HealthState::Checking;
    let on_input = {
        let draft = draft.clone();
        let error = error.clone();
        let state = state.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |event: InputEvent| {
            request_scope.invalidate();
            draft.set(event.target_unchecked_into::<HtmlInputElement>().value());
            error.set(None);
            state.set(HealthState::Idle);
        })
    };
    let on_commit = {
        let draft = draft.clone();
        let saved = saved.clone();
        let error = error.clone();
        let state = state.clone();
        let ai = cap_ai.clone();
        let notifications = cap_notifications.configuration.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |event: FocusEvent| {
            let value = event.target_unchecked_into::<HtmlInputElement>().value();
            let Ok(endpoint) = ExternalAiEndpoint::parse(&value) else {
                return;
            };
            if endpoint.as_str() == saved.as_str() && value == saved.as_str() {
                return;
            }
            request_scope.invalidate();
            let ai = ai.clone();
            let state = state.clone();
            let notifications = notifications.clone();
            let saved = saved.clone();
            let draft = draft.clone();
            let error = error.clone();
            spawn_local(async move {
                match ai.save_external_endpoint(&endpoint).await {
                    Ok(()) => {
                        let value = endpoint.as_str().to_owned();
                        saved.set(value.clone());
                        draft.set(value);
                        state.set(HealthState::Idle);
                        error.set(None);
                        notifications.publish();
                    }
                    Err(failure) => error.set(Some(failure)),
                }
            });
        })
    };
    let on_probe = {
        let saved = saved.clone();
        let state = state.clone();
        let ai = cap_ai.clone();
        let native_ai = cap_native_ai.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            let endpoint = match ExternalAiEndpoint::parse(&saved) {
                Ok(endpoint) => endpoint,
                Err(failure) => {
                    state.set(HealthState::Failed(failure.to_string()));
                    return;
                }
            };
            let Some(ticket) = request_scope.try_begin() else {
                return;
            };
            let key = ai.key_for_endpoint(endpoint.as_str());
            let service = native_ai.clone();
            let state = state.clone();
            state.set(HealthState::Checking);
            spawn_local(async move {
                let report = service.probe(endpoint.as_str(), &key).await;
                if !ticket.complete() {
                    return;
                }
                state.set(match report {
                    Ok(report) => HealthState::Report(report),
                    Err(error) => HealthState::Failed(error.to_string()),
                });
            });
        })
    };
    if !props.active {
        return Html::default();
    }
    html! {
        <section
            class={PanelStyle::Surface.class()}
            data-external-service="lmstudio"
        >
            <div class="flex flex-wrap items-center gap-3">
                <span class="grid size-10 shrink-0 place-items-center rounded-lg border border-line bg-raised text-accent">
                    <Icon
                        data={IconData::LUCIDE_SERVER}
                        width="20px"
                        height="20px"
                    />
                </span>
                <div class="min-w-0 flex-1">
                    <h3 class={Typography::SmallHeading.class()}>
                        {"OpenAI-compatible server"}
                    </h3>
                    <p
                        role="status"
                        class={Typography::Caption.class()}
                    >
                        {state.label()}
                    </p>
                </div>
                <InfoPopover
                    title="External server connection"
                    label="Information about external server"
                >
                    <p class={Typography::BodyMuted.class()}>
                        {"Loopback ports are configurable; LM Studio defaults to 1234. Changing the endpoint clears its model and session key. Configure authentication in Language AI."}
                    </p>
                    <p class={Typography::Caption.class()}>
                        {"This endpoint is not managed by Zipeek. Health checks do not start or stop its process."}
                    </p>
                </InfoPopover>
                <IconButton
                    icon={IconData::LUCIDE_REFRESH_CW}
                    label="Check external server health"
                    title="Check external server health"
                    on_click={on_probe}
                    disabled={checking || dirty || parsed.is_err()}
                    variant={ButtonVariant::RaisedIcon}
                    class="max-lg:size-12"
                    icon_class={if checking { "animate-spin motion-reduce:animate-none" } else { "" }}
                />
            </div>
            <div class="flex flex-wrap items-end gap-2 border-t border-line pt-3">
                <label class="min-w-0 flex-1 space-y-1 text-xs font-medium">
                    <span>
                        {"Connection endpoint"}
                    </span>
                    <TextField
                        value={(*draft).clone()}
                        on_input={on_input}
                        on_blur={on_commit}
                        invalid={parsed.is_err().to_string()}
                        class="min-h-9 w-full rounded-lg border border-line bg-raised px-3 text-sm focus-visible:outline-2 focus-visible:outline-accent max-lg:min-h-12"
                        placeholder="http://127.0.0.1:1234/v1/"
                        kind={TextFieldKind::Url}
                    />
                </label>
            </div>
            if let Err(failure) = &parsed {
                <p
                    role="alert"
                    class={Typography::Caption.class()}
                >
                    {failure.to_string()}
                </p>
            }
            if let Some(message) = error.as_ref() {
                <p
                    role="alert"
                    class={Typography::Caption.class()}
                >
                    {message}
                </p>
            }
            if let Some(message) = state.message() {
                <p class="break-words text-xs text-muted">
                    {message}
                </p>
            }
            if let HealthState::Report(AiHealthReport::Reachable { models }) = &*state {
                <div class="space-y-1 rounded-lg border border-line bg-raised p-3 text-xs">
                    <p class="font-medium">
                        {format!("Available models ({})", models.len())}
                    </p>
                    <ul class="max-h-32 space-y-1 overflow-y-auto text-muted">
                        {for models.iter().map(|model| html! { <li class="break-all">{model}</li> })}
                    </ul>
                </div>
            }
        </section>
    }
}
