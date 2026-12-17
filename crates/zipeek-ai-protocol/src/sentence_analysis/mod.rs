pub use zipeek_core::material::{GrammarObservation, SentenceAnalysis, VocabularyObservation};
mod schema;
pub mod mandarin;
pub use schema::json_schema;

#[cfg(test)]
mod tests {
    use super::mandarin::*;
    use serde_json::{Value, json};
    fn fixture() -> Value { serde_json::from_str(r#"{"alternatives": ["Despite the committee\u2019s approval of the proposal, the project must be delayed until next year unless the budget is finalized before year-end."], "features": ["Concession", "Conditional", "Formal register"], "nuance": ["\u5c3d\u7ba1...\u4f46 expresses concession; \u5982\u679c...\u5c31 introduces the condition and consequence."], "rationale": "A compound sentence with a concessive subordinate clause, a budget condition, and an obligation expressed by \u4e0d\u5f97\u4e0d.", "vocabulary": [{"meaning": {"language_code": "eng", "text": "although"}, "span": {"start": 0, "end": 2}, "form_position": 0, "surface_text": "\u5c3d\u7ba1", "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "jin3 guan3"}, "lexical_reference": null}, {"meaning": {"language_code": "eng", "text": "budget"}, "span": {"start": 18, "end": 20}, "form_position": 0, "surface_text": "\u9884\u7b97", "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "yu4 suan4"}, "lexical_reference": null}, {"meaning": {"language_code": "eng", "text": "postpone"}, "span": {"start": 35, "end": 37}, "form_position": 0, "surface_text": "\u63a8\u8fdf", "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "tui1 chi2"}, "lexical_reference": null}], "grammar": [{"pattern": "\u5c3d\u7ba1...\u4f46...", "explanation": {"language_code": "eng", "text": "Concessive structure contrasting approval with a remaining condition."}, "example_fragment": "\u5c3d\u7ba1\u59d4\u5458\u4f1a\u5df2\u7ecf\u6279\u51c6\u4e86\u8fd9\u9879\u63d0\u6848\uff0c\u4f46", "span": {"start": 0, "end": 16}, "form_position": 0}, {"pattern": "\u5982\u679c...\u5c31...", "explanation": {"language_code": "eng", "text": "Conditional consequence of delayed funding."}, "example_fragment": "\u5982\u679c\u9884\u7b97\u5728\u5e74\u5e95\u524d\u4ecd\u672a\u843d\u5b9e", "span": {"start": 16, "end": 28}, "form_position": 0}], "notes": ["\u4e0d\u5f97\u4e0d signals necessity rather than preference."], "translations": [{"language_code": "eng", "kind": "natural", "text": "Although the committee has approved the proposal, the project will have to be postponed until next year if the budget is not secured by year-end."}], "pronunciations": [], "proficiency": [{"framework_code": "hsk3", "level_code": "6"}]}"#).unwrap() }
    fn source() -> &'static str { "\u{5c3d}\u{7ba1}\u{59d4}\u{5458}\u{4f1a}\u{5df2}\u{7ecf}\u{6279}\u{51c6}\u{4e86}\u{8fd9}\u{9879}\u{63d0}\u{6848}\u{ff0c}\u{4f46}\u{5982}\u{679c}\u{9884}\u{7b97}\u{5728}\u{5e74}\u{5e95}\u{524d}\u{4ecd}\u{672a}\u{843d}\u{5b9e}\u{ff0c}\u{9879}\u{76ee}\u{5c31}\u{4e0d}\u{5f97}\u{4e0d}\u{63a8}\u{8fdf}\u{5230}\u{660e}\u{5e74}\u{3002}" }
    #[test]
    fn grounded_current_contract_is_accepted_and_substring_mismatch_is_rejected() {
        let value = fixture();
        assert!(parse(&value.to_string(), source(), "zh-en").is_ok());
        let mut invalid = value.clone(); invalid["vocabulary"][0]["surface_text"] = json!("wrong");
        assert!(parse(&invalid.to_string(), source(), "zh-en").is_err());
        let mut invalid = value; invalid["grammar"][0]["form_position"] = json!(3);
        assert!(parse(&invalid.to_string(), source(), "zh-en").is_err());
    }
    #[test]
    fn repair_is_bounded_and_retains_validation_reason() {
        let messages = repair_messages(messages(source(), "zh-en"), &"x".repeat(10000), "invalid span");
        assert_eq!(messages.len(), 4);
        assert_eq!(messages[2]["content"].as_str().unwrap().len(), 6000);
        assert!(messages[3]["content"].as_str().unwrap().contains("invalid span"));
    }
}
