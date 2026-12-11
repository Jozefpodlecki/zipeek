use crate::platform::ai::AiRuntime;
use crate::platform::ai::ai_failure_message;
use zipeek_services::image::ImageService;

use zipeek_core::Word;
use zipeek_exercises::image_questions::{
    ImageQuestion, ImageQuestionMode, candidates_from_dictionary, prepare,
};

use crate::shared::randomness::random_seed;
use zipeek_ai_protocol::image_scene;
use zipeek_services::image_generation;

pub struct GeneratedQuestion {
    pub question: ImageQuestion,
    pub sentence: String,
    pub image_url: String,
}

pub async fn generate(
    words: &[Word],
    mode: ImageQuestionMode,
    api_url: &str,
    image: &ImageService,
    ai_client: &AiRuntime,
    mut progress: impl FnMut(&'static str, usize),
) -> Result<GeneratedQuestion, String> {
    progress("Preparing eligible HSK vocabulary", 0);
    let candidates = candidates_from_dictionary(words);
    let seed = random_seed()?;
    let question = prepare(&candidates, mode, seed)
        .map_err(|error| format!("Cannot prepare visual vocabulary: {error}"))?;
    question.validate().map_err(|error| error.to_string())?;

    let config = ai_client.configuration();
    if config.model.trim().is_empty() {
        return Err(
            "Configure an AI model in Settings before starting Picture Vocabulary".to_owned(),
        );
    }
    progress("Composing a scene with AI", 0);
    let raw = ai_client
        .complete_scene(&config.url, &config.model, image_scene::messages(&question))
        .await
        .map_err(ai_failure_message)?;
    let (sentence, prompt) =
        image_scene::validate_scene(&question, &raw).map_err(|error| error.to_string())?;
    progress("Generating image from the scene", 0);
    let image_url = image_generation::generate(image, api_url, &prompt)
        .await
        .map_err(|error| error.to_string())?;
    Ok(GeneratedQuestion {
        question,
        sentence,
        image_url,
    })
}
