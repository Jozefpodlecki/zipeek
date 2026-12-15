use super::ai_readiness::AiReadiness;
use crate::app::exercise_is_selectable;
use zipeek_services::dictionary::Database;
use crate::platform::service_management::ServiceAvailability;
use zipeek_application::practice::MaterialResolution;
use zipeek_exercises::definition::ExternalService;
use zipeek_application::practice::session::SessionRequirements;
use zipeek_exercises::practice_draft::PracticeDraft;

pub enum StartEligibility {
    Ready,
    Pending(&'static str),
    Blocked {
        message: String,
        missing_service: Option<ExternalService>,
    },
}

impl StartEligibility {
    fn blocked(message: impl Into<String>, missing_service: Option<ExternalService>) -> Self {
        Self::Blocked { message: message.into(), missing_service }
    }

    pub fn can_start(&self) -> bool {
        matches!(self, Self::Ready)
    }

    pub fn pending_label(&self) -> Option<&'static str> {
        match self {
            Self::Pending(label) => Some(*label),
            _ => None,
        }
    }

    pub fn message(&self) -> Option<&str> {
        match self {
            Self::Blocked { message, .. } => Some(message),
            _ => None,
        }
    }

    pub fn missing_service(&self) -> Option<ExternalService> {
        match self {
            Self::Blocked { missing_service, .. } => *missing_service,
            _ => None,
        }
    }

    pub fn with_speech(self, required: bool, status: &Option<Result<(), String>>) -> Self {
        if !self.can_start() || !required {
            return self;
        }
        match status {
            None => Self::Pending("Checking speech readiness"),
            Some(Err(error)) => Self::blocked(error.clone(), None),
            Some(Ok(())) => Self::Ready,
        }
    }
}

pub fn evaluate(
    database: &Database,
    draft: &PracticeDraft,
    advanced: bool,
    image_readiness: &ServiceAvailability,
    resolution: &Option<Result<MaterialResolution, String>>,
    exclusions_ready: bool,
    session_blocked: bool,
    ai_readiness: &AiReadiness,
) -> StartEligibility {
    use StartEligibility::{Pending, Ready};

    if session_blocked {
        return StartEligibility::blocked(
            "Resolve the existing Practice session or saved-session error before starting another.",
            None,
        );
    }
    if let Some(exercise) = draft.exercise_ids.iter().find(|id| !exercise_is_selectable(database, id, advanced)) {
        return StartEligibility::blocked(
            format!("Exercise {exercise} is not available in the selected Practice mode or product."),
            None,
        );
    }
    match resolution {
        None => return Pending("Resolving selected material"),
        Some(Err(error)) => return StartEligibility::blocked(error.clone(), None),
        Some(Ok(material)) => {
            if let Some(error) = material.failures.first() {
                return StartEligibility::blocked(error.to_string(), None);
            }
        }
    }
    let requirements = match SessionRequirements::for_draft(draft, database.exercise_definitions()) {
        Ok(requirements) => requirements,
        Err(error) => return StartEligibility::blocked(error.to_string(), None),
    };
    if requirements.text_ai {
        match ai_readiness {
            AiReadiness::Checking => return Pending("Checking AI model readiness"),
            AiReadiness::Unavailable(error) => return StartEligibility::blocked(
                format!("A text AI model is required for preparation or answer assessment. {error}"),
                Some(ExternalService::AiText),
            ),
            AiReadiness::Ready => {}
        }
    }
    if requirements.image_generation {
        match image_readiness {
            ServiceAvailability::Available => {}
            ServiceAvailability::Checking => return Pending("Checking image service readiness"),
            ServiceAvailability::Failed(error) => return StartEligibility::blocked(
                format!("Visual exercises need a ready image generation service. {error}"),
                Some(ExternalService::ImageGeneration),
            ),
            _ => return StartEligibility::blocked(
                "Visual exercises need a ready image generation service. Start it in Image Generation settings and retry.",
                Some(ExternalService::ImageGeneration),
            ),
        }
    }
    if !draft.supports_local_vocabulary_session() {
        return StartEligibility::blocked("Choose a session length and exercises supported by the session host.", None);
    }
    if draft.requires_vocabulary() && !exclusions_ready {
        return StartEligibility::blocked("Choose valid learning material and exercise settings before starting.", None);
    }
    Ready
}
