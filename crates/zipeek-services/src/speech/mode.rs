use serde::Deserialize;

pub const E2E_SETTINGS_KEY: &str = "zipeek.e2e.settings.v1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpeechMode {
    #[default]
    Browser,
    Silent,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(deny_unknown_fields)]
struct E2eSettings {
    speech: Option<String>,
}

impl SpeechMode {
    pub fn from_settings(settings: Option<&str>, e2e_build: bool) -> Self {
        if !e2e_build {
            return Self::Browser;
        }
        let parsed = settings.and_then(|value| serde_json::from_str::<E2eSettings>(value).ok());
        match parsed.and_then(|settings| settings.speech) {
            Some(value) if value == "silent" => Self::Silent,
            _ => Self::Browser,
        }
    }
}
