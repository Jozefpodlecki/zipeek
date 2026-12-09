use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_browser::clipboard::copy_hanzi;
use zipeek_services::maintenance::AiModelResolution;
use zipeek_services::process::ServiceStatus;

use crate::platform::browser::use_browser_navigator;
use crate::platform::service_hooks::use_native_maintenance;
use crate::shared::notifications::use_notification_service;

use super::super::BUTTON;

#[derive(Properties, PartialEq)]
pub struct ResolvedModelProps {
    pub resolution: AiModelResolution,
    pub status: Option<ServiceStatus>,
}

#[function_component(ResolvedModel)]
pub fn resolved_model(props: &ResolvedModelProps) -> Html {
    let native = use_native_maintenance();
    let navigator = use_browser_navigator();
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
                let clipboard = navigator.clipboard();
                let path = path.clone();
                Callback::from(move |_: MouseEvent| {
                    let clipboard = clipboard.clone();
                    let path = path.clone();
                    let notifications = notifications.clone();
                    spawn_local(async move {
                        match copy_hanzi(&clipboard, &path).await {
                            Ok(()) => notifications.success("Model path copied"),
                            Err(_) => notifications.error("Could not copy model path"),
                        }
                    });
                })
            };
            html! {
                <>
                    <p class="text-xs text-muted">{origin.label()}</p>
                    <p class="break-all text-xs">{path}</p>
                    <div class="mt-2 flex justify-end gap-1">
                        <button type="button" onclick={reveal} class={BUTTON}
                            title="Show model in folder" aria-label="Show model in folder">
                            <Icon data={IconData::LUCIDE_FOLDER_OPEN} width="16px" height="16px" />
                        </button>
                        <button type="button" onclick={copy} class={BUTTON}
                            title="Copy model path" aria-label="Copy model path">
                            <Icon data={IconData::LUCIDE_COPY} width="16px" height="16px" />
                        </button>
                    </div>
                </>
            }
        }
        AiModelResolution::Missing => html! {
            <p class="text-xs text-muted">{"No GGUF model configured"}</p>
        },
        AiModelResolution::Invalid { message } => html! {
            <p class="break-words text-xs text-muted" role="alert">{message}</p>
        },
    };
    let running = match props.status.as_ref() {
        Some(status) if status.healthy || status.running => status
            .model_path
            .as_deref()
            .unwrap_or("Running process has not reported its model path"),
        Some(_) => "Service is stopped",
        None => "Service status unavailable",
    };
    let running_class = if props
        .status
        .as_ref()
        .is_some_and(|status| status.healthy || status.running)
    {
        "break-all text-xs text-muted"
    } else {
        "text-xs text-muted"
    };
    html! {
        <div class="rounded-lg border border-line bg-canvas p-3 text-sm" data-ai-resolved-model="">
            <p class="font-medium">{"Selected for next start"}</p>
            {selection}
            <div class="mt-2 border-t border-line pt-2">
                <p class="text-xs font-medium">{"Running model"}</p>
                <p class={running_class}>{running}</p>
            </div>
        </div>
    }
}
