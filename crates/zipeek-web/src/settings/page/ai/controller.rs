use crate::platform::ai::{ai_failure_message, use_ai_runtime};
use crate::shared::notifications::use_notification_bus;
use crate::shared::request_lifecycle::use_request_scope;
use wasm_bindgen_futures::spawn_local;
use web_sys::HtmlInputElement;
use web_sys::HtmlSelectElement;
use yew::prelude::*;

use super::state::{AiSettingsAction, AiSettingsState, LOCAL_URL};

pub struct AiSettingsController {
    pub state: UseReducerHandle<AiSettingsState>,
    pub on_url: Callback<InputEvent>,
    pub on_local: Callback<MouseEvent>,
    pub on_lmstudio: Callback<MouseEvent>,
    pub on_model: Callback<InputEvent>,
    pub on_discover: Callback<MouseEvent>,
    pub on_model_selected: Callback<Event>,
    pub on_key: Callback<InputEvent>,
    pub on_url_commit: Callback<FocusEvent>,
    pub on_model_commit: Callback<FocusEvent>,
    pub on_key_commit: Callback<FocusEvent>,
    pub on_clear_key: Callback<MouseEvent>,
    pub on_test: Callback<MouseEvent>,
    pub on_cancel_test: Callback<MouseEvent>,
}

enum ConfigurationEdit {
    Local,
    External,
    Endpoint(String),
    Model { endpoint: String, value: String },
    Key { endpoint: String, value: String },
}

