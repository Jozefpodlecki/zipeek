use zipeek_ai_protocol::failure::AiFailure;
use zipeek_local_tls::is_managed_ai_url;
use zipeek_browser::ai_configuration::{AiConfigurationStore, ExternalAiEndpoint};

use web_sys::Storage;
use zipeek_services::ai::AiService;

#[derive(Clone, Debug, PartialEq)]
pub struct AiRuntime {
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

    pub async fn models(&self, endpoint: &str, key: &str) -> Result<Vec<String>, AiFailure> {
        self.capability.models(endpoint, key).await
    }

    pub fn scene_json_debug_enabled(&self) -> bool {
        self.scene_json_debug
    }

    pub fn configuration(&self) -> AiConfiguration {
        let config = self.store.configuration();
        AiConfiguration {
            url: config.url,
            model: config.model,
            key_present: config.key_present,
        }
    }

    pub fn external_configuration(&self) -> AiConfiguration {
        let config = self.store.external_configuration();
        AiConfiguration {
            url: config.url,
            model: config.model,
            key_present: config.key_present,
        }
    }

    pub fn save_external_endpoint(&self, endpoint: &ExternalAiEndpoint) -> Result<(), String> {
        self.store.save_external_endpoint(endpoint)
    }

    pub fn key_for_endpoint(&self, url: &str) -> String {
        self.store.key_for_endpoint(url)
    }

    fn configuration_endpoint(&self, url: &str) -> Result<String, String> {
        if self.capability.enabled() && !is_managed_ai_url(url) {
            let endpoint = ExternalAiEndpoint::parse(url).map_err(|error| error.to_string())?;
            Ok(endpoint.as_str().to_owned())
        } else {
            Ok(url.to_owned())
        }
    }

    pub fn save_configuration(&self, url: &str, model: &str, key: &str) -> Result<(), String> {
        let endpoint = self.configuration_endpoint(url)?;
        self.store.save_configuration(&endpoint, model, key)
    }

    pub fn save_provider_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        let endpoint = self.configuration_endpoint(url)?;
        self.store
            .save_provider_configuration(&endpoint, model, key)
    }

    pub fn save_provider_endpoint(&self, url: &str) -> Result<(), String> {
        let endpoint = self.configuration_endpoint(url)?;
        self.store.save_provider_endpoint(&endpoint)
    }

    pub fn clear_key(&self) {
        self.store.clear_key();
    }

    pub fn api_key_for_request(&self) -> String {
        self.store.api_key_for_request()
    }
}
