use super::cache_entries::CacheEntries;
use crate::platform::{
    service_hooks::{use_is_desktop, use_native_maintenance},
    service_management::*,
};
use crate::shared::ui::ConfirmationIntent;
use crate::shared::{request_lifecycle::use_request_scope, ui::ConfirmationDialog};
use wasm_bindgen_futures::spawn_local;
use yew::functional::{use_effect_with, use_state};
use yew::{AttrValue, Callback, Html, function_component, html};
use yew_icons::{Icon, IconData};
use zipeek_browser::local_speech::{self, CacheAction, CacheFailure, CacheStatus};
use zipeek_plugin_web::contexts::notifications::use_notification_service;
use zipeek_plugin_web::contexts::speech::use_speech_service;
use zipeek_services::process::ServicePhase;
use zipeek_ui::{
    attributes::DataAttributes, button::*, feedback::LoadingState, typography::Typography,
};

#[derive(Clone, PartialEq, Eq)]
enum CacheView {
    Unchecked,
    Working(CacheAction),
    Ready(CacheStatus),
    Failed(CacheFailure),
}

fn mib(bytes: u64) -> String {
    format!("{:.2} MiB", bytes as f64 / 1_048_576.0)
}

fn failure_message(failure: CacheFailure) -> &'static str {
    match failure {
        CacheFailure::Disabled => "Local speech is unavailable in this environment.",
        CacheFailure::Unavailable => {
            "Speech service is unavailable. Check the service and refresh."
        }
        CacheFailure::Busy => "Speech generation or cache maintenance is in progress.",
        CacheFailure::Unsupported => "Speech service update required.",
        CacheFailure::Failed => "Cache operation failed. Refresh to check the current cache.",
    }
}

