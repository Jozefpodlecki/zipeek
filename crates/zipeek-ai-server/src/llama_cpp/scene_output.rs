use serde_json::Value;
use zipeek_ai_core::GenerationFormat;

use crate::contract_schema::{matches_schema, schema_for};

const GRAMMAR_PRIMITIVES: &str = r#"
string ::= "\"" char* "\""
char ::= [^"\\\x7F\x00-\x1F] | "\\" (["\\/bfnrt] | "u" hex hex hex hex)
hex ::= [0-9a-fA-F]
boolean ::= "true" | "false"
integer ::= "0" | [1-9] [0-9]*
ws ::= [ \t\n\r]*
"#;

struct GrammarBuilder {
    rules: Vec<String>,
    next_id: usize,
}

impl GrammarBuilder {
    fn rule(&mut self, schema: &Value) -> Result<String, String> {
        let name = format!("schema-{}", self.next_id);
        self.next_id += 1;
        let expression = match schema.get("type").and_then(Value::as_str) {
            Some("string") => {
                if let Some(choices) = schema.get("enum").and_then(Value::as_array) {
                    if choices.is_empty() {
                        return Err("empty schema enum".into());
                    }
                    choices
                        .iter()
                        .map(|value| {
                            value
                                .as_str()
                                .map(|s| grammar_literal(&serde_json::to_string(s).unwrap()))
                                .ok_or_else(|| "non-string enum value".to_owned())
                        })
                        .collect::<Result<Vec<_>, _>>()?
                        .join(" | ")
                } else {
                    "string".into()
                }
            }
            Some("boolean") => "boolean".into(),
            Some("integer") => "integer".into(),
            Some("array") => {
                let item = self.rule(schema.get("items").ok_or("array items missing")?)?;
                let minimum = schema.get("minItems").and_then(Value::as_u64).unwrap_or(0);
                let maximum = schema.get("maxItems").and_then(Value::as_u64);
                match maximum {
                    Some(max) if max < minimum || max > 64 => {
                        return Err("unsupported array bounds".into());
                    }
                    Some(max) => {
                        let alternatives = (minimum..=max)
                            .map(|count| {
                                (0..count)
                                    .map(|_| item.clone())
                                    .collect::<Vec<_>>()
                                    .join(" ws \",\" ws ")
                            })
                            .collect::<Vec<_>>();
                        if alternatives.len() == 1 && minimum == 0 {
                            "\"[\" ws \"]\"".to_owned()
                        } else if minimum == 0 {
                            let nonempty = alternatives.into_iter().skip(1).collect::<Vec<_>>();
                            format!("\"[\" ws ({})? ws \"]\"", nonempty.join(" | "))
                        } else {
                            format!("\"[\" ws ({}) ws \"]\"", alternatives.join(" | "))
                        }
                    }
                    None if minimum == 0 => {
                        format!("\"[\" ws ({item} (ws \",\" ws {item})*)? ws \"]\"")
                    }
                    None if minimum == 1 => {
                        format!("\"[\" ws {item} (ws \",\" ws {item})* ws \"]\"")
                    }
                    None => return Err("unsupported unbounded minimum array length".into()),
                }
            }
            Some("object") => {
                let properties = schema
                    .get("properties")
                    .and_then(Value::as_object)
                    .ok_or("object properties missing")?;
                let mut fields = Vec::new();
                for (key, value) in properties {
                    let child = self.rule(value)?;
                    fields.push(format!(
                        "{} ws \":\" ws {child}",
                        grammar_literal(&serde_json::to_string(key).unwrap())
                    ));
                }
                format!("\"{{\" ws {} ws \"}}\"", fields.join(" ws \",\" ws "))
            }
            _ => return Err("unsupported JSON schema node".into()),
        };
        self.rules.push(format!("{name} ::= {expression}"));
        Ok(name)
    }
}

fn grammar_literal(json_text: &str) -> String {
    serde_json::to_string(json_text).expect("string literal must serialize")
}

pub(super) fn grammar_for(format: &GenerationFormat) -> Result<Option<String>, String> {
    let Some(schema) = schema_for(format) else {
        return Ok(None);
    };
    let mut builder = GrammarBuilder {
        rules: Vec::new(),
        next_id: 0,
    };
    let root = builder.rule(&schema)?;
    Ok(Some(format!(
        "root ::= {root}\n{}\n{GRAMMAR_PRIMITIVES}",
        builder.rules.join("\n")
    )))
}

pub(super) fn structured_json_complete(text: &str, format: &GenerationFormat) -> bool {
    let (Ok(value), Some(schema)) = (serde_json::from_str::<Value>(text), schema_for(format))
    else {
        return false;
    };
    matches_schema(&value, &schema)
}

pub(super) struct StructuredOutput {
    text: String,
    schema: Option<Value>,
}

impl StructuredOutput {
    pub(super) fn new(format: GenerationFormat) -> Self {
        Self {
            text: String::new(),
            schema: schema_for(&format),
        }
    }

    pub(super) fn append(&mut self, chunk: &str) -> bool {
        self.text.push_str(chunk);
        if !self.text.ends_with('}') {
            return false;
        }
        let Some(schema) = &self.schema else {
            return false;
        };
        serde_json::from_str::<Value>(&self.text).is_ok_and(|value| matches_schema(&value, schema))
    }
}

