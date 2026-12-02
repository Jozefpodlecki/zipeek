use zipeek_services::ServiceError;

use web_sys::Storage;
use zipeek_browser::ai_configuration::AiConfigurationStore;
use zipeek_services::ai::AiService;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiRuntime {
    pub(super) capability: AiService,
    pub(super) store: AiConfigurationStore,
    pub(super) scene_json_debug: bool,
}

use super::AiConfiguration;

impl AiRuntime {
    pub fn new(capability: AiService, storage: Storage, session: Option<&Storage>) -> Self {
        Self {
            capability,
            store: AiConfigurationStore::new(storage),
            scene_json_debug: session
                .and_then(|storage| storage.get_item("zipeek.ai.scene.log_json").ok().flatten())
                .is_some_and(|value| value == "1"),
        }
    }

    pub fn enabled(&self) -> bool {
        self.capability.enabled()
    }

    pub async fn models(
        &self,
        endpoint: &str,
        key: &str,
    ) -> Result<Vec<String>, ServiceError> {
        self.capability.models(endpoint, key).await
    }

    pub(super) fn scene_json_debug_enabled(&self) -> bool {
        self.scene_json_debug
    }

    pub(crate) fn configuration(&self) -> AiConfiguration {
        let config = self.store.configuration();
        AiConfiguration {
            url: config.url,
            model: config.model,
            key_present: config.key_present,
        }
    }

    pub(crate) fn external_configuration(&self) -> AiConfiguration {
        let config = self.store.external_configuration();
        AiConfiguration { url: config.url, model: config.model, key_present: config.key_present }
    }

    pub(crate) fn save_external_endpoint(&self, endpoint: &zipeek_browser::ai_configuration::ExternalAiEndpoint) -> Result<(), String> {
        self.store.save_external_endpoint(endpoint)
    }

    pub(crate) fn key_for_endpoint(&self, url: &str) -> String {
        self.store.key_for_endpoint(url)
    }

    pub(crate) fn save_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        if self.capability.enabled() && url.trim_end_matches('/') != "http://127.0.0.1:1430/v1" {
            let endpoint = zipeek_browser::ai_configuration::ExternalAiEndpoint::parse(url).map_err(|error| error.to_string())?;
            self.store.save_configuration(endpoint.as_str(), model, key)
        } else {
            self.store.save_configuration(url, model, key)
        }
    }

    pub(crate) fn clear_key(&self) {
        self.store.clear_key();
    }

    pub(crate) fn api_key_for_request(&self) -> String {
        self.store.api_key_for_request()
    }
}
