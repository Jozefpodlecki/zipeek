use serde_json::{Value, json};
use zipeek_exercises::phrase_builder::{PhraseDraft, PhraseGranularity, PhraseOptions};

use crate::structured_schema::JsonShape;

pub fn schema(options: PhraseOptions) -> Value {
    JsonShape::object([
        ("phrase", JsonShape::string()),
        (
            "segments",
            JsonShape::bounded_array(JsonShape::string(), 2, 6),
        ),
        ("meaning", JsonShape::string()),
        (
            "distractors",
            JsonShape::fixed_array(JsonShape::string(), usize::from(options.distractors)),
        ),
    ])
    .as_value()
}

pub fn messages(target: &str, meaning: &str, options: PhraseOptions) -> Vec<Value> {
    let unit = match options.granularity {
        PhraseGranularity::Hanzi => "single Hanzi characters",
        PhraseGranularity::Words => "whole Mandarin words of one to five Hanzi",
        PhraseGranularity::Mixed => "single Hanzi or Mandarin words of one to five Hanzi",
    };
    let mixed_rule = if options.granularity == PhraseGranularity::Mixed {
        " Include at least one multi-character segment. The application keeps the first multi-character segment together and splits the other segments into individual Hanzi."
    } else {
        ""
    };
    vec![
        json!({"role":"system","content":"Create natural Mandarin lexical collocation exercises, not full sentences. Return only the requested JSON. Never generate Pinyin, romanization, tile IDs or ordering metadata. Use simplified Hanzi. The English cue must identify the intended combination unambiguously among the supplied tiles. Avoid distractors that create equally valid answers."}),
        json!({"role":"user","content":format!("Target vocabulary: {target}\nSelected dictionary meaning: {meaning}\nGenerate one natural phrase containing the target, with 2–12 Hanzi and no punctuation. Divide the phrase into 2–6 meaningful word or particle segments (at most five Hanzi per segment) that concatenate exactly to the phrase.{mixed_rule} Provide its concise English meaning and exactly {} distinct distractors as {unit}. No distractor may duplicate a correct tile. Return phrase, segments, meaning and distractors only.", options.distractors)}),
    ]
}

pub fn parse(raw: &str, target: &str, options: PhraseOptions) -> Result<PhraseDraft, String> {
    if raw.len() > 16_384 {
        return Err("Phrase response exceeds the size limit".to_owned());
    }
    let draft: PhraseDraft = serde_json::from_str(raw).map_err(|error| error.to_string())?;
    draft.validate(target, options).map_err(str::to_owned)?;
    Ok(draft)
}

#[cfg(test)]
mod tests {
    use super::{parse, schema};
    use zipeek_exercises::phrase_builder::PhraseOptions;

    #[test]
    fn protocol_does_not_accept_model_readings() {
        let options = PhraseOptions {
            distractors: 0,
            ..PhraseOptions::default()
        };
        let good = r#"{"phrase":"勤奋学习","segments":["勤奋","学习"],"meaning":"study diligently","distractors":[]}"#;
        assert!(parse(good, "勤奋", options).is_ok());
        assert!(schema(options)["properties"].get("pinyin").is_none());
        let bad = good.replace(
            "\"distractors\":[]",
            "\"distractors\":[],\"pinyin\":\"incorrect\"",
        );
        assert!(parse(&bad, "勤奋", options).is_err());
    }
}
