use zipeek_exercises::material::MaterialPlan;

use super::ai_readiness::AiReadiness;
use crate::platform::service_management::ServiceAvailability;
use zipeek_core::practice::ExerciseVariant;
use zipeek_exercises::definition::ExternalService;
use zipeek_exercises::practice_draft::{PracticeDraft, VocabularySource};

use crate::word_sets;
use crate::word_sets::UserWordSet;

pub fn needs_local_tts(variants: &[ExerciseVariant]) -> bool {
    variants.iter().any(|variant| {
        matches!(
            variant,
            ExerciseVariant::MatchingAudioHanzi | ExerciseVariant::MatchingAudioMeaning
        )
    })
}

pub struct StartEligibility {
    pub can_start: bool,
    pub message: String,
    pub missing_service: Option<ExternalService>,
}

pub fn evaluate(
    draft: &PracticeDraft,
    image_readiness: &ServiceAvailability,
    personal_sets: &Result<Vec<UserWordSet>, String>,
    exclusions_ready: bool,
    snapshot_valid: bool,
    review_count: Option<usize>,
    session_blocked: bool,
    ai_readiness: &AiReadiness,
    sentence_ready: bool,
) -> StartEligibility {
    let dictionary_filters_valid = match &draft.vocabulary {
        VocabularySource::Dictionary(filters) => {
            !filters.hsk.is_empty()
                || !filters.categories.is_empty()
                || !filters.parts_of_speech.is_empty()
        }
        VocabularySource::PersonalSet { .. }
        | VocabularySource::RecallReview
        | VocabularySource::AcquiredSet(_) => true,
    };
    let vocabulary_ready = !draft.requires_vocabulary()
        || match &draft.vocabulary {
            VocabularySource::PersonalSet { reference } => personal_sets
                .as_ref()
                .ok()
                .and_then(|sets| word_sets::practice_snapshot(sets, reference).ok().flatten())
                .is_some_and(|ids| ids.len() >= word_sets::MIN_PRACTICE_WORDS),
            VocabularySource::AcquiredSet(_) => true,
            VocabularySource::Dictionary(_) => dictionary_filters_valid,
            VocabularySource::RecallReview => {
                review_count.is_some_and(|count| count >= word_sets::MIN_PRACTICE_WORDS)
            }
        };
    let material = MaterialPlan::from_draft(draft);
    let missing_ai_model = !matches!(ai_readiness, AiReadiness::Ready)
        && material.as_ref().is_ok_and(|plan| plan.requires_text_ai());
    let needs_image = material
        .as_ref()
        .is_ok_and(|plan| plan.requires_preparation_service(ExternalService::ImageGeneration));
    let missing_image = needs_image && *image_readiness != ServiceAvailability::Available;
    let supported = draft.supports_local_vocabulary_session();
    let review_exercises_valid = !draft.requires_vocabulary()
        || !matches!(draft.vocabulary, VocabularySource::RecallReview)
        || draft.supports_recall_review();
    let acquired_exercises_valid = !matches!(draft.vocabulary, VocabularySource::AcquiredSet(_))
        || draft.supports_recall_review();
    let can_start = !session_blocked
        && acquired_exercises_valid
        && review_exercises_valid
        && !missing_ai_model
        && !missing_image
        && supported
        && (!draft.requires_vocabulary() || (exclusions_ready && snapshot_valid))
        && vocabulary_ready
        && sentence_ready
        && material.is_ok()
        && draft.validate().is_ok();
    let (message, missing_service) = if session_blocked {
        (
            "Resolve the existing Practice session or saved-session error before starting another."
                .to_owned(),
            None,
        )
    } else if !sentence_ready {
        (
            "Choose an available, nonempty Sentence Set or all saved sentences.".to_owned(),
            None,
        )
    } else if !acquired_exercises_valid {
        (
            "Acquired vocabulary supports local Matching and Multiple Choice in this checkpoint."
                .to_owned(),
            None,
        )
    } else if !review_exercises_valid {
        ("Recall review supports Multiple Choice and dictionary-based Matching. Choose those exercises or change vocabulary source.".to_owned(), None)
    } else if matches!(draft.vocabulary, VocabularySource::RecallReview) && !vocabulary_ready {
        (
            format!(
                "Recall review requires current analysis and at least {} vocabulary entries with unresolved recall mistakes.",
                word_sets::MIN_PRACTICE_WORDS
            ),
            None,
        )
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
            ServiceAvailability::Checking => "Checking the image service for Picture vocabulary...".to_owned(),
            ServiceAvailability::Failed(error) => format!("Picture vocabulary needs a ready image generation service. {error}"),
            _ => "Picture vocabulary needs a ready image generation service. Start it in Image Generation settings and retry.".to_owned(),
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
