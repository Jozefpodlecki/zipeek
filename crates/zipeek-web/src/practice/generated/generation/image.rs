use crate::platform::ai::ai_failure_message;
use web_sys::console::info_1;
use zipeek_ai_protocol::image_scene::{messages as image_scene_messages, validate_scene};
use zipeek_application::practice::{GenerationRetryPolicy, GenerationTrace, ImageSource};
use zipeek_core::Word;
use zipeek_exercises::image_questions::{
    ImageQuestionMode, ImageVocabularyOptions, candidates_from_dictionary,
    prepare as prepare_image_question,
};
use zipeek_local_tls::IMAGE_URL;
use zipeek_services::image::ImageService;

use crate::platform::ai::AiRuntime;
use crate::settings::PreferencesService;
use zipeek_services::image_generation;

use super::super::{GeneratedImageChoice, GeneratedInstance};

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    image: &ImageService,
    preferences: &PreferencesService,
    words: &[Word],
    seed: u64,
    options: ImageVocabularyOptions,
    policy: GenerationRetryPolicy,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let candidates = candidates_from_dictionary(words);
    info_1(
        &format!(
            "[ai.scene] eligible_visual_words={} requested_choices={} depicted_subjects={}",
            candidates.len(),
            options.choice_count(),
            options.correct_count,
        )
        .into(),
    );
    let preparation = format!(
        "Sampled words: {}; visual candidates: {}; required choices: {}; depicted subjects: {}",
        words.len(),
        candidates.len(),
        options.choice_count(),
        options.correct_count,
    );
    trace.describe_preparation(&preparation);
    let mut generated = None;
    let mut last_error = None;
    for attempt in 0..u64::from(policy.max_attempts()) {
        let attempt_seed = seed.wrapping_add(attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let question =
            prepare_image_question(&candidates, ImageQuestionMode::Grid(options), attempt_seed)
                .map_err(|error| {
                    format!(
                        "{error} ({} visual candidates from {} sampled words; {} choices required)",
                        candidates.len(),
                        words.len(),
                        options.choice_count()
                    )
                })?;
        let vocabulary = question
            .options
            .iter()
            .map(|word| {
                let role = if question.correct_ids.contains(&word.id) {
                    "subject"
                } else {
                    "distractor"
                };
                format!("{} ({}, {role})", word.hanzi, word.english)
            })
            .collect::<Vec<_>>()
            .join(", ");
        trace.describe_preparation(&format!("{preparation}\nVocabulary: {vocabulary}"));
        let messages = image_scene_messages(&question);
        trace.requesting();
        let scene_raw = ai
            .complete_scene(url, model, messages)
            .await
            .map_err(ai_failure_message)?;
        trace.received(&scene_raw);
        match validate_scene(&question, &scene_raw) {
            Ok((scene, prompt)) => {
                info_1(
                    &format!(
                        "[ai.scene] validated attempt={} contract=scene_lines subjects={}",
                        attempt + 1,
                        question.correct_ids.len(),
                    )
                    .into(),
                );
                generated = Some((question, scene, prompt));
                break;
            }
            Err(error) => {
                ai.log_scene_validation((attempt + 1) as u8, &scene_raw, error.category());
                let can_retry = error.retriable();
                if can_retry && attempt + 1 < u64::from(policy.max_attempts()) {
                    trace.record_retry(&error.to_string());
                }
                last_error = Some(error);
                if !can_retry {
                    break;
                }
            }
        }
    }
    let (question, scene, prompt) = generated.ok_or_else(|| {
        last_error.map_or_else(
            || "AI image scene could not be prepared".to_owned(),
            |error| format!("AI scene failed validation: {error}"),
        )
    })?;
    let image_server = preferences.image_server_url();
    trace.image_generation();
    let image_url = image_generation::generate(image, &image_server, &prompt)
        .await
        .map_err(|error| error.to_string())?;
    let image = ImageSource::from_generated_url(image_url, IMAGE_URL)
        .map_err(|error| error.to_string())?;
    Ok(GeneratedInstance::ImageVocabulary {
        choices: question
            .options
            .into_iter()
            .map(|choice| GeneratedImageChoice {
                id: choice.id,
                hanzi: choice.hanzi,
                english: choice.english,
            })
            .collect(),
        correct_ids: question.correct_ids,
        grid_size: options.grid_size,
        image,
        scene,
    })
}
