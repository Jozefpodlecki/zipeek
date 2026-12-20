mod image;
mod narrative;
mod phrase;
mod request;
mod saved;
mod transformation;
mod translation;

use super::GeneratedInstance;
use request::GenerationKind;
use zipeek_application::practice::*;

pub use request::{GenerationRequest, GenerationServices};

pub async fn prepare(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
) -> Result<String, GenerationError> {
    let policy = GenerationRetryPolicy::new(
        services
            .preferences
            .read_checked()
            .map_err(GenerationError::Workflow)?
            .generation_retries(),
    );

    if request.exercise_id == "image-vocabulary"
        || (request.exercise_id == "sentence-transformation" && request.saved_sentences.is_some())
    {
        return prepare_once(request, services, policy).await;
    }
    policy.run(|| prepare_once(request.clone(), services, policy)).await
}

async fn prepare_once(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
    policy: GenerationRetryPolicy,
) -> Result<String, GenerationError> {
    let mut trace = GenerationTrace::new(
        services.ai_client.configuration().model,
        services.ai_client.api_key_for_request(),
    );
    generate(request, services, policy, &mut trace)
        .await
        .map_err(|error| GenerationError::Diagnosed(Box::new(trace.failure(error))))
}

async fn generate(
    request: GenerationRequest<'_>,
    services: GenerationServices<'_>,
    policy: GenerationRetryPolicy,
    trace: &mut GenerationTrace,
) -> Result<String, GenerationError> {
    let ai = services.ai_client;
    let config = ai.configuration();
    let local_translation =
        request.exercise_id == "sentence-translation" && request.saved_sentences.is_some();
    if !local_translation && config.model.trim().is_empty() {
        return Err(GenerationError::MissingModel);
    }
    let kind = GenerationKind::try_from(request.exercise_id)?;
    let mut generated = match kind {
        GenerationKind::StoryBuilder
        | GenerationKind::ReadingComprehension
        | GenerationKind::ConversationPractice
        | GenerationKind::DialogueResponse => {
            let words = services.practice.load_words(request.vocabulary, false, Some(request.seed))
                .await
                .map_err(|error| GenerationError::Workflow(error.to_string()))?;
            let vocabulary =
                sentence_vocabulary(&words, request.seed).map_err(GenerationError::Workflow)?;
            narrative::generate(
                ai,
                &config.url,
                &config.model,
                kind,
                request.narrative,
                request.narrative_patterns,
                services.courses,
                &vocabulary.vocabulary,
                request.seed,
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::SentenceTransformation if request.saved_sentences.is_some() => {
            saved::transformation(
                request.saved_sentences.unwrap_or_default(),
                ai,
                request.seed,
                request.transformation_pattern,
                services.courses,
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::SentenceTransformation => {
            let words = services.practice.load_words(request.vocabulary, false, Some(request.seed))
                .await
                .map_err(|error| GenerationError::Workflow(error.to_string()))?;
            let vocabulary =
                sentence_vocabulary(&words, request.seed).map_err(GenerationError::Workflow)?;
            let metadata = vocabulary
                .vocabulary
                .iter()
                .filter_map(|text| {
                    words
                        .iter()
                        .find(|word| &word.simplified == text)
                        .map(|word| {
                            serde_json::json!({
                                "hanzi": word.simplified, "pinyin": word.pinyin,
                                "hsk2": word.hsk2_level.map(|level| level.as_i32()),
                                "hsk3": word.hsk3_level.map(|level| level.as_i32()),
                            })
                        })
                })
                .collect::<Vec<_>>();
            transformation::generate(
                ai,
                &config.url,
                &config.model,
                &vocabulary.vocabulary,
                &metadata,
                request.seed,
                request.transformation_pattern,
                services.courses,
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::PhraseBuilder => {
            let words = services.practice.load_words(request.vocabulary, false, Some(request.seed))
                .await
                .map_err(|error| GenerationError::Workflow(error.to_string()))?;
            phrase::generate(
                ai,
                &config.url,
                &config.model,
                services.practice,
                &words,
                request.seed,
                request.phrase_options,
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::SentenceBuilder => {
            let words = services.practice.load_words(request.vocabulary, false, Some(request.seed))
                .await.map_err(|error| GenerationError::Workflow(error.to_string()))?;
            let instance = translation::generate(ai, &config.url, &config.model, services.practice,
                &words, request.seed, "en-to-zh", 0, false, trace)
                .await.map_err(GenerationError::Workflow)?;
            let GeneratedInstance::SentenceTranslation { sentence, .. } = instance else {
                return Err(GenerationError::Workflow("Expected generated sentence".into()));
            };
            let content = zipeek_exercises::sentence_builder::BuilderChallenge::from_segments(
                sentence.chinese, sentence.english, sentence.pinyin, sentence.solution,
                "Arrange the Chinese tiles to match the meaning.".into(), request.seed,
            ).map_err(|error| GenerationError::Workflow(format!("Invalid Builder challenge: {error:?}")))?;
            GeneratedInstance::SentenceBuilder { content }
        }
        GenerationKind::SentenceTranslation if request.saved_sentences.is_some() => {
            prepare_saved_translation(
                request.saved_sentences.unwrap_or_default(),
                request.seed,
                request.translation_direction,
                request.translation_ordinal,
            )
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::SentenceTranslation => {
            let words = services.practice.load_words(request.vocabulary, false, Some(request.seed))
                .await
                .map_err(|error| GenerationError::Workflow(error.to_string()))?;
            translation::generate(
                ai,
                &config.url,
                &config.model,
                services.practice,
                &words,
                request.seed,
                request.translation_direction,
                request.translation_ordinal,
                wants_contextual_scene(services.preferences.read().illustrations, request.seed),
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
        GenerationKind::ImageVocabulary => {
            let selection=zipeek_services::practice::VocabularySelection::from_query(request.vocabulary)
                .map_err(|error|GenerationError::Workflow(error.to_string()))?;
            let words = selection.quiz_candidates(services.practice,request.seed,true).await
                .map_err(|error| GenerationError::Workflow(error.to_string()))?;
            image::generate(
                ai,
                &config.url,
                &config.model,
                services.image,
                services.preferences,
                &words.into_iter().map(|word|word.into_visual_word()).collect::<Vec<_>>(),
                request.seed,
                request.image_options,
                policy,
                trace,
            )
            .await
            .map_err(GenerationError::Workflow)?
        }
    };
    narrative::enrich_readings(&mut generated, services.practice).await;
    transformation::enrich_readings(&mut generated, services.practice).await;
    let raw = serde_json::to_string(&generated)?;
    GeneratedInstance::decode(&raw, request.exercise_id).map_err(GenerationError::InvalidOutput)?;
    Ok(raw)
}