#[cfg(test)]
mod tests {
    use super::{StructuredOutput, grammar_for, structured_json_complete};
    use zipeek_ai_core::GenerationFormat;

    #[test]
    fn structured_output_completes_only_exact_field_types() {
        assert!(structured_json_complete(
            r#"{"scene_lines":["A cat rests on a rug.","A dog stands beside a tree."]}"#,
            &GenerationFormat::ImageScene
        ));
        assert!(structured_json_complete(
            r#"{"chinese":"我坐地铁。","english":"I take the subway.","pinyin":"Wǒ zuò dì tiě."}"#,
            &GenerationFormat::SentencePair
        ));
        assert!(!structured_json_complete(
            r#"{"chinese":"我坐地铁。"}"#,
            &GenerationFormat::SentencePair
        ));
        assert!(structured_json_complete(
            r#"{"accurate":false,"feedback":"Wrong meaning.","suggested_translation":"I go."}"#,
            &GenerationFormat::TranslationEvaluation
        ));
        assert!(!structured_json_complete(
            r#"{"accurate":"true","feedback":"ok","suggested_translation":"yes"}"#,
            &GenerationFormat::TranslationEvaluation
        ));
        assert!(!structured_json_complete(
            r#"{"sentence":"A cat sees a dog."}"#,
            &GenerationFormat::ImageScene
        ));
        assert!(!structured_json_complete(
            r#"{"scene_lines":[]}"#,
            &GenerationFormat::ImageScene
        ));
        assert!(grammar_for(&GenerationFormat::Text).unwrap().is_none());
    }

    #[test]
    fn grammar_covers_nested_array_objects_and_enum_strings() {
        for format in [
            GenerationFormat::ImageScene,
            GenerationFormat::SentencePair,
            GenerationFormat::TranslationEvaluation,
            GenerationFormat::Matching,
            GenerationFormat::StoryBuilder,
            GenerationFormat::StorySentences,
            GenerationFormat::ReadingComprehension,
            GenerationFormat::ConversationPractice,
        ] {
            let grammar = grammar_for(&format).unwrap().unwrap();
            assert!(grammar.contains("root ::= schema-0"));
            assert!(grammar.contains("char ::="));
        }
        assert!(structured_json_complete(
            r#"{"words":[{"hanzi":"猫","pinyin":"māo","meaning":"cat"}]}"#,
            &GenerationFormat::Matching
        ));
        assert!(!structured_json_complete(
            r#"{"words":[{"hanzi":"猫","pinyin":2,"meaning":"cat"}]}"#,
            &GenerationFormat::Matching
        ));
        assert!(structured_json_complete(
            r#"{"scenario":"shop","turns":[{"speaker_text":"你好","correct_response":"甲","distractors":["乙","丙"]}]}"#,
            &GenerationFormat::ConversationPractice
        ));
    }

    #[test]
    fn generated_rule_names_are_compatible_with_llama_gbnf() {
        for format in [
            GenerationFormat::ImageScene,
            GenerationFormat::SentencePair,
            GenerationFormat::TranslationEvaluation,
            GenerationFormat::Matching,
            GenerationFormat::StoryBuilder,
            GenerationFormat::StorySentences,
            GenerationFormat::ReadingComprehension,
            GenerationFormat::ConversationPractice,
        ] {
            let grammar = grammar_for(&format).unwrap().unwrap();
            assert!(grammar.starts_with("root ::= schema-0\n"));
            for line in grammar.lines() {
                let Some((name, _)) = line.split_once(" ::=") else {
                    continue;
                };
                assert!(
                    name.chars().all(|character| {
                        character.is_ascii_lowercase()
                            || character.is_ascii_digit()
                            || character == '-'
                    }),
                    "invalid GBNF rule name {name} for {format:?}"
                );
            }
            assert!(!grammar.contains("schema_"));
        }
    }

    #[test]
    fn fixed_distractor_grammar_has_no_optional_third_item() {
        let grammar = grammar_for(&GenerationFormat::ReadingComprehension)
            .unwrap()
            .unwrap();
        assert!(grammar.contains(r#"ws "," ws schema-"#), "{grammar}");
        assert!(!grammar.contains("schema_"));
        let mut output = StructuredOutput::new(GenerationFormat::ReadingComprehension);
        assert!(!output.append(r#"{"correct_answer":"今天","distractors":["昨天","明天","后天"],"explanation":"ok","question":"when","question_type":"circumstances","sentences":["今天。"]}"#));
        let mut valid = StructuredOutput::new(GenerationFormat::ReadingComprehension);
        assert!(valid.append(r#"{"correct_answer":"今天","distractors":["昨天","明天"],"explanation":"ok","question":"when","question_type":"circumstances","sentences":["今天。"]}"#));
    }

    #[test]
    fn completion_tracks_json_across_chunks() {
        let mut output = StructuredOutput::new(GenerationFormat::SentencePair);
        assert!(!output.append("{\"chinese\":\"我坐地铁。\","));
        assert!(!output.append("\"english\":\"I take the subway.\","));
        assert!(output.append("\"pinyin\":\"Wǒ zuò dì tiě.\"}"));
    }
}
