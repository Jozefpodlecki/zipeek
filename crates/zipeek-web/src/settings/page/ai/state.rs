use std::rc::Rc;

use yew::prelude::*;

use crate::platform::ai;

pub(super) const LOCAL_URL: &str = "http://127.0.0.1:1430/v1/";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AiProvider {
    Local,
    LmStudio,
}

#[derive(Clone)]
pub struct AiSettingsState {
    pub url: String,
    pub model: String,
    pub key: String,
    pub message: String,
    pub has_key: bool,
    persisted_url: String,
    persisted_model: String,
    pub persistence_error: Option<String>,
    active_request: DiagnosticRequest,
    pub trace: Option<ai::AiConnectionTrace>,
    pub models: Vec<String>,
    pub discovery_error: Option<String>,
    pub test_ok: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum DiagnosticRequest {
    #[default]
    Idle,
    Discovering(u64),
    Testing(u64),
}

pub enum AiSettingsAction {
    UrlChanged(String),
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
    Saved(ai::AiConfiguration),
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
            persisted_url: config.url.clone(),
            persisted_model: config.model.clone(),
            url: config.url,
            model: config.model,
            key: String::new(),
            message: String::new(),
            has_key: config.key_present,
            persistence_error: None,
            active_request: DiagnosticRequest::Idle,
            trace: None,
            models: Vec::new(),
            discovery_error: None,
            test_ok: None,
        }
    }

    pub fn provider(&self) -> AiProvider {
        if self.persisted_url == LOCAL_URL {
            AiProvider::Local
        } else {
            AiProvider::LmStudio
        }
    }

    pub fn dirty(&self) -> bool {
        self.url != self.persisted_url || self.model != self.persisted_model || !self.key.is_empty()
    }

    pub fn test_busy(&self) -> bool {
        matches!(self.active_request, DiagnosticRequest::Testing(_))
    }

    pub fn discovering(&self) -> bool {
        matches!(self.active_request, DiagnosticRequest::Discovering(_))
    }

    pub fn busy(&self) -> bool {
        self.active_request != DiagnosticRequest::Idle
    }

    fn clear_diagnostic(&mut self) {
        self.trace = None;
        self.test_ok = None;
        self.active_request = DiagnosticRequest::Idle;
        self.discovery_error = None;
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
                next.active_request = DiagnosticRequest::Discovering(ticket);
                next.models.clear();
                next.discovery_error = None;
            }
            AiSettingsAction::ModelsDiscovered { ticket, models } => {
                if next.active_request != DiagnosticRequest::Discovering(ticket) {
                    return self;
                }
                next.active_request = DiagnosticRequest::Idle;
                next.discovery_error = if models.is_empty() {
                    Some("No models were returned. Enter a model ID manually.".to_owned())
                } else {
                    None
                };
                next.models = models;
            }
            AiSettingsAction::ModelDiscoveryFailed { ticket, message } => {
                if next.active_request != DiagnosticRequest::Discovering(ticket) {
                    return self;
                }
                next.active_request = DiagnosticRequest::Idle;
                next.discovery_error = Some(message);
            }
            AiSettingsAction::UrlChanged(url) => {
                next.clear_diagnostic();
                next.models.clear();
                next.url = url;
            }
            AiSettingsAction::ModelChanged(model) => {
                next.clear_diagnostic();
                next.model = model;
            }
            AiSettingsAction::KeyChanged(key) => {
                next.clear_diagnostic();
                next.key = key;
            }
            AiSettingsAction::Saved(config) => {
                next.clear_diagnostic();
                if next.persisted_url != config.url {
                    next.models.clear();
                }
                next.persisted_url = config.url.clone();
                next.persisted_model = config.model.clone();
                next.url = config.url;
                next.model = config.model;
                next.has_key = config.key_present;
                next.key.clear();
                next.persistence_error = None;
            }
            AiSettingsAction::SaveFailed(message) => {
                next.clear_diagnostic();
                next.persistence_error = Some(message);
            }
            AiSettingsAction::KeyCleared => {
                next.clear_diagnostic();
                next.key.clear();
                next.has_key = false;
                next.persistence_error = None;
            }
            AiSettingsAction::BeginTest { ticket } => {
                if next.busy() {
                    return self;
                }
                next.clear_diagnostic();
                next.active_request = DiagnosticRequest::Testing(ticket);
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
                if next.active_request != DiagnosticRequest::Testing(ticket) {
                    return self;
                }
                next.active_request = DiagnosticRequest::Idle;
                next.trace = Some(trace);
                next.test_ok = Some(true);
                next.message = "Model responded successfully.".to_owned();
            }
            AiSettingsAction::TestFailed { ticket, message } => {
                if next.active_request != DiagnosticRequest::Testing(ticket) {
                    return self;
                }
                next.active_request = DiagnosticRequest::Idle;
                next.test_ok = Some(false);
                next.message = message;
            }
        }
        Rc::new(next)
    }
}
