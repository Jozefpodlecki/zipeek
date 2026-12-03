mod state;

use crate::platform::service_hooks::{use_is_desktop, use_native_image};
use crate::shared::notifications::use_notification_bus;
use crate::settings::use_preferences_service;
use state::{Feedback, ImageServerAction, ImageServerState, ImageTask};
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use yew::prelude::*;
use yew_icons::{Icon, IconData};
use zipeek_ui::status::{StatusKind, StatusNotice};

use crate::platform::image_generation;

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
        <div class="mt-4" data-component="image-service-feedback" data-state={if is_error { "error" } else { "success" }}>
            <StatusNotice kind={if is_error { StatusKind::Error } else { StatusKind::Success }} message={text}/>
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
    let generation = use_mut_ref(|| 0u64);

    {
        let generation = generation.clone();
        use_effect_with((), move |_| {
            move || {
                let mut ticket = generation.borrow_mut();
                *ticket = ticket.wrapping_add(1);
            }
        });
    }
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
        let generation = generation.clone();
        Callback::from(move |event: InputEvent| {
            let mut ticket = generation.borrow_mut();
            *ticket = ticket.wrapping_add(1);
            state.dispatch(ImageServerAction::UrlChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let on_save = {
        let notifications = cap_notifications.configuration.clone();
        let preferences = cap_preferences.clone();
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            match preferences.set_image_server_url(&state.url) {
                Ok(()) => {
                    notifications.publish();
                    state.dispatch(ImageServerAction::Saved);
                }
                Err(error) => state.dispatch(ImageServerAction::Failed(error)),
            }
        })
    };
    let on_reset = {
        let notifications = cap_notifications.configuration.clone();
        let preferences = cap_preferences.clone();
        let generation = generation.clone();
        let state = state.clone();
        Callback::from(move |_: MouseEvent| {
            let mut ticket = generation.borrow_mut();
            *ticket = ticket.wrapping_add(1);
            drop(ticket);
            state.dispatch(ImageServerAction::CancelPending);
            match preferences.reset_image_server_url() {
                Ok(()) => {
                    state.dispatch(ImageServerAction::Reset(preferences.image_server_url()));
                    notifications.publish();
                }
                Err(error) => state.dispatch(ImageServerAction::Failed(error)),
            }
        })
    };
    let on_check = {
        let image = image.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |_: MouseEvent| {
            if state.task == ImageTask::Checking {
                return;
            }
            let ticket = {
                let mut current = generation.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            let endpoint = state.url.clone();
            state.dispatch(ImageServerAction::Started(ImageTask::Checking));
            let state = state.clone();
            let generation = generation.clone();
            let image = image.clone();
            spawn_local(async move {
                let result = image_generation::check_health(&image, &endpoint).await;
                if *generation.borrow() == ticket {
                    state.dispatch(ImageServerAction::Healthy(result));
                }
            });
        })
    };
    let on_generate = {
        let image = image.clone();
        let state = state.clone();
        let generation = generation.clone();
        Callback::from(move |_: MouseEvent| {
            if state.task == ImageTask::Generating {
                return;
            }
            let ticket = {
                let mut current = generation.borrow_mut();
                *current = current.wrapping_add(1);
                *current
            };
            let endpoint = state.url.clone();
            state.dispatch(ImageServerAction::Started(ImageTask::Generating));
            let state = state.clone();
            let generation = generation.clone();
            let image = image.clone();
            spawn_local(async move {
                let result = image_generation::generate(
                    &image,
                    &endpoint,
                    "A simple Chinese landscape painting of a mountain and river",
                )
                .await;
                if *generation.borrow() != ticket {
                    if let Ok(url) = result {
                        image_generation::release_preview(&url);
                    }
                    return;
                }
                state.dispatch(ImageServerAction::Generated(result));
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
            <div class="flex items-center gap-3">
                <Icon
                    data={IconData::LUCIDE_IMAGE}
                    width="22px"
                    height="22px"
                />
                <h2 class="text-xl font-semibold">{"Image generation"}</h2>
            </div>
            if is_desktop {
                <div class="mt-5 flex items-center justify-between gap-3 rounded-xl border border-line bg-raised/50 p-4">
                    <div class="min-w-0">
                        <p class="font-medium">{"Zipeek image service"}</p>
                        <p class="mt-1 font-mono text-xs text-muted">{"http://127.0.0.1:1431"}</p>
                    </div>
                    <span class="shrink-0 text-xs text-muted">{"Managed locally"}</span>
                </div>
                <p class="mt-3 text-xs text-muted">{"Real image generation requires SDXL model files and a supported CUDA device. Configure ZIPEEK_IMAGE_MODEL_DIR before starting the service."}</p>
            } else {
                <label class="mt-5 flex flex-col gap-2 text-sm font-medium">
                    {"Image API URL"}
                    <input
                        type="url"
                        data-image-server-url=""
                        value={state.url.clone()}
                        oninput={on_url_change}
                        placeholder={image_generation::DEFAULT_URL}
                        class="min-h-11 w-full rounded-lg border border-line bg-raised px-3 text-ink focus-visible:outline-2 focus-visible:outline-accent"
                    />
                </label>
            }
            <div class="mt-5 flex flex-wrap items-center gap-2">
                if !is_desktop {
                    <button
                        type="button"
                        data-action="save"
                        onclick={on_save}
                        class={button_class}
                    >
                        {"Save"}
                    </button>
                    <button
                        type="button"
                        data-action="reset"
                        onclick={on_reset}
                        class={button_class}
                    >
                        {"Reset"}
                    </button>
                }
                <button
                    type="button"
                    onclick={on_check}
                    disabled={state.task == ImageTask::Checking}
                    class={button_class}
                    aria-label="Check image service health"
                    data-action="check-image-service"
                >
                    <Icon
                        data={IconData::LUCIDE_REFRESH_CW}
                        width="16px"
                        height="16px"
                        class={if state.task == ImageTask::Checking { "animate-spin motion-reduce:animate-none" } else { "" }}
                    />
                    {if state.task == ImageTask::Checking { "Checking" } else { "Check health" }}
                </button>
                <button
                    type="button"
                    onclick={on_generate}
                    disabled={state.task == ImageTask::Generating}
                    class={button_class}
                    aria-label="Generate a test image"
                    data-action="generate-test-image"
                >
                    <Icon
                        data={if state.task == ImageTask::Generating { IconData::LUCIDE_REFRESH_CW } else { IconData::LUCIDE_WAND_2 }}
                        width="16px"
                        height="16px"
                        class={if state.task == ImageTask::Generating { "animate-spin motion-reduce:animate-none" } else { "" }}
                    />
                    {if state.task == ImageTask::Generating { "Generating" } else { "Test generation" }}
                </button>
            </div>
            if let Some(status) = &state.feedback {
                <ImageServiceFeedback feedback={status.clone()} />
            }
            if let Some(url) = &state.preview {
                <div class="mt-5 space-y-2">
                    <p class="text-xs font-medium text-muted">{"Generated preview"}</p>
                    <img
                        src={url.clone()}
                        alt="Test image generated by the configured image service"
                        class="max-h-72 w-full rounded-xl border border-line bg-raised object-contain"
                    />
                </div>
            }
        </section>
    }
}
