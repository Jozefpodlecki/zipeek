use zipeek_ai_protocol::sentence_analysis::SentenceAnalysis;

#[derive(Clone, Copy)]
pub enum TranslationTask {
    SentencePair,
    Evaluation,
}

#[derive(Clone)]
pub struct AiConfiguration {
    pub url: String,
    pub model: String,
    pub key_present: bool,
}

#[derive(Clone, Debug)]
pub struct TranslationOutcome {
    pub text: String,
    pub analysis: Option<SentenceAnalysis>,
    pub warning: Option<String>,
}

#[derive(Clone, serde::Deserialize)]
pub struct AiConnectionTrace {
    pub model: String,
    pub messages: Vec<AiTraceMessage>,
    pub reply: String,
    pub truncated: bool,
}

#[derive(Clone, serde::Deserialize)]
pub struct AiTraceMessage {
    pub role: String,
    pub content: String,
}
