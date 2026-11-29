use crate::hooks::use_app_environment;
use zipeek_services::process::ServiceStatus;

use std::{cell::Cell, rc::Rc};

use futures::future::{AbortHandle, Abortable};
use gloo::timers::callback::Interval;
use wasm_bindgen_futures::spawn_local;
use yew::prelude::*;

use crate::services::ai::AiRuntime;
use crate::{
    contexts::service_management::{ServiceAvailability, ServiceHandle, with_timeout},
    services::ai,
};

const MANAGED_AI_URL: &str = "http://127.0.0.1:1430/v1/";
const DEFAULT_EXTERNAL_URL: &str = "http://127.0.0.1:1234/v1/";

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum AiReadiness {
    Ready,
    Checking,
    Unavailable(String),
}

#[derive(Clone, PartialEq)]
struct DiscoveryKey {
    needed: bool,
    availability: ServiceAvailability,
    status: Option<ServiceStatus>,
    busy: bool,
    model: String,
    endpoint: String,
    revision: u64,
}

fn auto_configurable(endpoint: &str, selected_model: &str) -> bool {
    endpoint == DEFAULT_EXTERNAL_URL && selected_model.trim().is_empty()
}

fn discovered_model(models: Vec<String>) -> Option<String> {
    models
        .into_iter()
        .map(|model| model.trim().to_owned())
        .find(|model| !model.is_empty())
}

#[hook]
pub(super) fn use_ai_readiness(
    needed: bool,
    handle: ServiceHandle,
    ai_client: AiRuntime,
) -> AiReadiness {
    let environment = use_app_environment();
    let config = ai_client.configuration();
    let revision = use_state_eq(|| 0_u64);
    {
        let revision = revision.clone();
        use_effect_with(
            (needed, config.model.is_empty()),
            move |(needed, missing_model)| {
                let interval = if *needed && *missing_model {
                    Some(Interval::new(10_000, move || {
                        revision.set((*revision).wrapping_add(1));
                    }))
                } else {
                    None
                };
                move || drop(interval)
            },
        );
    }
    let key = DiscoveryKey {
        needed,
        availability: handle.availability,
        status: handle.status,
        busy: handle.busy,
        model: config.model,
        endpoint: config.url,
        revision: *revision,
    };
    let result = use_state_eq(|| None::<(DiscoveryKey, AiReadiness)>);
    {
        let result = result.clone();
        let ai_client = ai_client.clone();
        use_effect_with(key.clone(), move |key| {
            let active = Rc::new(Cell::new(true));
            let (abort, registration) = AbortHandle::new_pair();
            if key.needed
                && key.model.trim().is_empty()
                && ai_client.enabled()
                && auto_configurable(&key.endpoint, &key.model)
                && key.availability == ServiceAvailability::Available
            {
                let key = key.clone();
                let active = active.clone();
                let notifications = environment.notifications.configuration.clone();
                spawn_local(async move {
                    let outcome = Abortable::new(
                        async {
                            let found = with_timeout(async {
                                ai_client
                                    .models(MANAGED_AI_URL, "")
                                    .await
                                    .map_err(|error| error.to_string())
                            })
                            .await;
                            match found {
                                Ok(models) => match discovered_model(models) {
                                    Some(model) => {
                                        let current = ai_client.configuration();
                                        if auto_configurable(&current.url, &current.model)
                                        {
                                            match ai_client.save_configuration(MANAGED_AI_URL, &model, "") {
                                                Ok(()) => {
                                                    notifications.publish();
                                                    AiReadiness::Ready
                                                },
                                                Err(error) => AiReadiness::Unavailable(error),
                                            }
                                        } else if current.model.trim().is_empty() {
                                            AiReadiness::Unavailable(
                                                "AI settings changed; select a model for the chosen endpoint".to_owned(),
                                            )
                                        } else {
                                            AiReadiness::Ready
                                        }
                                    }
                                    None => AiReadiness::Unavailable(
                                        "The local AI service has no loaded model. Load a text model and retry".to_owned(),
                                    ),
                                },
                                Err(error) => AiReadiness::Unavailable(format!(
                                    "Could not discover the local AI model: {error}"
                                )),
                            }
                        },
                        registration,
                    )
                    .await;
                    if let Ok(outcome) = outcome {
                        if active.get() {
                            result.set(Some((key, outcome)));
                        }
                    }
                });
            } else {
                result.set(None);
            }
            move || {
                active.set(false);
                abort.abort();
            }
        });
    }
    if !needed || !key.model.trim().is_empty() {
        AiReadiness::Ready
    } else if !ai_client.enabled() || !auto_configurable(&key.endpoint, &key.model) {
        AiReadiness::Unavailable(
            "Choose a text AI model in Settings for the configured endpoint".to_owned(),
        )
    } else {
        match key.availability {
            ServiceAvailability::Checking => AiReadiness::Checking,
            ServiceAvailability::Available => result
                .as_ref()
                .filter(|(checked, _)| checked == &key)
                .map(|(_, status)| status.clone())
                .unwrap_or(AiReadiness::Checking),
            ServiceAvailability::Failed(message) => AiReadiness::Unavailable(message),
            ServiceAvailability::Unavailable => AiReadiness::Unavailable(
                "Start the local AI service; Zipeek will detect its model automatically".to_owned(),
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn honors_explicit_provider_configuration() {
        assert!(auto_configurable(DEFAULT_EXTERNAL_URL, ""));
        assert!(!auto_configurable(MANAGED_AI_URL, ""));
        assert!(!auto_configurable(DEFAULT_EXTERNAL_URL, "my-model"));
    }

    #[test]
    fn ignores_blank_models_without_reordering_available_models() {
        assert_eq!(
            discovered_model(vec![
                "".into(),
                "  ".into(),
                "model-a".into(),
                "model-b".into()
            ]),
            Some("model-a".to_owned())
        );
        assert_eq!(discovered_model(vec!["".into()]), None);
    }
}