#[function_component(SpeechCache)]
pub fn speech_cache() -> Html {
    let speech = use_speech_service();
    let allowed = local_speech::allowed();
    let service = use_speech_cache_status();
    let requests = use_request_scope();
    let notifications = use_notification_service();
    let desktop = use_is_desktop();
    let native = use_native_maintenance();
    let reveal = {
        let notifications = notifications.clone();
        Callback::from(move |_| {
            let native = native.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                if let Err(error) = native.reveal_speech_cache().await {
                    notifications.error(error.to_string());
                }
            });
        })
    };
    let view = use_state(|| CacheView::Unchecked);
    let confirm = use_state(|| false);
    let run = {
        let view = view.clone();
        let notifications = notifications.clone();
        Callback::from(move |action: CacheAction| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            view.set(CacheView::Working(action));
            let speech = speech.clone();
            let view = view.clone();
            let notifications = notifications.clone();
            spawn_local(async move {
                let result = speech.maintain_tts_cache(action).await;
                if ticket.complete() {
                    view.set(match result {
                        Ok(status) => {
                            match action {
                                CacheAction::Status | CacheAction::RetryPersistence => {}
                                CacheAction::ClearMemory => {
                                    notifications.success("Memory cache cleared")
                                }
                                CacheAction::ClearAll => {
                                    notifications.success("Generated audio cleared")
                                }
                            };
                            CacheView::Ready(status)
                        }
                        Err(error) => CacheView::Failed(error),
                    });
                }
            });
        })
    };
    {
        let run = run.clone();
        let confirm = confirm.clone();
        use_effect_with(service.availability.clone(), move |availability| {
            if *availability == ServiceAvailability::Available {
                run.emit(CacheAction::Status);
            } else {
                confirm.set(false);
                if let ServiceAvailability::Failed(detail) = availability {
                    web_sys::console::warn_1(&wasm_bindgen::JsValue::from_str(detail));
                }
            }
        });
    }
    let busy = matches!(&*view, CacheView::Working(_));
    let checking = matches!(
        service.availability,
        ServiceAvailability::NotChecked | ServiceAvailability::Checking
    );
    let available =
        allowed && service.availability == ServiceAvailability::Available && !service.busy;
    let refresh = {
        let refresh = service.refresh.clone();
        let run = run.clone();
        Callback::from(move |_| {
            if available {
                run.emit(CacheAction::Status);
            } else {
                refresh.emit(());
            }
        })
    };
    let retry = {
        let run = run.clone();
        Callback::from(move |_| run.emit(CacheAction::RetryPersistence))
    };
    let clear_memory = {
        let run = run.clone();
        Callback::from(move |_| run.emit(CacheAction::ClearMemory))
    };
    let open = {
        let confirm = confirm.clone();
        Callback::from(move |_| confirm.set(true))
    };
    let cancel = {
        let confirm = confirm.clone();
        Callback::from(move |()| confirm.set(false))
    };
    let clear_all = {
        let confirm = confirm.clone();
        Callback::from(move |()| {
            confirm.set(false);
            if available {
                run.emit(CacheAction::ClearAll);
            }
        })
    };
    html! {
        <div
            class="space-y-3"
            data-speech-cache=""
        >
            <div class="flex items-center justify-between gap-2">
                <h3 class={Typography::Heading.class()}>
                    {"Generated audio"}
                </h3>
                <IconButton
                    variant={ButtonVariant::CompactIconOutline}
                    label="Refresh cache"
                    title="Refresh cache"
                    icon={IconData::LUCIDE_REFRESH_CW}
                    width="18px"
                    height="18px"
                    disabled={!allowed || busy || checking || service.busy}
                    on_click={refresh}
                    data={DataAttributes::default().with("data-speech-cache-refresh", "")}
                />
            </div>
            <div
                aria-live="polite"
                class="text-sm"
            >
                if !allowed {
                    <p
                        class="text-muted"
                        role="status"
                        data-speech-cache-disabled=""
                    >
                        {failure_message(CacheFailure::Disabled)}
                    </p>
                } else if service.operation == Some(ServiceOperation::Starting) || service.status.as_ref().is_some_and(|status| status.phase == ServicePhase::Starting) {
                    <LoadingState
                        label="Starting speech service"
                        inline={true}
                    />
                } else if service.operation == Some(ServiceOperation::Stopping) || service.status.as_ref().is_some_and(|status| status.phase == ServicePhase::Stopping) {
                    <LoadingState
                        label="Stopping speech service"
                        inline={true}
                    />
                } else if checking {
                    <LoadingState
                        label="Checking speech service"
                        inline={true}
                    />
                } else if !available {
                    <div
                        class="flex flex-col items-center gap-2 py-6 text-center"
                        role="status"
                        data-speech-cache-offline=""
                    >
                        <Icon
                            data={IconData::LUCIDE_SERVER_OFF}
                            width="28px"
                            height="28px"
                            class="text-muted"
                        />
                        <p class="font-semibold">
                            {if service.status.as_ref().is_some_and(|status| status.phase == ServicePhase::Stopped) {"Speech service is not running"} else if matches!(&service.availability, ServiceAvailability::Failed(_)) {"Unable to check speech service"} else {"Speech service is unavailable"}}
                        </p>
                        <p class="text-muted">
                            {if service.supports_start_stop() {"Check the speech service in Settings → Services."} else {"Start the local speech service and refresh."}}
                        </p>
                    </div>
                } else {
                    {match &*view {
                        CacheView::Unchecked => html! {
                            <LoadingState
                                label="Checking cache"
                                inline={true}
                            />
                        },
                        CacheView::Working(action) => html! {
                            <LoadingState
                                label={match action { CacheAction::Status => "Checking cache", CacheAction::RetryPersistence => "Retrying disk writes", _ => "Clearing cache" }}
                                inline={true}
                            />
                        },
                        CacheView::Failed(failure) => html! {
                            <p
                                role="status"
                                data-speech-cache-failure=""
                            >
                                {failure_message(*failure)}
                            </p>
                        },
                        CacheView::Ready(status) => html! {
                            <div
                                class="space-y-2 rounded-lg border border-line p-3"
                                data-speech-cache-ready=""
                            >
                                <div class="flex flex-wrap items-center gap-2">
                                    <Icon
                                        data={IconData::LUCIDE_CPU}
                                        width="18px"
                                        height="18px"
                                        class="text-muted"
                                    />
                                    <span class="flex-1 font-medium">
                                        {"Memory"}
                                    </span>
                                    <span class="text-muted">
                                        {format!("{} entries · {}", status.memory_entries, mib(status.memory_bytes))}
                                    </span>
                                    <IconButton
                                        variant={ButtonVariant::CompactIconOutline}
                                        label="Clear memory cache"
                                        title="Clear memory cache"
                                        icon={IconData::LUCIDE_ERASER}
                                        width="18px"
                                        height="18px"
                                        disabled={status.memory_entries == 0}
                                        on_click={clear_memory}
                                        data={DataAttributes::default().with("data-speech-cache-clear-memory", "")}
                                    />
                                </div>
                                <div class="border-t border-line pt-2">
                                    if let Some(disk) = &status.disk {
                                        <div class="flex flex-wrap items-center gap-2">
                                            <Icon
                                                data={IconData::LUCIDE_HARD_DRIVE}
                                                width="18px"
                                                height="18px"
                                                class="text-muted"
                                            />
                                            <span class="flex-1 font-medium">
                                                {"Disk"}
                                            </span>
                                            <span class="text-muted">
                                                {format!("{} recordings · {} / {}", disk.entries, mib(disk.bytes), mib(disk.max_bytes))}
                                            </span>
                                            if desktop {
                                                <IconButton
                                                    variant={ButtonVariant::CompactIconOutline}
                                                    label="Open cache folder"
                                                    title="Open cache folder"
                                                    icon={IconData::LUCIDE_FOLDER_OPEN}
                                                    width="18px"
                                                    height="18px"
                                                    on_click={reveal.clone()}
                                                    data={DataAttributes::default().with("data-speech-cache-open-folder", "")}
                                                />
                                            }
                                            <IconButton
                                                variant={ButtonVariant::CompactIconOutline}
                                                label="Clear all generated audio"
                                                title="Clear all generated audio"
                                                icon={IconData::LUCIDE_TRASH_2}
                                                width="18px"
                                                height="18px"
                                                on_click={open}
                                                data={DataAttributes::default().with("data-speech-cache-clear-all", "")}
                                            />
                                        </div>
                                    } else { <p class="text-muted">{"Disk cache unavailable."}</p> }
                                    if let Some(issue) = &status.disk_issue { <p role="status" class="break-words text-sm text-muted">{issue}</p> }
                                </div>
                                <CacheEntries
                                    entries={status.recent.clone()}
                                    recovery_entries={status.disk.as_ref().map_or(0, |disk| disk.recovery_entries)}
                                    on_retry={retry.clone()}
                                />
                            </div>
                        },
                    }}
                }
            </div>
            if *confirm && available {
                <ConfirmationDialog
                    intent={ConfirmationIntent::Destructive}
                    title="Clear generated audio?"
                    description="Delete generated cache recordings and clear memory? Future requests regenerate audio. Recorded assets, models and microphone recordings are kept. This cannot be undone."
                    confirm_label="Clear all"
                    on_cancel={cancel}
                    on_confirm={clear_all}
                    busy={busy}
                    confirm_test_id={Some(AttrValue::from("speech-cache-clear-all"))}
                />
            }
        </div>
    }
}
