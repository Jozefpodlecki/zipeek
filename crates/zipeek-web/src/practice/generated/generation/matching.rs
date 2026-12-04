use super::error::GenerationTrace;
use zipeek_ai_protocol::{
    matching::parse_generated_matching, structured_schema::matching as matching_schema,
};

use crate::platform::ai::AiRuntime;

use super::super::GeneratedInstance;

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    count: Option<u8>,
    trace: &mut GenerationTrace,
) -> Result<GeneratedInstance, String> {
    let count = usize::from(count.ok_or("Missing Matching pair count")?);
    if !(2..=7).contains(&count) {
        return Err("Matching requires 2 to 7 pairs".to_owned());
    }
    trace.requesting();
    let raw = ai.complete_exercise_json(
        url,
        model,
        vec![
            serde_json::json!({"role": "system", "content": "Generate accurate educational Mandarin vocabulary. Return only a JSON object with a words array, no Markdown. Each item must have exactly hanzi, pinyin with tone marks, and a concise English meaning. All meanings and words must be unique. Never include IDs or additional fields."}),
            serde_json::json!({"role": "user", "content": format!("Create exactly {count} distinct beginner Mandarin vocabulary pairs, each 1 to 6 Chinese characters. The JSON format is an object with one words array and each word contains exactly hanzi, pinyin and meaning fields. No extra text.")}),
        ],
        "matching",
        matching_schema(),
        768,
    ).await?;
    trace.received(&raw);
    Ok(GeneratedInstance::Matching {
        words: parse_generated_matching(&raw, count)?,
    })
}
