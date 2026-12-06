use super::error::GenerationTrace;
use zipeek_ai_protocol::{
    matching::{parse_generated_matching, validate_matching_words},
    structured_schema::matching as matching_schema,
};

use crate::dictionary::resolve_segment_readings;
use crate::platform::ai::AiRuntime;
use crate::practice::PracticeRepository;
use zipeek_exercises::ai_narrative::valid_story_pinyin;

use super::super::GeneratedInstance;

pub async fn generate(
    ai: &AiRuntime,
    url: &str,
    model: &str,
    repository: &PracticeRepository,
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
            serde_json::json!({"role": "system", "content": "Generate accurate educational Mandarin vocabulary. Return only a JSON object with a words array, no Markdown. Each item must have exactly hanzi and a concise English meaning. All meanings and words must be unique. Never include IDs or additional fields."}),
            serde_json::json!({"role": "user", "content": format!("Create exactly {count} distinct beginner Mandarin vocabulary pairs, each 1 to 6 Chinese characters. The JSON format is an object with one words array and each word contains exactly hanzi and meaning fields. No extra text.")}),
        ],
        "matching",
        matching_schema(),
        768,
    ).await?;
    trace.received(&raw);
    let mut words = parse_generated_matching(&raw, count)?;
    let text = words
        .iter()
        .map(|word| word.hanzi.as_str())
        .collect::<Vec<_>>()
        .join("\n");
    let candidates = repository
        .text_reading_candidates(&text)
        .await
        .map_err(|error| error.to_string())?;
    for word in &mut words {
        let readings: Option<Vec<_>> = resolve_segment_readings(&word.hanzi, &candidates)
            .into_iter()
            .collect();
        word.pinyin = readings.map(|parts| parts.join(" ")).unwrap_or_default();
        if !valid_story_pinyin(&word.hanzi, &word.pinyin) {
            return Err(format!(
                "No unambiguous dictionary reading for {}",
                word.hanzi
            ));
        }
    }
    validate_matching_words(&words)?;
    Ok(GeneratedInstance::Matching { words })
}
