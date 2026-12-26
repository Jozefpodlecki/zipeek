use zipeek_ui::input::*;
use zipeek_ui::typography::Typography;
mod state;

use super::native_services::NativeServicePanel;
use crate::platform::service_hooks::*;
use crate::settings::use_preferences_service;
use crate::shared::request_lifecycle::use_request_scope;
use state::{Feedback, ImageServerAction, ImageServerState, ImageTask};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_plugin_web::contexts::notifications::use_notification_bus;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::*;
use zipeek_ui::feedback::*;
use zipeek_ui::layout::DisclosurePanel;

use zipeek_services::image_generation;

#[derive(Properties, PartialEq)]
struct ImageServiceFeedbackProps {
    feedback: Feedback,
}

#[function_component(ImageServiceFeedback)]
fn image_service_feedback(props: &ImageServiceFeedbackProps) -> Html {
    let is_error = matches!(&props.feedback, Feedback::Failure(_));
    let text = match &props.feedback {
        Feedback::Healthy(message) | Feedback::Failure(message) => message.clone(),
        Feedback::Saved => "Endpoint saved".to_owned(),
        Feedback::Reset => "Default endpoint restored".to_owned(),
    };
    html! {
        <div
            class="mt-4"
            data-component="image-service-feedback"
            data-state={if is_error { "error" } else { "success" }}
        >
            <StatusNotice
                kind={if is_error { StatusKind::Error } else { StatusKind::Success }}
                message={text}
            />
        </div>
    }
}

