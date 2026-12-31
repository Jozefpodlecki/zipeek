use std::rc::Rc;
use thiserror::Error;
use yew::Reducible;
use yew_icons::IconData;
use zipeek_application::service_providers::*;
use zipeek_services::RuntimeKind;

use zipeek_services::preferences::PreferencesError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProviderChoice {
    Disabled,
    ManagedLocal,
    Remote,
}

impl ProviderChoice {
    pub const ALL: [Self; 3] = [Self::Disabled, Self::ManagedLocal, Self::Remote];

    pub const fn key(self) -> &'static str {
        match self {
            Self::Disabled => "disabled",
            Self::ManagedLocal => "managed_local",
            Self::Remote => "remote",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::ManagedLocal => "Local",
            Self::Remote => "Remote",
        }
    }

    pub const fn icon(self) -> IconData {
        match self {
            Self::Disabled => IconData::LUCIDE_POWER_OFF,
            Self::ManagedLocal => IconData::LUCIDE_SERVER,
            Self::Remote => IconData::LUCIDE_NETWORK,
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Disabled => "Prefer no AI service provider",
            Self::ManagedLocal => "Prefer managed local services on this device",
            Self::Remote => "Prefer a remote Zipeek host on your private network",
        }
    }

    pub const fn permitted_on(self, runtime: RuntimeKind) -> bool {
        match self {
            Self::Disabled => true,
            Self::ManagedLocal => runtime.supports_managed_services(),
            Self::Remote => runtime.permits_remote_ai(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ProviderConfigurationError {
    #[error(transparent)]
    InvalidHost(#[from] RemoteHostError),
    #[error(transparent)]
    Preferences(#[from] PreferencesError),
}

pub enum ProviderFeedback {
    Saved(AiProvider),
    Failed(ProviderConfigurationError),
}

pub struct ProviderDraft {
    persisted: Option<AiProvider>,
    choice: ProviderChoice,
    address: String,
    port: String,
    feedback: Option<ProviderFeedback>,
}

pub enum ProviderAction {
    Synchronize(AiProvider),
    Choose(ProviderChoice),
    Address(String),
    Port(String),
    SaveCompleted(Result<AiProvider, ProviderConfigurationError>),
}

impl ProviderDraft {
    pub fn new(preference: Result<AiProvider, PreferencesError>, runtime: RuntimeKind) -> Self {
        let (provider, persisted, feedback) = match preference {
            Ok(provider) => (provider.clone(), Some(provider), None),
            Err(error) => (
                AiProvider::default_for(runtime),
                None,
                Some(ProviderFeedback::Failed(error.into())),
            ),
        };
        let mut draft = Self {
            persisted,
            choice: ProviderChoice::Disabled,
            address: String::new(),
            port: "8443".to_owned(),
            feedback,
        };
        draft.set_provider(&provider);
        draft
    }

    pub fn choice(&self) -> ProviderChoice {
        self.choice
    }

    pub fn address(&self) -> &str {
        &self.address
    }

    pub fn port(&self) -> &str {
        &self.port
    }

    pub fn feedback(&self) -> Option<&ProviderFeedback> {
        self.feedback.as_ref()
    }

    pub fn is_dirty(&self) -> bool {
        match self.provider() {
            Ok(provider) => Some(&provider) != self.persisted.as_ref(),
            Err(_) => true,
        }
    }

    pub fn can_save(&self) -> bool {
        self.is_dirty() && self.provider().is_ok()
    }

    fn set_provider(&mut self, provider: &AiProvider) {
        self.choice = match provider {
            AiProvider::Disabled => ProviderChoice::Disabled,
            AiProvider::ManagedLocal => ProviderChoice::ManagedLocal,
            AiProvider::Remote { host } => {
                self.address = host.address().to_string();
                self.port = host.port().to_string();
                ProviderChoice::Remote
            }
        };
    }

    pub fn provider(&self) -> Result<AiProvider, RemoteHostError> {
        match self.choice {
            ProviderChoice::Disabled => Ok(AiProvider::Disabled),
            ProviderChoice::ManagedLocal => Ok(AiProvider::ManagedLocal),
            ProviderChoice::Remote => Ok(AiProvider::Remote {
                host: RemoteHost::parse(&self.address, &self.port)?,
            }),
        }
    }
}

impl Reducible for ProviderDraft {
    type Action = ProviderAction;

    fn reduce(self: Rc<Self>, action: Self::Action) -> Rc<Self> {
        let mut draft = Self {
            persisted: self.persisted.clone(),
            choice: self.choice,
            address: self.address.clone(),
            port: self.port.clone(),
            feedback: None,
        };
        match action {
            ProviderAction::Synchronize(provider) => {
                if !self.is_dirty() {
                    draft.set_provider(&provider);
                }
                draft.persisted = Some(provider);
                draft.feedback = None;
            }
            ProviderAction::Choose(choice) => draft.choice = choice,
            ProviderAction::Address(address) => draft.address = address,
            ProviderAction::Port(port) => draft.port = port,
            ProviderAction::SaveCompleted(Ok(provider)) => {
                draft.set_provider(&provider);
                draft.persisted = Some(provider.clone());
                draft.feedback = Some(ProviderFeedback::Saved(provider));
            }
            ProviderAction::SaveCompleted(Err(error)) => {
                draft.feedback = Some(ProviderFeedback::Failed(error));
            }
        }
        Rc::new(draft)
    }
}
