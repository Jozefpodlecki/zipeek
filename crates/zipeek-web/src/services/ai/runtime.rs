#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AiRuntime {
    pub(super) capability: zipeek_services::ai::AiService,
    pub(super) store: zipeek_browser::ai_configuration::AiConfigurationStore,
    pub(super) scene_json_debug: bool,
}

use super::AiConfiguration;

impl AiRuntime {
    pub fn new(
        capability: zipeek_services::ai::AiService,
        storage: web_sys::Storage,
        session: Option<&web_sys::Storage>,
    ) -> Self {
        Self {
            capability,
            store: zipeek_browser::ai_configuration::AiConfigurationStore::new(storage),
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
    ) -> Result<Vec<String>, zipeek_services::ServiceError> {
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

    pub(crate) fn save_configuration(
        &self,
        url: &str,
        model: &str,
        key: &str,
    ) -> Result<(), String> {
        self.store.save_configuration(url, model, key)
    }

    pub(crate) fn clear_key(&self) {
        self.store.clear_key();
    }

    pub(super) fn api_key_for_request(&self) -> String {
        self.store.api_key_for_request()
    }
}
