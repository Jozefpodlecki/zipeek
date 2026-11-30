use serde::de::DeserializeOwned;
use serde_json::Value;
use zipeek_ai_protocol::{
    prompts::{
        conversation_practice::{ConversationDraft, ConversationPlan},
        reading_comprehension::{ReadingDraft, ReadingPlan},
        story_builder::{StoryPlan, StorySentences},
    },
    structured_schema::{conversation_draft, reading_draft, story_sentences},
};
use zipeek_exercises::{ai_narrative::NarrativeSettings, sentence_transformation::item_for_seed};

use crate::services::ai::AiRuntime;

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

async fn generate_plan<P: NarrativePlan>(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    plan: P,
    grammar: &str,
) -> Result<GeneratedInstance, String> {
    let raw = ai.complete_exercise_json(
        url,
        model,
        plan.messages(grammar),
        P::schema_name(),
        P::schema(),
        2048,
    )
    .await?;
    if raw.len() > 262_144 {
        return Err("AI passage exceeds the allowed response size".to_owned());
    }
    let draft = serde_json::from_str::<P::Draft>(&raw)
        .map_err(|_| P::invalid_draft_message().to_owned())?;
    plan.build(draft)
}

pub(super) async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    kind: GenerationKind,
    settings: NarrativeSettings,
    available_words: &[String],
    seed: u64,
) -> Result<GeneratedInstance, String> {
    settings.validate().map_err(str::to_owned)?;
    let grammar = item_for_seed(0, settings.grammar_pattern_index)
        .filter(|_| settings.grammar_pattern_index != 0)
        .map(|item| item.target_structure)
        .unwrap_or("natural HSK-level grammar");
    let vocabulary = available_words.iter().take(18).cloned().collect::<Vec<_>>();
    match kind {
        GenerationKind::StoryBuilder => {
            let plan = StoryPlan::new(settings.passage_sentences, &vocabulary)?;
            generate_plan(ai, url, model, plan, grammar).await
        }
        GenerationKind::ReadingComprehension => {
            let plan = ReadingPlan::new(settings.passage_sentences, &vocabulary, seed)?;
            generate_plan(ai, url, model, plan, grammar).await
        }
        GenerationKind::ConversationPractice => {
            let plan = ConversationPlan::new(settings.dialogue_turns, &vocabulary, seed)?;
            generate_plan(ai, url, model, plan, grammar).await
        }
        _ => Err("This exercise is not a narrative generator".to_owned()),
    }
}
