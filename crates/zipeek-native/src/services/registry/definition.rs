use std::{net::SocketAddr, time::Duration};

use super::ServiceError;
use zipeek_local_tls::service::ServiceKind;
use zipeek_local_tls::{AI_URL, IMAGE_URL, SPEECH_URL};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
const SPEECH_STARTUP_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum ServiceKey {
    Ai,
    Image,
    Speech,
}

struct ServiceDefinition {
    label: &'static str,
    binary: &'static str,
    override_variable: &'static str,
}

impl ServiceKey {
    pub const ALL: [Self; 3] = [Self::Ai, Self::Image, Self::Speech];

    pub fn parse(value: &str) -> Result<Self, ServiceError> {
        match value {
            "ai" => Ok(Self::Ai),
            "image" => Ok(Self::Image),
            "speech" => Ok(Self::Speech),
            _ => Err(ServiceError::UnknownService(format!(
                "Unknown service '{value}'. Expected 'ai', 'image' or 'speech'."
            ))),
        }
    }

    const fn definition(self) -> ServiceDefinition {
        match self {
            Self::Ai => ServiceDefinition {
                label: "Language AI (mistral.rs)",
                binary: "zipeek-ai-server",
                override_variable: "ZIPEEK_TAURI_AI_SERVER_EXE",
            },
            Self::Image => ServiceDefinition {
                label: "Image generation server",
                binary: "zipeek-image-server",
                override_variable: "ZIPEEK_TAURI_IMAGE_SERVER_EXE",
            },
            Self::Speech => ServiceDefinition {
                label: "Speech (TTS, STT and Live STT)",
                binary: "zipeek-tts-stt",
                override_variable: "ZIPEEK_TAURI_SPEECH_SERVER_EXE",
            },
        }
    }

    pub(super) const fn index(self) -> usize {
        match self {
            Self::Ai => 0,
            Self::Image => 1,
            Self::Speech => 2,
        }
    }

    pub const fn kind(self) -> ServiceKind {
        match self {
            Self::Ai => ServiceKind::Ai,
            Self::Image => ServiceKind::Image,
            Self::Speech => ServiceKind::Speech,
        }
    }

    pub const fn name(self) -> &'static str {
        self.kind().name()
    }

    pub const fn label(self) -> &'static str {
        self.definition().label
    }

    pub const fn binary(self) -> &'static str {
        self.definition().binary
    }

    pub const fn override_variable(self) -> &'static str {
        self.definition().override_variable
    }

    pub fn address(self) -> SocketAddr {
        SocketAddr::from(([127, 0, 0, 1], self.kind().port()))
    }

    pub const fn endpoint(self) -> &'static str {
        match self {
            Self::Ai => AI_URL,
            Self::Image => IMAGE_URL,
            Self::Speech => SPEECH_URL,
        }
    }

    pub const fn startup_timeout(self) -> Duration {
        match self {
            Self::Ai | Self::Speech => SPEECH_STARTUP_TIMEOUT,
            Self::Image => STARTUP_TIMEOUT,
        }
    }
}