#[hook]
pub fn use_ai_settings_controller() -> AiSettingsController {
    let ai_client = use_ai_runtime();
    let initial = ai_client.configuration();
    let state = use_reducer(move || AiSettingsState::new(initial));
    let request_scope = use_request_scope();
    let notifications = use_notification_bus().configuration;
    let persist = {
        let ai_client = ai_client.clone();
        let state = state.clone();
        let gate = request_scope.clone();
        let notifications = notifications.clone();
        Callback::from(move |edit: ConfigurationEdit| {
            let current = ai_client.configuration();
            let changed_key =
                matches!(&edit, ConfigurationEdit::Key { value, .. } if !value.trim().is_empty());
            let result = match edit {
                ConfigurationEdit::Local if current.url == LOCAL_URL => return,
                ConfigurationEdit::Local => {
                    ai_client.save_provider_configuration(LOCAL_URL, "local-gguf", "")
                }
                ConfigurationEdit::External if current.url != LOCAL_URL => return,
                ConfigurationEdit::External => {
                    let external = ai_client.external_configuration();
                    ai_client.save_provider_configuration(&external.url, &external.model, "")
                }
                ConfigurationEdit::Endpoint(url) if current.url != LOCAL_URL => {
                    ai_client.save_provider_endpoint(&url)
                }
                ConfigurationEdit::Model { endpoint, value } if current.url != LOCAL_URL => {
                    if endpoint != current.url {
                        Err("Correct the server URL before changing the model.".to_owned())
                    } else {
                        ai_client.save_provider_configuration(&current.url, &value, "")
                    }
                }
                ConfigurationEdit::Key { endpoint, value }
                    if current.url != LOCAL_URL && !value.trim().is_empty() =>
                {
                    if endpoint != current.url {
                        Err("Correct the server URL before changing credentials.".to_owned())
                    } else {
                        ai_client.save_provider_configuration(&current.url, &current.model, &value)
                    }
                }
                _ => return,
            };
            gate.invalidate();
            match result {
                Ok(()) => {
                    let saved = ai_client.configuration();
                    let changed =
                        saved.url != current.url || saved.model != current.model || changed_key;
                    state.dispatch(AiSettingsAction::Saved(saved));
                    if changed {
                        notifications.publish();
                    }
                }
                Err(message) => state.dispatch(AiSettingsAction::SaveFailed(message)),
            }
        })
    };

    let on_local = persist.reform(|_: MouseEvent| ConfigurationEdit::Local);
    let on_lmstudio = persist.reform(|_: MouseEvent| ConfigurationEdit::External);
    let on_url_commit = persist.reform(|event: FocusEvent| {
        ConfigurationEdit::Endpoint(event.target_unchecked_into::<HtmlInputElement>().value())
    });
    let on_model_commit = {
        let endpoint = state.url.clone();
        persist.reform(move |event: FocusEvent| ConfigurationEdit::Model {
            endpoint: endpoint.clone(),
            value: event.target_unchecked_into::<HtmlInputElement>().value(),
        })
    };
    let on_key_commit = {
        let endpoint = state.url.clone();
        persist.reform(move |event: FocusEvent| ConfigurationEdit::Key {
            endpoint: endpoint.clone(),
            value: event.target_unchecked_into::<HtmlInputElement>().value(),
        })
    };
    let on_url = {
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |event: InputEvent| {
            gate.invalidate();
            state.dispatch(AiSettingsAction::UrlChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let on_model = {
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |event: InputEvent| {
            gate.invalidate();
            state.dispatch(AiSettingsAction::ModelChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let on_model_selected = {
        let endpoint = state.url.clone();
        persist.reform(move |event: Event| ConfigurationEdit::Model {
            endpoint: endpoint.clone(),
            value: event.target_unchecked_into::<HtmlSelectElement>().value(),
        })
    };
    let on_discover = {
        let ai_client = ai_client.clone();
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            if state.dirty() {
                return;
            }
            let url = state.url.clone();
            let key = if state.key.is_empty() {
                ai_client.key_for_endpoint(&url)
            } else {
                state.key.clone()
            };
            let Some(ticket) = gate.try_begin() else {
                return;
            };
            let request_id = ticket.id();
            state.dispatch(AiSettingsAction::DiscoverModels { ticket: request_id });
            let state = state.clone();
            let ai_client = ai_client.clone();
            spawn_local(async move {
                let result = ai_client.discover_models_with_key(&url, &key).await;
                if !ticket.complete() {
                    return;
                }
                match result {
                    Ok(models) => state.dispatch(AiSettingsAction::ModelsDiscovered {
                        ticket: request_id,
                        models,
                    }),
                    Err(error) => state.dispatch(AiSettingsAction::ModelDiscoveryFailed {
                        ticket: request_id,
                        message: ai_failure_message(error),
                    }),
                }
            });
        })
    };
    let on_key = {
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |event: InputEvent| {
            gate.invalidate();
            state.dispatch(AiSettingsAction::KeyChanged(
                event.target_unchecked_into::<HtmlInputElement>().value(),
            ));
        })
    };
    let on_clear_key = {
        let ai_client = ai_client.clone();
        let state = state.clone();
        let gate = request_scope.clone();
        let notifications = notifications.clone();
        Callback::from(move |_: MouseEvent| {
            gate.invalidate();
            ai_client.clear_key();
            state.dispatch(AiSettingsAction::KeyCleared);
            notifications.publish();
        })
    };
    let on_test = {
        let ai_client = ai_client.clone();
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            if state.busy() || state.dirty() || state.model.trim().is_empty() {
                return;
            }
            let url = state.url.clone();
            let model = state.model.clone();
            let key = if state.key.is_empty() {
                ai_client.key_for_endpoint(&url)
            } else {
                state.key.clone()
            };
            let Some(ticket) = gate.try_begin() else {
                return;
            };
            let request_id = ticket.id();
            state.dispatch(AiSettingsAction::BeginTest { ticket: request_id });
            let state = state.clone();
            let ai_client = ai_client.clone();
            spawn_local(async move {
                let response = ai_client
                    .test_connection_details_with_key(&url, &model, &key)
                    .await;
                if !ticket.complete() {
                    return;
                }
                match response {
                    Ok(trace) => state.dispatch(AiSettingsAction::TestSucceeded {
                        ticket: request_id,
                        trace,
                    }),
                    Err(error) => state.dispatch(AiSettingsAction::TestFailed {
                        ticket: request_id,
                        message: ai_failure_message(error),
                    }),
                }
            });
        })
    };
    let on_cancel_test = {
        let state = state.clone();
        let gate = request_scope.clone();
        Callback::from(move |_: MouseEvent| {
            gate.invalidate();
            state.dispatch(AiSettingsAction::CancelTest);
        })
    };
    AiSettingsController {
        state,
        on_url,
        on_local,
        on_lmstudio,
        on_model,
        on_discover,
        on_model_selected,
        on_key,
        on_url_commit,
        on_model_commit,
        on_key_commit,
        on_clear_key,
        on_test,
        on_cancel_test,
    }
}
