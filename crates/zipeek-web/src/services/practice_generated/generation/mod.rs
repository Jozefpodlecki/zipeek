mod error;
mod image;
mod matching;
mod narrative;
mod request;
mod translation;
mod vocabulary;

use super::GeneratedInstance;
use crate::pages::practice::vocabulary_exercises::load_words;
use error::GenerationError;
use request::GenerationKind;
use vocabulary::sentence_vocabulary;

pub(crate) use request::{GenerationRequest, GenerationServices};

pub(crate) async fn prepare(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
) -> Result<String, String> {
    generate(request, services)
        .await
        .map_err(|error| error.to_string())
}

async fn generate(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
) -> Result<String, GenerationError> {
    let ai = services.ai_client;
    let config = ai.configuration();
    if config.model.trim().is_empty() {
        return Err(GenerationError::MissingModel);
    }
    let kind = GenerationKind::try_from(request.exercise_id)?;
    let generated = match kind {
        GenerationKind::Matching => {
            matching::generate(ai, &config.url, &config.model, request.matching_pairs)
                .await
                .map_err(GenerationError::Workflow)?
        }
        GenerationKind::StoryBuilder
        | GenerationKind::ReadingComprehension
        | GenerationKind::ConversationPractice => {
            let words = load_words(services.word_queries, request.vocabulary, false)
                .await
                .map_err(GenerationError::Workflow)?;
            let vocabulary = sentence_vocabulary(&words, request.seed)
                .map_err(GenerationError::Workflow)?;
            narrative::generate(
                ai,
                &config.url,
                &config.model,
                kind,
                request.narrative,
                &vocabulary.vocabulary,
                request.seed,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::SentenceTranslation => {
            let words = load_words(services.word_queries, request.vocabulary, false)
                .await
                .map_err(GenerationError::Workflow)?;
            translation::generate(
                ai, &config.url, &config.model, &words, request.seed,
                request.translation_direction, request.translation_ordinal,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::ImageVocabulary => {
            let words = load_words(services.word_queries, request.vocabulary, false)
                .await
                .map_err(GenerationError::Workflow)?;
            image::generate(
                ai, &config.url, &config.model, services.image, services.preferences,
                &words, request.seed, request.image_options,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
    };
    let raw = serde_json::to_string(&generated)?;
    GeneratedInstance::decode(&raw, request.exercise_id)
        .map_err(GenerationError::InvalidOutput)?;
    Ok(raw)
}

#[cfg(test)]
mod tests;
