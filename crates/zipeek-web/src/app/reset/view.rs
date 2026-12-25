use super::{reload_at, reset};
use crate::platform::storage::AppStorageError;
use zipeek_ui::attributes::DataAttributes;
use zipeek_ui::button::Button;
use zipeek_ui::layout::DisclosurePanel;
use zipeek_ui::typography::Typography;

use std::{cell::Cell, rc::Rc};
use wasm_bindgen_futures::spawn_local;
use web_sys::Window;
use yew::prelude::*;

#[derive(Clone, PartialEq)]
enum ResetFailure {
    OtherWindows,
    Reset(String),
    Navigation(String),
}

impl From<AppStorageError> for ResetFailure {
    fn from(error: AppStorageError) -> Self {
        match error {
            AppStorageError::OtherWindowsOpen => Self::OtherWindows,
            other => Self::Reset(other.to_string()),
        }
    }
}

impl ResetFailure {
    fn title(&self) -> &'static str {
        match self {
            Self::OtherWindows => "Reset is blocked by another window",
            Self::Reset(_) => "Reset could not finish",
            Self::Navigation(_) => "Could not reload Zipeek",
        }
    }

    fn message(&self) -> &'static str {
        match self {
            Self::OtherWindows => {
                "Close other Zipeek tabs or windows, then retry. No reset was performed."
            }
            Self::Reset(_) => {
                "Some data may already have been cleared. Retry to complete the reset."
            }
            Self::Navigation(_) => {
                "Try again or return to Settings. The requested page could not be loaded."
            }
        }
    }

    fn details(&self) -> Option<&str> {
        match self {
            Self::OtherWindows => None,
            Self::Reset(details) | Self::Navigation(details) => Some(details),
        }
    }
}

#[derive(Properties, PartialEq)]
pub struct Props {
    pub window: Window,
    pub native: bool,
    pub confirmed: bool,
}

#[function_component(ResetRunner)]
pub fn reset_runner(props: &Props) -> Html {
    let error = use_state(|| None::<ResetFailure>);
    let running = use_state(|| false);
    let request = use_state(|| 0u32);
    let pending = use_mut_ref(|| false);
    {
        let window = props.window.clone();
        let native = props.native;
        let confirmed = props.confirmed;
        let error = error.clone();
        let running = running.clone();
        let pending = pending.clone();
        use_effect_with((*request, confirmed, native), move |_| {
            let active = Rc::new(Cell::new(true));
            if confirmed && !*pending.borrow() {
                *pending.borrow_mut() = true;
                running.set(true);
                error.set(None);
                let active_request = active.clone();
                spawn_local(async move {
                    let result = reset(&window, native).await.map_err(ResetFailure::from);
                    if active_request.get() {
                        let result = result.and_then(|()| {
                            reload_at(&window.location(), "#/")
                                .map_err(|error| ResetFailure::Navigation(error.to_string()))
                        });
                        if let Err(message) = result {
                            error.set(Some(message));
                            running.set(false);
                            *pending.borrow_mut() = false;
                        }
                    }
                });
            }
            move || active.set(false)
        });
    }
    let retry = {
        let request = request.clone();
        let pending = pending.clone();
        Callback::from(move |_| {
            if !*pending.borrow() {
                request.set(request.wrapping_add(1));
            }
        })
    };
    let back = {
        let window = props.window.clone();
        let error = error.clone();
        let pending = pending.clone();
        Callback::from(move |_| {
            if *pending.borrow() {
                return;
            }
            if let Err(message) = reload_at(&window.location(), "#/settings?section=reset") {
                error.set(Some(ResetFailure::Navigation(message.to_string())));
            }
        })
    };
    html! {
        <main
            class="mx-auto flex min-h-screen max-w-xl items-center px-5 py-12"
            data-component="reset-runner"
        >
            <section
                class="w-full space-y-4 rounded-2xl border border-line bg-surface p-6 text-ink"
                aria-labelledby="reset-heading"
                aria-busy={running.to_string()}
            >
                <h1
                    id="reset-heading"
                    class="text-2xl font-semibold"
                >{"Reset app"}</h1>
                if *running {
                    <p role="status">{"Clearing your data. Keep this window open."}</p>
                } else if !props.confirmed {
                    <p>{"Reset has not been confirmed. Return to Settings to start over."}</p>
                }
                if let Some(failure) = &*error {
                    <div
                        data-reset-error=""
                        class="space-y-3 rounded-lg border border-line bg-raised p-4"
                    >
                        <div
                            role="alert"
                            class="space-y-2"
                        >
                            <p class={Typography::Heading.class()}>{failure.title()}</p>
                            <p class={Typography::BodyMuted.class()}>{failure.message()}</p>
                        </div>
                        if let Some(details) = failure.details() {
                            <DisclosurePanel
                                class="text-sm text-muted"
                                summary_class="cursor-theme-pointer"
                                summary={html! {{"Technical details"}}}
                            >
                                <pre class="mt-2 max-h-48 overflow-auto whitespace-pre-wrap break-words rounded-lg bg-surface p-3 text-xs">{details}</pre>
                            </DisclosurePanel>
                        }
                    </div>
                }
                if !*running {
                    <div class="flex flex-wrap gap-3">
                        if props.confirmed {
                            <Button
                                on_click={retry}
                                class="rounded-lg bg-accent px-4 py-2 text-on-accent focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-accent"
                                data={DataAttributes::default().with("data-reset-retry", "")}
                            >{"Retry reset"}</Button>
                        }
                        <Button
                            on_click={back}
                            class="rounded-lg border border-line px-4 py-2 focus-visible:outline-2 focus-visible:outline-accent"
                        >{"Return to Settings"}</Button>
                    </div>
                }
            </section>
        </main>
    }
}
