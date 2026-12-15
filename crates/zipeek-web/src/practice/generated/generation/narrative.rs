use crate::courses::MaterialRepository;
use crate::dictionary::{TextReadingCandidates, resolve_text_readings};
use crate::platform::ai::ai_failure_message;
use zipeek_services::practice::PracticeRepository;
use serde::de::DeserializeOwned;
use serde_json::Value;
use zipeek_ai_protocol::{
    prompts::{
        conversation_practice::{ConversationDraft, ConversationPlan},
        dialogue_response::{DialogueResponseDraft, DialogueResponsePlan},
        reading_comprehension::{ReadingDraft, ReadingPlan},
        story_builder::{StoryPlan, StorySentences},
    },
    structured_schema::{
        conversation_draft, dialogue_response_draft, reading_draft, story_sentences,
    },
};
use zipeek_application::practice::GenerationTrace;
use zipeek_application::practice::GrammarSelection;
use zipeek_exercises::ai_narrative::{NarrativeSettings, is_story_hanzi, valid_story_pinyin};

use crate::platform::ai::AiRuntime;

use super::{super::GeneratedInstance, request::GenerationKind};

trait NarrativePlan {
    type Draft: DeserializeOwned;

    fn messages(&self, grammar: &str) -> Vec<Value>;
    fn schema() -> Value;
    fn schema_name() -> &'static str;
    fn invalid_draft_message() -> &'static str;
    fn build(self, draft: Self::Draft) -> Result<GeneratedInstance, String>;
}

impl NarrativePlan for StoryPlan {
    type Draft = StorySentences;

    fn messages(&self, grammar: &str) -> Vec<Value> {
        StoryPlan::messages(self, grammar)
    }

    fn schema() -> Value {
        story_sentences()
    }

    fn schema_name() -> &'static str {
        "story_sentences"
    }

    fn invalid_draft_message() -> &'static str {
        "Invalid AI story sentences JSON"
    }

    fn build(self, draft: Self::Draft) -> Result<GeneratedInstance, String> {
        Ok(GeneratedInstance::StoryBuilder {
            content: StoryPlan::build(&self, draft)?,
        })
    }
}

impl NarrativePlan for ReadingPlan {
    type Draft = ReadingDraft;

    fn messages(&self, grammar: &str) -> Vec<Value> {
        ReadingPlan::messages(self, grammar)
    }

    fn schema() -> Value {
        reading_draft()
    }

    fn schema_name() -> &'static str {
        "reading_comprehension"
    }

    fn invalid_draft_message() -> &'static str {
        "Invalid AI reading JSON"
    }

    fn build(self, draft: Self::Draft) -> Result<GeneratedInstance, String> {
        Ok(GeneratedInstance::ReadingComprehension {
            content: ReadingPlan::build(&self, draft)?,
        })
    }
}

impl NarrativePlan for ConversationPlan {
    type Draft = ConversationDraft;

    fn messages(&self, grammar: &str) -> Vec<Value> {
        ConversationPlan::messages(self, grammar)
    }

    fn schema() -> Value {
        conversation_draft()
    }

    fn schema_name() -> &'static str {
        "conversation_practice"
    }

    fn invalid_draft_message() -> &'static str {
        "Invalid AI dialogue JSON"
    }

    fn build(self, draft: Self::Draft) -> Result<GeneratedInstance, String> {
        Ok(GeneratedInstance::ConversationPractice {
            content: ConversationPlan::build(&self, draft)?,
        })
    }
}

impl NarrativePlan for DialogueResponsePlan {
    type Draft = DialogueResponseDraft;

    fn messages(&self, grammar: &str) -> Vec<Value> {
        DialogueResponsePlan::messages(self, grammar)
    }
    fn schema() -> Value {
        dialogue_response_draft()
    }
    fn schema_name() -> &'static str {
        "dialogue_response"
    }
    fn invalid_draft_message() -> &'static str {
        "Invalid AI chat exchange JSON"
    }
    fn build(self, draft: Self::Draft) -> Result<GeneratedInstance, String> {
        Ok(GeneratedInstance::DialogueResponse {
            content: DialogueResponsePlan::build(&self, draft)?,
        })
    }
}

