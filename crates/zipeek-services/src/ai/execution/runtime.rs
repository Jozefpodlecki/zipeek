use super::super::AiService;
use super::{AiConfiguration, AiRuntime};
use crate::preferences::PreferencesStore;
use std::{cell::RefCell, fmt, rc::Rc};
use web_sys::Storage;
use zipeek_ai_protocol::failure::AiFailure;
use zipeek_browser::ai_configuration::ExternalAiEndpoint;
use zipeek_local_tls::{AI_URL as LOCAL_URL, is_managed_ai_url};

#[derive(Clone, Default)]
pub(super) struct SessionCredentials(Rc<RefCell<Option<(String, String)>>>);

impl PartialEq for SessionCredentials {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for SessionCredentials {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SessionCredentials")
            .finish_non_exhaustive()
    }
}

impl AiRuntime {
    pub fn new(capability: AiService, store: PreferencesStore, session: Option<&Storage>) -> Self {
        Self {
            capability,
            store,
            credentials: SessionCredentials::default(),
            scene_json_debug: session
                .and_then(|storage| storage.get_item("zipeek.ai.scene.log_json").ok().flatten())
                .is_some_and(|value| value == "1"),
        }
    }

    pub fn enabled(&self) -> bool {
        self.capability.enabled()
    }
    pub async fn models(&self, endpoint: &str, key: &str) -> Result<Vec<String>, AiFailure> {
        self.capability.models(endpoint, key).await
    }
    pub fn scene_json_debug_enabled(&self) -> bool {
        self.scene_json_debug
    }

    pub fn configuration(&self) -> AiConfiguration {
        let preferences = self.store.read();
        let url = preferences.ai_url;
        AiConfiguration {
            key_present: !self.key_for_endpoint(&url).is_empty(),
            url,
            model: preferences.ai_model,
        }
    }

    pub fn external_configuration(&self) -> AiConfiguration {
        let current = self.configuration();
        if !is_managed_ai_url(&current.url) {
            return current;
        }
        let preferences = self.store.read();
        let url = if preferences.ai_external_url.is_empty() {
            zipeek_application::preferences::Preferences::default().ai_url
        } else {
            preferences.ai_external_url
        };
        AiConfiguration {
            key_present: !self.key_for_endpoint(&url).is_empty(),
            url,
            model: preferences.ai_external_model,
        }
    }

    pub async fn save_external_endpoint(
        &self,
        endpoint: &ExternalAiEndpoint,
    ) -> Result<(), String> {
        self.store
            .update(|preferences| {
                if preferences.ai_external_url == endpoint.as_str() {
                    return;
                }
                preferences.ai_external_url = endpoint.as_str().into();
                preferences.ai_external_model.clear();
                if !is_managed_ai_url(&preferences.ai_url) {
                    preferences.ai_url = endpoint.as_str().into();
                    preferences.ai_model.clear();
                }
            })
            .await
            .map_err(|error| error.to_string())?;
        self.clear_key();
        Ok(())
    }

    pub fn key_for_endpoint(&self, url: &str) -> String {
        self.credentials
            .0
            .borrow()
            .as_ref()
            .filter(|(endpoint, _)| endpoint.trim_end_matches('/') == url.trim_end_matches('/'))
            .map(|(_, key)| key.clone())
            .unwrap_or_default()
    }

    fn configuration_endpoint(&self, url: &str) -> Result<String, String> {
        if is_managed_ai_url(url) {
            return Ok(LOCAL_URL.into());
        }
        ExternalAiEndpoint::parse(url)
            .map(|endpoint| endpoint.as_str().into())
            .map_err(|error| error.to_string())
    }

    pub async fn save_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        if model.trim().is_empty() {
            return Err("A model identifier is required".into());
        }
        self.save_provider_configuration(url, model, key).await
    }

    pub async fn save_provider_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        let endpoint = self.configuration_endpoint(url)?;
        self.store
            .update(|preferences| {
                if endpoint == LOCAL_URL && !is_managed_ai_url(&preferences.ai_url) {
                    preferences.ai_external_url = preferences.ai_url.clone();
                    preferences.ai_external_model = preferences.ai_model.clone();
                }
                preferences.ai_url = endpoint.clone();
                preferences.ai_model = model.trim().into();
                if endpoint != LOCAL_URL {
                    preferences.ai_external_url = endpoint.clone();
                    preferences.ai_external_model = model.trim().into();
                }
            })
            .await
            .map_err(|error| error.to_string())?;
        if endpoint == LOCAL_URL
            || self
                .credentials
                .0
                .borrow()
                .as_ref()
                .is_some_and(|(current, _)| *current != endpoint)
        {
            self.clear_key();
        }
        if endpoint != LOCAL_URL && !key.trim().is_empty() {
            *self.credentials.0.borrow_mut() = Some((endpoint, key.trim().into()));
        }
        Ok(())
    }

    pub async fn save_provider_endpoint(&self, url: &str) -> Result<(), String> {
        let endpoint = self.configuration_endpoint(url)?;
        if endpoint == LOCAL_URL {
            return Err("Choose the managed provider to use the managed endpoint".into());
        }
        let current = self.configuration();
        self.save_provider_configuration(
            &endpoint,
            if current.url == endpoint {
                &current.model
            } else {
                ""
            },
            "",
        )
        .await
    }

    pub fn clear_key(&self) {
        *self.credentials.0.borrow_mut() = None;
    }
    pub fn api_key_for_request(&self) -> String {
        self.key_for_endpoint(&self.configuration().url)
    }
}
