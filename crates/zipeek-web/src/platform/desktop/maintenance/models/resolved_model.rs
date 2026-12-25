use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::IconData;
use zipeek_services::maintenance::*;
use zipeek_services::process::ServiceStatus;
use zipeek_ui::button::*;
use zipeek_ui::typography::Typography;

use crate::platform::browser::use_clipboard;
use crate::platform::service_hooks::use_native_maintenance;
use zipeek_plugin_web::contexts::notifications::use_notification_service;

pub(super) fn model_filename(path: &str) -> &str {
    path.rsplit(|character| character == '/' || character == '\\')
        .find(|part| !part.is_empty())
        .unwrap_or(path)
}

fn source_label(origin: ModelOrigin) -> &'static str {
    match origin {
        ModelOrigin::Managed => "Managed",
        ModelOrigin::External => "External",
        ModelOrigin::EnvironmentVariable => "Environment",
        ModelOrigin::DefaultDirectory => "Default directory",
    }
}

#[derive(Properties, PartialEq)]
pub struct ResolvedModelProps {
    pub resolution: AiModelResolution,
    pub status: Option<ServiceStatus>,
}

#[function_component(ResolvedModel)]
pub fn resolved_model(props: &ResolvedModelProps) -> Html {
    let native = use_native_maintenance();
    let clipboard_handle = use_clipboard();
    let notifications = use_notification_service();
    let reveal = {
        let notifications = notifications.clone();
        Callback::from(move |_: MouseEvent| {
            let native = native.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                if let Err(error) = native.reveal_ai_model().await {
                    notifications.error(error.to_string());
                }
            });
        })
    };
    let selection = match &props.resolution {
        AiModelResolution::Detected { path, origin } => {
            let copy = {
                let clipboard = clipboard_handle.clone();
                let path = path.clone();
                Callback::from(move |_: MouseEvent| {
                    let clipboard = clipboard.clone();
                    let path = path.clone();
                    let notifications = notifications.clone();
                    spawn_local(async move {
                        match clipboard.write_nonempty_text(&path).await {
                            Ok(()) => notifications.success("Model path copied"),
                            Err(_) => notifications.error("Could not copy model path"),
                        }
                    });
                })
            };
            html! {
                <div class="flex items-center gap-2">
                    <div
                        class="min-w-0 flex-1"
                        title={path.clone()}
                    >
                        <p class="break-all text-sm font-medium">{model_filename(path)}</p>
                        <p class={Typography::Caption.class()}>{source_label(*origin)}</p>
                    </div>
                    <IconButton
                        on_click={reveal}
                        variant={ButtonVariant::CompactIconOutline}
                        title="Show model in folder"
                        label="Show model in folder"
                        icon={IconData::LUCIDE_FOLDER_OPEN}
                        width="16px"
                        height="16px"
                    />
                    <IconButton
                        on_click={copy}
                        variant={ButtonVariant::CompactIconOutline}
                        title="Copy model path"
                        label="Copy model path"
                        icon={IconData::LUCIDE_COPY}
                        width="16px"
                        height="16px"
                    />
                </div>
            }
        }
        AiModelResolution::Missing => html! {
            <p class={Typography::Caption.class()}>{"No GGUF model configured"}</p>
        },
        AiModelResolution::Invalid { message } => html! {
            <p
                class="break-words text-xs text-muted"
                role="alert"
            >{message}</p>
        },
    };
    let active = props
        .status
        .as_ref()
        .filter(|status| status.running || status.healthy);
    let selected_path = match &props.resolution {
        AiModelResolution::Detected { path, .. } => Some(path.as_str()),
        _ => None,
    };
    let running_path = active.and_then(|status| status.model_path.as_deref());
    let different = running_path.is_some() && running_path != selected_path;
    let restart_required =
        different && selected_path.is_some() && active.is_some_and(|status| status.owned);
    html! {
        <div
            class="space-y-2 rounded-lg border border-line bg-raised/50 p-3 text-sm"
            data-ai-resolved-model=""
        >
            {selection}
            if different {
                if let Some(path) = running_path {
                    <div
                        class="border-t border-line pt-2"
                        data-ai-model-pending=""
                    >
                        <p
                            class="break-all text-xs text-muted"
                            title={path.to_owned()}
                        >{format!("Current process: {}", model_filename(path))}</p>
                        if restart_required {
                            <p class="text-xs text-muted">{"Stop and start to apply the selected model."}</p>
                        }
                    </div>
                }
            } else if active.is_some() && running_path.is_none() {
                <p class={Typography::Caption.class()}>{"Current process model not reported"}</p>
            }
        </div>
    }
}