async fn generate_plan<P: NarrativePlan>(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    plan: P,
    grammar: &str,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let messages = plan.messages(grammar);
    log::debug!(
        "Practice request schema={} output_budget=4096 prompt_bytes={}",
        P::schema_name(),
        messages
            .iter()
            .filter_map(|message| message["content"].as_str())
            .map(str::len)
            .sum::<usize>()
    );
    trace.requesting();
    let raw = ai
        .complete_exercise_json(url, model, messages, P::schema_name(), P::schema(), 4096)
        .await
        .map_err(|error| {
            trace.request_failed(error.class);
            ai_failure_message(error)
        })?;
    trace.received(&raw);
    if raw.len() > 262_144 {
        return Err("AI passage exceeds the allowed response size".to_owned());
    }
    let draft = serde_json::from_str::<P::Draft>(&raw)
        .map_err(|_| P::invalid_draft_message().to_owned())?;
    plan.build(draft)
}

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    kind: GenerationKind,
    settings: NarrativeSettings,
    patterns: GrammarSelection,
    queries: &MaterialRepository,
    available_words: &[String],
    seed: u64,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    settings.validate().map_err(str::to_owned)?;
    let grammar = if patterns.all() {
        "natural grammar appropriate to the vocabulary".to_owned()
    } else {
        let catalogue = queries
            .grammar_catalogue()
            .await
            .map_err(|error| error.to_string())?;
        let eligible = catalogue
            .iter()
            .filter(|entry| patterns.contains(entry.id))
            .collect::<Vec<_>>();
        if eligible.is_empty() {
            return Err("No eligible grammar focus".to_owned());
        }
        let entry = eligible[(seed % eligible.len() as u64) as usize];
        format!("{}: {}", entry.label, entry.explanation)
    };
    let vocabulary = available_words.iter().take(18).cloned().collect::<Vec<_>>();
    match kind {
        GenerationKind::StoryBuilder => {
            let plan =
                StoryPlan::new(settings.passage_sentences, settings.story_gaps, &vocabulary)?;
            generate_plan(ai, url, model, plan, &grammar, trace).await
        }
        GenerationKind::ReadingComprehension => {
            let plan = ReadingPlan::new(settings.passage_sentences, &vocabulary, seed)?;
            generate_plan(ai, url, model, plan, &grammar, trace).await
        }
        GenerationKind::DialogueResponse => {
            let plan = DialogueResponsePlan::new(settings.chat_choices, &vocabulary, seed)?;
            generate_plan(ai, url, model, plan, &grammar, trace).await
        }
        GenerationKind::ConversationPractice => {
            let plan = ConversationPlan::new(settings.dialogue_turns, &vocabulary, seed)?;
            generate_plan(ai, url, model, plan, &grammar, trace).await
        }
        _ => Err("This exercise is not a narrative generator".to_owned()),
    }
}

fn passage_reading(text: &str, candidates: &TextReadingCandidates) -> String {
    let syllables: Option<Vec<String>> = resolve_text_readings(text, candidates)
        .into_iter()
        .filter(|glyph| is_story_hanzi(glyph.character))
        .map(|glyph| glyph.pinyin)
        .collect();
    let reading = syllables.map(|parts| parts.join(" ")).unwrap_or_default();
    if valid_story_pinyin(text, &reading) {
        reading
    } else {
        String::new()
    }
}

pub async fn enrich_readings(instance: &mut GeneratedInstance, repository: &PracticeRepository) {
    let sentences = match instance {
        GeneratedInstance::StoryBuilder { content } => content
            .sentences
            .iter()
            .enumerate()
            .map(|(index, sentence)| {
                match content
                    .gaps
                    .iter()
                    .find(|gap| usize::from(gap.sentence_index) == index)
                {
                    Some(gap) => sentence.replacen("____", &gap.answer, 1),
                    None => sentence.clone(),
                }
            })
            .collect::<Vec<_>>(),
        GeneratedInstance::ReadingComprehension { content } => content.sentences.clone(),
        GeneratedInstance::DialogueResponse { content } => vec![content.speaker_text.clone()],
        GeneratedInstance::ConversationPractice { content } => content
            .turns
            .iter()
            .map(|turn| turn.speaker_text.clone())
            .collect(),
        _ => return,
    };
    let candidates = match repository
        .text_reading_candidates(&sentences.join("\n"))
        .await
    {
        Ok(candidates) => candidates,
        Err(error) => {
            log::warn!("Narrative pronunciation unavailable: {error}");
            return;
        }
    };
    let readings = sentences
        .iter()
        .map(|text| passage_reading(text, &candidates));
    match instance {
        GeneratedInstance::StoryBuilder { content } => {
            content.sentence_pinyin = readings.collect();
        }
        GeneratedInstance::ReadingComprehension { content } => {
            content.sentence_pinyin = readings.collect();
        }
        GeneratedInstance::DialogueResponse { content } => {
            content.speaker_pinyin = readings
                .collect::<Vec<_>>()
                .into_iter()
                .next()
                .unwrap_or_default();
        }
        GeneratedInstance::ConversationPractice { content } => {
            for (turn, reading) in content.turns.iter_mut().zip(readings) {
                turn.speaker_pinyin = reading;
            }
        }
        _ => {}
    }
}
