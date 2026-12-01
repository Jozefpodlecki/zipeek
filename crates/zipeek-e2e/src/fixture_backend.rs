use zipeek_ai_core::{
    GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent, GenerationFuture,
    GenerationRequest,
};

pub struct FixtureBackend;

pub fn translation_fixture_english(source: &str) -> Result<String, String> {
    let word = source
        .strip_prefix("我喜欢")
        .and_then(|sentence| sentence.strip_suffix('。'))
        .filter(|word| !word.is_empty())
        .ok_or_else(|| "Unexpected fixture sentence".to_owned())?;
    let english = match word {
        "吃饭" => "eating",
        "学习" => "studying",
        "音乐" => "music",
        word => word,
    };
    Ok(format!("I like {english}."))
}

impl GenerationBackend for FixtureBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            if cancellation.is_cancelled() {
                return Err(GenerationError::Cancelled);
            }
            on_event(GenerationEvent::Content("你好".to_owned()));
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}
