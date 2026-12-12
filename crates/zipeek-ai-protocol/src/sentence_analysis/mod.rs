use serde_json::Value;
pub use zipeek_core::material::{GrammarObservation, SentenceAnalysis, VocabularyObservation};

mod prompt;
mod schema;

pub use schema::json_schema;

pub fn parse(raw: &str, source: &str, direction: &str) -> Result<SentenceAnalysis, String> {
    if !matches!(direction, "zh-en" | "en-zh") || source.trim().is_empty() {
        return Err("Invalid source or translation direction".to_owned());
    }
    if raw.len() > 32_000 {
        return Err("AI analysis exceeds the accepted response size".to_owned());
    }
    let cleaned = raw.trim();

    let unwrapped = cleaned
        .strip_prefix("```json")
        .or_else(|| cleaned.strip_prefix("```"))
        .unwrap_or(cleaned);
    let unwrapped = unwrapped.strip_suffix("```").unwrap_or(unwrapped).trim();
    let candidate = if unwrapped.starts_with('{') && unwrapped.ends_with('}') {
        unwrapped
    } else {
        let start = unwrapped
            .find('{')
            .ok_or("AI response contained no JSON object")?;
        let end = unwrapped
            .rfind('}')
            .ok_or("AI response contained no complete JSON object")?;
        &unwrapped[start..=end]
    };
    let analysis: SentenceAnalysis = serde_json::from_str(candidate)
        .map_err(|error| format!("AI structured analysis JSON was invalid: {error}"))?;
    analysis.validate(source, direction)?;
    Ok(analysis)
}

pub fn repair_messages(
    mut original: Vec<Value>,
    invalid_response: &str,
    validation_error: &str,
) -> Vec<Value> {
    let excerpt: String = invalid_response.chars().take(6000).collect();
    original.push(serde_json::json!({
        "role": "assistant",
        "content": excerpt,
    }));
    original.push(serde_json::json!({
        "role": "user",
        "content": format!(
            "Your previous response failed the required structured-analysis contract: {validation_error}. \
             Return one complete corrected JSON object matching the required schema, with EVERY required key. \
             Do not invent vocabulary, grammatical evidence, pinyin, or linguistic features. \
             All Hanzi and example_fragment values must occur verbatim in the Chinese sentence. \
             Use empty arrays if you cannot reliably provide an observation. No markdown or explanation."
        ),
    }));
    original
}

pub fn messages(source: &str, direction: &str) -> Vec<Value> {
    let target = match direction {
        "zh-en" => "idiomatic English",
        "en-zh" => "idiomatic Simplified Chinese",
        _ => "the target language",
    };
    vec![
        serde_json::json!({"role": "system", "content": prompt::system_prompt(target, direction)}),
        serde_json::json!({"role": "user", "content": source.trim()}),
    ]
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    use super::*;

    fn fixture() -> String {
        serde_json::json!({"translation":"I am going to the library tomorrow.","alternatives":[],"features":[],"nuance":[],"difficulty":"elementary","estimated_hsk":2,"rationale":"Common time expression and a purpose construction.","vocabulary":[{"hanzi":"明天","meaning":"tomorrow","pinyin":"ming2 tian1"}],"grammar":[{"pattern":"要 + verb","explanation":"Plans or intention","example_fragment":"要去"}],"notes":["The time word precedes the verb."]}).to_string()
    }

    #[test]
    fn accepts_bounded_analysis() {
        let value = parse(&fixture(), "我明天要去图书馆。", "zh-en").unwrap();
        assert_eq!(value.estimated_hsk, Some(2));
        assert_eq!(value.grammar.len(), 1);
    }

    #[test]
    fn rejects_unrelated_vocabulary() {
        let invalid = fixture().replace("明天", "苹果");
        assert!(parse(&invalid, "我明天要去图书馆。", "zh-en").is_err());
    }

    #[test]
    fn rejects_non_matching_grammar_evidence() {
        let invalid = fixture().replace("要去", "把字句");
        assert!(parse(&invalid, "我明天要去图书馆。", "zh-en").is_err());
    }

    #[test]
    fn rejects_out_of_range_hsk() {
        let invalid = fixture().replace("\"estimated_hsk\":2", "\"estimated_hsk\":10");
        assert!(parse(&invalid, "我明天要去图书馆。", "zh-en").is_err());
    }

    #[test]
    fn accepts_english_to_chinese_with_chinese_output() {
        let sample = serde_json::json!({"translation":"我明天去图书馆。","alternatives":[],"features":[],"nuance":[],"difficulty":"beginner","estimated_hsk":null,"rationale":"Short common sentence.","vocabulary":[],"grammar":[],"notes":[]}).to_string();
        assert!(parse(&sample, "I will go to the library tomorrow.", "en-zh").is_ok());
    }

    #[test]
    fn accepts_optional_source_insights_and_alternatives() {
        let mut value: Value = serde_json::from_str(&fixture()).unwrap();
        value["alternatives"] = serde_json::json!(["Tomorrow I plan to visit the library."]);
        value["features"] = serde_json::json!(["Intention", "Time expression"]);
        value["nuance"] = serde_json::json!(["The original indicates a planned action."]);
        let parsed = parse(&value.to_string(), "我明天要去图书馆。", "zh-en").unwrap();
        assert_eq!(parsed.alternatives.len(), 1);
        assert_eq!(parsed.features.len(), 2);
    }

    #[test]
    fn rejects_non_chinese_alternatives_for_english_source() {
        let raw = serde_json::json!({
            "translation": "明天去图书馆。", "alternatives": ["Tomorrow at the library"], "features":[], "nuance":[],
            "difficulty": "beginner", "estimated_hsk": null,
            "rationale": "Simple", "vocabulary": [], "grammar": [], "notes": []
        }).to_string();
        assert!(parse(&raw, "I will visit the library tomorrow.", "en-zh").is_err());
    }

    #[test]
    fn extracts_json_after_local_model_preamble() {
        let text = format!(
            "<think>Reasoning withheld</think>\n```json\n{}\n```",
            fixture()
        );
        assert!(parse(&text, "我明天要去图书馆。", "zh-en").is_ok());
    }

    #[test]
    fn repair_messages_include_validation_error_and_bound_reply() {
        let result = repair_messages(
            messages("你好", "zh-en"),
            &"x".repeat(10000),
            "missing grammar evidence",
        );
        assert_eq!(result.len(), 4);
        assert!(
            result[3]["content"]
                .as_str()
                .unwrap()
                .contains("missing grammar evidence")
        );
        assert_eq!(result[2]["content"].as_str().unwrap().len(), 6000);
    }

    #[test]
    fn rejects_unknown_fields() {
        let invalid = fixture().replace("\"notes\":", "\"secret\":true,\"notes\":");
        assert!(parse(&invalid, "我明天要去图书馆。", "zh-en").is_err());
    }
}
