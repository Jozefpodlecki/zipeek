use zipeek_exercises::material::MaterialPlan;

use super::ai_readiness::AiReadiness;
use crate::platform::service_management::ServiceAvailability;
use zipeek_application::practice::MaterialResolution;
use zipeek_exercises::definition::ExternalService;
use zipeek_exercises::practice_draft::PracticeDraft;

pub struct StartEligibility {
    pub can_start: bool,
    pub message: String,
    pub missing_service: Option<ExternalService>,
}

pub fn evaluate(
    draft: &PracticeDraft,
    image_readiness: &ServiceAvailability,
    resolution: &Option<Result<MaterialResolution, String>>,
    exclusions_ready: bool,
    session_blocked: bool,
    ai_readiness: &AiReadiness,
) -> StartEligibility {
    let vocabulary_ready = resolution
        .as_ref()
        .is_some_and(|result| result.as_ref().is_ok_and(MaterialResolution::ready));
    let material = MaterialPlan::from_draft(draft);
    let missing_ai_model = !matches!(ai_readiness, AiReadiness::Ready)
        && material.as_ref().is_ok_and(|plan| plan.requires_text_ai());
    let needs_image = draft
        .active_formats()
        .iter()
        .any(|variant| variant.needs_image())
        || material
            .as_ref()
            .is_ok_and(|plan| plan.requires_preparation_service(ExternalService::ImageGeneration));
    let missing_image = needs_image && *image_readiness != ServiceAvailability::Available;
    let supported = draft.supports_local_vocabulary_session();
    let can_start = !session_blocked
        && !missing_ai_model
        && !missing_image
        && supported
        && (!draft.requires_vocabulary() || exclusions_ready)
        && vocabulary_ready
        && material.is_ok();
    let (message, missing_service) = if session_blocked {
        (
            "Resolve the existing Practice session or saved-session error before starting another."
                .to_owned(),
            None,
        )
    } else if !vocabulary_ready {
        let message = match resolution {
            None => "Resolving selected material...".to_owned(),
            Some(Err(error)) => error.clone(),
            Some(Ok(material)) => material
                .failures
                .first()
                .map(ToString::to_string)
                .unwrap_or_default(),
        };
        (message, None)
    } else if missing_ai_model {
        let message = match ai_readiness {
            AiReadiness::Checking => "Discovering the available local AI model...".to_owned(),
            AiReadiness::Unavailable(error) => {
                format!("A text AI model is required for preparation or answer assessment. {error}")
            }
            AiReadiness::Ready => String::new(),
        };
        (message, Some(ExternalService::AiText))
    } else if missing_image {
        let message = match image_readiness {
            ServiceAvailability::Checking => "Checking the image service for visual exercises...".to_owned(),
            ServiceAvailability::Failed(error) => format!("Visual exercises need a ready image generation service. {error}"),
            _ => "Visual exercises need a ready image generation service. Start it in Image Generation settings and retry.".to_owned(),
        };
        (message, Some(ExternalService::ImageGeneration))
    } else if !supported {
        (
            "Choose a session length and exercises supported by the session host.".to_owned(),
            None,
        )
    } else {
        (
            "Choose valid learning material and exercise settings before starting.".to_owned(),
            None,
        )
    };
    StartEligibility {
        can_start,
        message,
        missing_service,
    }
}