#[function_component(ImageServerSettings)]
pub fn image_server_settings() -> Html {
    let cap_is_desktop = use_is_desktop();
    let cap_native_image = use_native_image();
    let cap_notifications = use_notification_bus();
    let cap_preferences = use_preferences_service();
    let is_desktop = cap_is_desktop;
    let image = cap_native_image.clone();
    let preferences = cap_preferences.clone();
    let state = use_reducer(|| ImageServerState::new(preferences.image_server_url()));
    let request_scope = use_request_scope();
    let service = use_image_service();
    let dirty = !is_desktop && state.url != state.saved_url;
    let busy = state.task != ImageTask::Idle;

    use_effect_with(state.preview.clone(), |current| {
        let previous = current.clone();
        move || {
            if let Some(url) = previous {
                image_generation::release_preview(&url);
            }
        }
    });

    let on_url_change = {
        let state = state.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |event: InputEvent| {
            request_scope.invalidate();
            state.dispatch(ImageServerAction::UrlChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let on_commit = {
        let notifications = cap_notifications.configuration.clone();
        let preferences = cap_preferences.clone();
        let state = state.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |event: FocusEvent| {
            let notifications = notifications.clone();
            let preferences = preferences.clone();
            let request_scope = request_scope.clone();
            let state = state.clone();
            spawn_local(async move {
                let value = event.target_unchecked_into::<HtmlInputElement>().value();
                if value == state.saved_url && value == state.url {
                    return;
                }
                request_scope.invalidate();
                match preferences.set_image_server_url(&value).await {
                    Ok(()) => {
                        state.dispatch(ImageServerAction::Saved(preferences.image_server_url()));
                        notifications.publish();
                    }
                    Err(error) => state.dispatch(ImageServerAction::Failed(error)),
                }
            });
        })
    };
    let on_reset = {
        let notifications = cap_notifications.configuration.clone();
        let preferences = cap_preferences.clone();
        let request_scope = request_scope.clone();
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            let notifications = notifications.clone();
            let preferences = preferences.clone();
            let request_scope = request_scope.clone();
            let state = state.clone();
            spawn_local(async move {
                request_scope.invalidate();
                state.dispatch(ImageServerAction::CancelPending);
                match preferences.reset_image_server_url().await {
                    Ok(()) => {
                        state.dispatch(ImageServerAction::Reset(preferences.image_server_url()));
                        notifications.publish();
                    }
                    Err(error) => state.dispatch(ImageServerAction::Failed(error)),
                }
            });
        })
    };
    let on_check = {
        let image = image.clone();
        let state = state.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            let image = image.clone();
            let request_scope = request_scope.clone();
            let state = state.clone();
            spawn_local(async move {
                if dirty {
                    return;
                }
                let Some(ticket) = request_scope.try_begin() else {
                    return;
                };
                let endpoint = if is_desktop {
                    image_generation::DEFAULT_URL.to_owned()
                } else {
                    state.saved_url.clone()
                };
                state.dispatch(ImageServerAction::Started(ImageTask::Checking));
                let state = state.clone();
                let image = image.clone();
                spawn_local(async move {
                    let result = image_generation::check_health(&image, &endpoint).await;
                    if ticket.complete() {
                        state.dispatch(ImageServerAction::Healthy(result));
                    }
                });
            });
        })
    };
    let on_generate = {
        let image = image.clone();
        let state = state.clone();
        let request_scope = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            let image = image.clone();
            let request_scope = request_scope.clone();
            let state = state.clone();
            spawn_local(async move {
                if dirty {
                    return;
                }
                let Some(ticket) = request_scope.try_begin() else {
                    return;
                };
                let endpoint = if is_desktop {
                    image_generation::DEFAULT_URL.to_owned()
                } else {
                    state.saved_url.clone()
                };
                state.dispatch(ImageServerAction::Started(ImageTask::Generating));
                let state = state.clone();
                let image = image.clone();
                spawn_local(async move {
                    let result = image_generation::generate(
                        &image,
                        &endpoint,
                        "A simple Chinese landscape painting of a mountain and river",
                    )
                    .await;
                    if !ticket.complete() {
                        if let Ok(url) = result {
                            image_generation::release_preview(&url);
                        }
                        return;
                    }
                    state.dispatch(ImageServerAction::Generated(
                        result.map_err(|error| error.to_string()),
                    ));
                });
            });
        })
    };

    let button_class = "inline-flex min-h-10 items-center justify-center gap-2 rounded-lg border border-line px-4 text-sm font-medium hover:bg-raised disabled:opacity-50";
    html! {
        <section
            data-settings-image-server=""
            data-component="image-server-settings"
            data-state={match state.task { ImageTask::Idle => "idle", ImageTask::Checking => "checking", ImageTask::Generating => "generating" }}
            class="w-full rounded-2xl border border-line bg-surface p-5 shadow-sm sm:p-7"
        >
            <h2 class={Typography::Subheading.class()}>{"Image generation"}</h2>
            if is_desktop {
                <div class="mt-3 space-y-2">
                    <NativeServicePanel
                        service={service}
                        compact={true}
                    />
                    <DisclosurePanel
                        class="text-xs"
                        summary_class="cursor-theme-pointer text-muted hover:text-ink"
                        summary={html! {{"Hardware requirements"}}}
                    >
                        <p class={Typography::Caption.class()}>{"SDXL model files and a supported CUDA device are required. Configure the local model in Settings."}</p>
                    </DisclosurePanel>
                </div>
            } else {
                <label class="mt-5 flex flex-col gap-2 text-sm font-medium">
                    {"Image API URL"}
                    <TextField
                        value={state.url.clone()}
                        on_input={on_url_change}
                        on_blur={on_commit}
                        placeholder={image_generation::DEFAULT_URL}
                        class="min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-ink focus-visible:outline-2 focus-visible:outline-accent"
                        data={DataAttributes::default().with("data-image-server-url", "")}
                        kind={TextFieldKind::Url}
                    />
                </label>
            }
            <div class="mt-5 flex flex-wrap items-center gap-2">
                if !is_desktop {
                    <IconButton
                        variant={ButtonVariant::RaisedIcon}
                        on_click={on_reset}
                        title="Restore default endpoint"
                        label="Restore default endpoint"
                        icon={IconData::LUCIDE_REFRESH_CW}
                        data={DataAttributes::default().with("data-action", "reset")}
                    />
                }
                <Button
                    on_click={on_check}
                    disabled={busy || dirty}
                    class={button_class}
                    label="Check image service health"
                    data={DataAttributes::default().with("data-action", "check-image-service")}
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="16px"
                        height="16px"
                        class={if state.task == ImageTask::Checking { "animate-spin motion-reduce:animate-none" } else { "" }}
                    />
                    {if state.task == ImageTask::Checking { "Checking" } else { "Check capability" }}
                </Button>
                <Button
                    on_click={on_generate}
                    disabled={busy || dirty}
                    class={button_class}
                    label="Generate a test image"
                    data={DataAttributes::default().with("data-action", "generate-test-image")}
                >
                    <Icon
                        data={if state.task == ImageTask::Generating { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_WAND_2 }}
                        width="16px"
                        height="16px"
                        class={if state.task == ImageTask::Generating { "animate-spin motion-reduce:animate-none" } else { "" }}
                    />
                    {if state.task == ImageTask::Generating { "Generating" } else { "Test generation" }}
                </Button>
            </div>
            if let Some(status) = &state.feedback {
                <ImageServiceFeedback feedback={status.clone()} />
            }
            if let Some(url) = &state.preview {
                <div class="mt-5 space-y-2">
                    <img
                        crossorigin="anonymous"
                        src={url.clone()}
                        alt="Test image generated by the configured image service"
                        class="max-h-72 w-full rounded-xl border border-line bg-raised object-contain"
                    />
                </div>
            }
        </section>
    }
}
