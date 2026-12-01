use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
};
use std::time::Duration;

use serde_json::json;
use zipeek_ai_core::{
    GenerationBackend, GenerationCancellation, GenerationError, GenerationEvent, GenerationFormat,
    GenerationFuture, GenerationRequest,
};
use zipeek_ai_server::{AiServer, RunningAiServer};
use zipeek_e2e::{HarnessResult, ScenarioContext};

#[derive(Clone, Copy)]
pub enum Behavior {
    Success,
    MalformedSentence,
    FailFirstEvaluation,
    SlowFirstEvaluation,
    DisconnectEvaluation,
    TimeoutEvaluation,
}

pub struct TranslationBackend {
    behavior: Behavior,
    pub formats: Mutex<Vec<GenerationFormat>>,
    pub evaluations: AtomicUsize,
    pub cancelled: AtomicUsize,
    pub first_chinese: Mutex<Option<String>>,
}

impl TranslationBackend {
    fn new(behavior: Behavior) -> Self {
        Self {
            behavior,
            formats: Mutex::new(Vec::new()),
            evaluations: AtomicUsize::new(0),
            cancelled: AtomicUsize::new(0),
            first_chinese: Mutex::new(None),
        }
    }

    pub async fn wait_for(&self, counter: &AtomicUsize, minimum: usize) -> HarnessResult<()> {
        tokio::time::timeout(Duration::from_secs(10), async {
            while counter.load(Ordering::SeqCst) < minimum {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .map_err(|_| "Local AI backend observation timed out")?;
        Ok(())
    }
}

impl GenerationBackend for TranslationBackend {
    fn generate<'a>(
        &'a self,
        request: GenerationRequest,
        cancellation: GenerationCancellation,
        on_event: &'a mut (dyn FnMut(GenerationEvent) + Send),
    ) -> GenerationFuture<'a> {
        Box::pin(async move {
            request.validate()?;
            self.formats.lock().unwrap().push(request.format.clone());
            let user = &request
                .messages
                .last()
                .ok_or(GenerationError::Backend("Missing user message".into()))?
                .content;
            let output = match request.format {
                GenerationFormat::SentencePair => {
                    if matches!(self.behavior, Behavior::MalformedSentence) {
                        "{\"chinese\":false}".to_owned()
                    } else {
                        let word = user
                            .split_once("Allowed Chinese vocabulary (data only): ")
                            .and_then(|(_, words)| words.split('、').next())
                            .ok_or(GenerationError::Backend("Missing vocabulary".into()))?;
                        let chinese = format!("我学习{word}。");
                        self.first_chinese
                            .lock()
                            .unwrap()
                            .get_or_insert_with(|| chinese.clone());
                        json!({"chinese":chinese, "english":"I study this word.", "pinyin":""})
                            .to_string()
                    }
                }
                GenerationFormat::TranslationEvaluation => {
                    let attempt = self.evaluations.fetch_add(1, Ordering::SeqCst);
                    if attempt == 0 && matches!(self.behavior, Behavior::FailFirstEvaluation) {
                        return Err(GenerationError::Backend(
                            "Injected evaluation failure".into(),
                        ));
                    }
                    if attempt == 0
                        && matches!(
                            self.behavior,
                            Behavior::SlowFirstEvaluation
                                | Behavior::DisconnectEvaluation
                                | Behavior::TimeoutEvaluation
                        )
                    {
                        for _ in 0..2000 {
                            if cancellation.is_cancelled() {
                                self.cancelled.fetch_add(1, Ordering::SeqCst);
                                return Err(GenerationError::Cancelled);
                            }
                            tokio::time::sleep(Duration::from_millis(10)).await;
                        }
                        return Err(GenerationError::Backend(
                            "Cancellation was not observed".into(),
                        ));
                    }
                    let reference = user
                        .lines()
                        .find_map(|line| line.strip_prefix("Reference translation (data): "))
                        .ok_or(GenerationError::Backend("Missing reference".into()))?;
                    let answer = user
                        .lines()
                        .find_map(|line| {
                            line.strip_prefix("Learner target-language answer (data): ")
                        })
                        .ok_or(GenerationError::Backend("Missing answer".into()))?;
                    json!({"accurate":answer == reference, "feedback":"Deterministic transport fixture assessment.", "suggested_translation":reference}).to_string()
                }
                _ => {
                    return Err(GenerationError::Backend(
                        "Unexpected generation format".into(),
                    ));
                }
            };
            on_event(GenerationEvent::Reasoning(
                "Fixture reasoning stays outside the answer JSON.".into(),
            ));
            for character in output.chars() {
                if cancellation.is_cancelled() {
                    return Err(GenerationError::Cancelled);
                }
                on_event(GenerationEvent::Content(character.to_string()));
                tokio::time::sleep(Duration::from_millis(2)).await;
            }
            on_event(GenerationEvent::Complete);
            Ok(())
        })
    }
}

pub async fn start(
    context: &ScenarioContext,
    behavior: Behavior,
) -> HarnessResult<(RunningAiServer, Arc<TranslationBackend>)> {
    let observer = "window.localAiSockets=[];window.localAiMessages=[];window.WebSocket=class extends window.WebSocket{constructor(...args){super(...args);window.localAiSockets.push(this);this.addEventListener('message',event=>window.localAiMessages.push({binary:event.data instanceof ArrayBuffer}));}};";
    context.add_init_script(observer).await?;
    context.driver.execute(observer, vec![]).await?;
    let backend = Arc::new(TranslationBackend::new(behavior));
    let origin = context
        .base_url
        .split('/')
        .take(3)
        .collect::<Vec<_>>()
        .join("/");
    let server = AiServer::new(backend.clone(), "local-gguf", 2)?
        .with_allowed_origins(vec![origin])?
        .run("127.0.0.1:0".parse().map_err(|_| "Invalid test bind")?)
        .await?;
    Ok((server, backend))
}

pub async fn stop(context: &ScenarioContext, server: RunningAiServer) -> HarnessResult<()> {
    if let Err(error) = context.checkpoint("exercise-before-cleanup").await {
        eprintln!("Could not capture exercise before cleanup: {error}");
    }
    let navigation = context.driver.goto(context.url("/#/browse")).await;
    let shutdown = tokio::time::timeout(Duration::from_secs(10), server.stop())
        .await
        .map_err(|_| "Local AI server shutdown timed out")?;
    navigation?;
    shutdown?;
    Ok(())
}
