use std::rc::Rc;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;
use zipeek_ui::{attributes::DataAttributes, button::*, config::Switch};

use crate::{
    platform::service_hooks::use_native_process, shared::request_lifecycle::use_request_scope,
};

#[derive(Default, PartialEq)]
struct View {
    enabled: Option<bool>,
    busy: bool,
    error: Option<String>,
}

enum Action {
    Begin,
    Finished(Result<bool, String>),
}

impl Reducible for View {
    type Action = Action;

    fn reduce(self: Rc<Self>, action: Action) -> Rc<Self> {
        match action {
            Action::Begin => Self {
                enabled: self.enabled,
                busy: true,
                error: None,
            },
            Action::Finished(Ok(enabled)) => Self {
                enabled: Some(enabled),
                busy: false,
                error: None,
            },
            Action::Finished(Err(error)) => Self {
                enabled: self.enabled,
                busy: false,
                error: Some(error),
            },
        }
        .into()
    }
}

#[function_component(ServiceStartupSettings)]
pub fn service_startup_settings() -> Html {
    let service = use_native_process();
    let requests = use_request_scope();
    let view = use_reducer(View::default);
    let reload = {
        let service = service.clone();
        let requests = requests.clone();
        let view = view.clone();
        Callback::from(move |()| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            view.dispatch(Action::Begin);
            let service = service.clone();
            let view = view.clone();
            spawn_local(async move {
                let result = service
                    .startup_enabled()
                    .await
                    .map_err(|error| error.to_string());
                if ticket.complete() {
                    view.dispatch(Action::Finished(result));
                }
            });
        })
    };
    {
        let reload = reload.clone();
        use_effect_with((), move |_| reload.emit(()));
    }
    let save = {
        let view = view.clone();
        Callback::from(move |enabled| {
            let Some(ticket) = requests.try_begin() else {
                return;
            };
            view.dispatch(Action::Begin);
            let service = service.clone();
            let view = view.clone();
            spawn_local(async move {
                let result = service
                    .save_startup(enabled)
                    .await
                    .map_err(|error| error.to_string());
                if ticket.complete() {
                    view.dispatch(Action::Finished(result));
                }
            });
        })
    };
    let on_retry = reload.reform(|_: MouseEvent| ());
    let on_reset = save.reform(|_: MouseEvent| false);
    html! {
        <div
            data-component="service-startup-settings"
            class="space-y-2"
        >
            <Switch
                label="Start all services when Zipeek opens"
                description="Start AI, image and speech services in the background on the next app launch."
                checked={view.enabled.unwrap_or(false)}
                disabled={view.busy || view.enabled.is_none()}
                on_change={save}
                data={DataAttributes::default().with("data-service-startup", "all")}
            />
            if view.busy {
                <p
                    role="status"
                    class="text-xs text-muted"
                >{"Updating startup preference…"}</p>
            }
            if let Some(error) = &view.error {
                <p
                    role="alert"
                    class="text-sm text-danger"
                >{error}</p>
                <div class="flex flex-wrap gap-2">
                    <Button
                        on_click={on_retry}
                        disabled={view.busy}
                        variant={ButtonVariant::CompactSecondary}
                    >{"Retry"}</Button>
                    if view.enabled.is_none() {
                        <Button
                            on_click={on_reset}
                            disabled={view.busy}
                            variant={ButtonVariant::CompactSecondary}
                        >{"Turn off automatic startup"}</Button>
                    }
                </div>
            }
        </div>
    }
}
