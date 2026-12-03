use std::rc::Rc;

use yew::prelude::*;

use crate::platform::ai;

const LOCAL_URL: &str = "http://127.0.0.1:1430/v1/";
const LM_STUDIO_URL: &str = "http://127.0.0.1:1234/v1/";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum AiProvider {
    Local,
    LmStudio,
}

#[derive(Clone)]
pub(super) struct AiSettingsState {
    pub url: String,
    pub model: String,
    pub key: String,
    pub message: String,
    pub has_key: bool,
    pub active_test: Option<u64>,
    pub trace: Option<ai::AiConnectionTrace>,
    pub models: Vec<String>,
    pub model_discovery: Option<u64>,
    pub discovery_error: Option<String>,
    pub test_ok: Option<bool>,
}

pub(super) enum AiSettingsAction {
    UrlChanged(String),
    ProviderChanged(AiProvider),
    ExternalProviderSelected(ai::AiConfiguration),
    DiscoverModels {
        ticket: u64,
    },
    ModelsDiscovered {
        ticket: u64,
        models: Vec<String>,
    },
    ModelDiscoveryFailed {
        ticket: u64,
        message: String,
    },
    ModelChanged(String),
    KeyChanged(String),
    Saved {
        has_key: bool,
    },
    SaveFailed(String),
    KeyCleared,
    BeginTest {
        ticket: u64,
    },
    CancelTest,
    TestSucceeded {
        ticket: u64,
        trace: ai::AiConnectionTrace,
    },
    TestFailed {
        ticket: u64,
        message: String,
    },
}

impl AiSettingsState {
    pub(super) fn new(config: ai::AiConfiguration) -> Self {
        Self {
            url: config.url,
            model: config.model,
            key: String::new(),
            message: String::new(),
            has_key: config.key_present,
            active_test: None,
            trace: None,
            models: Vec::new(),
            model_discovery: None,
            discovery_error: None,
            test_ok: None,
        }
    }

    pub(super) fn provider(&self) -> AiProvider {
        if self.url == LOCAL_URL {
            AiProvider::Local
        } else {
            AiProvider::LmStudio
        }
    }

    pub(super) fn test_busy(&self) -> bool {
        self.active_test.is_some()
    }

    fn clear_diagnostic(&mut self) {
        self.trace = None;
        self.test_ok = None;
        self.active_test = None;
        self.message.clear();
    }
}

impl Reducible for AiSettingsState {
    type Action = AiSettingsAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut next = (*self).clone();
        match action {
            AiSettingsAction::DiscoverModels { ticket } => {
                next.clear_diagnostic();
                next.model_discovery = Some(ticket);
                next.models.clear();
                next.discovery_error = None;
            }
            AiSettingsAction::ModelsDiscovered { ticket, models } => {
                if next.model_discovery != Some(ticket) {
                    return self;
                }
                next.model_discovery = None;
                next.discovery_error = if models.is_empty() {
                    Some("No models were returned. Enter a model ID manually.".to_owned())
                } else {
                    None
                };
                if next.model.trim().is_empty() && !models.is_empty() {
                    next.model = models[0].clone();
                }
                next.models = models;
            }
            AiSettingsAction::ModelDiscoveryFailed { ticket, message } => {
                if next.model_discovery != Some(ticket) {
                    return self;
                }
                next.model_discovery = None;
                next.discovery_error = Some(message);
            }
            AiSettingsAction::ProviderChanged(provider) => {
                next.model_discovery = None;
                next.models.clear();
                next.discovery_error = None;
                next.clear_diagnostic();
                match provider {
                    AiProvider::Local => {
                        next.url = LOCAL_URL.to_owned();
                        next.model = "local-gguf".to_owned();
                        next.key.clear();
                        next.has_key = false;
                    }
                    AiProvider::LmStudio => {
                        next.url = LM_STUDIO_URL.to_owned();
                        next.model.clear();
                    }
                }
            }
            AiSettingsAction::ExternalProviderSelected(config) => {
                next.model_discovery = None;
                next.models.clear();
                next.discovery_error = None;
                next.clear_diagnostic();
                next.url = config.url;
                next.model = config.model;
                next.key.clear();
                next.has_key = config.key_present;
            }
            AiSettingsAction::UrlChanged(url) => {
                next.model_discovery = None;
                next.models.clear();
                next.discovery_error = None;
                next.clear_diagnostic();
                next.url = url;
            }
            AiSettingsAction::ModelChanged(model) => {
                next.clear_diagnostic();
                next.model_discovery = None;
                next.discovery_error = None;
                next.model = model;
            }
            AiSettingsAction::KeyChanged(key) => {
                next.clear_diagnostic();
                next.key = key;
            }
            AiSettingsAction::Saved { has_key } => {
                next.clear_diagnostic();
                next.has_key = has_key;
                next.key.clear();
                next.message = "Provider settings saved.".to_owned();
            }
            AiSettingsAction::SaveFailed(message) => {
                next.clear_diagnostic();
                next.message = message;
            }
            AiSettingsAction::KeyCleared => {
                next.clear_diagnostic();
                next.key.clear();
                next.has_key = false;
                next.message = "API key cleared from this browser tab.".to_owned();
            }
            AiSettingsAction::BeginTest { ticket } => {
                if next.test_busy() {
                    return self;
                }
                next.clear_diagnostic();
                next.active_test = Some(ticket);
                next.message = "Sending a test request to the selected model…".to_owned();
            }
            AiSettingsAction::CancelTest => {
                if !next.test_busy() {
                    return self;
                }
                next.clear_diagnostic();
                next.message = "Diagnostic dismissed. The request may still finish.".to_owned();
            }
            AiSettingsAction::TestSucceeded { ticket, trace } => {
                if next.active_test != Some(ticket) {
                    return self;
                }
                next.active_test = None;
                next.trace = Some(trace);
                next.test_ok = Some(true);
                next.message = "Model responded successfully.".to_owned();
            }
            AiSettingsAction::TestFailed { ticket, message } => {
                if next.active_test != Some(ticket) {
                    return self;
                }
                next.active_test = None;
                next.test_ok = Some(false);
                next.message = message;
            }
        }
        Rc::new(next)
    }
}



