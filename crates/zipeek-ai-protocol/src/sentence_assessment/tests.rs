use crate::saved_sentence_exercises::prepare_translation;
use crate::saved_sentence_exercises::{
    TransformationError, TransformationPreparation, TransformationRequest, parse_transformation,
};
use serde_json::{Value, json};
use zipeek_exercises::translation::TranslationDirection;

use super::*;

fn draft() -> SentenceDraft {
    SentenceDraft::new_mandarin("我去学校。", Some("I go to school.")).unwrap()
}

fn accepted() -> Value {
    json!({
        "source": "我去学校。", "intended_meaning":"I go to school.", "verdict": "natural", "explanation": "Natural statement.",
        "suggested_revision": null, "pinyin": "Wǒ qù xuéxiào.",
        "analysis": {"translation":"I go to school.", "alternatives":[], "features":[],
            "nuance":[], "estimated_hsk":1, "rationale":"Basic verb phrase.",
            "vocabulary":[{"hanzi":"学校","meaning":"school","pinyin":"xuéxiào","span":{"start":2,"end":4}}], "grammar":[], "notes":[]}
    })
}

#[test]
fn accepted_content_is_bound_to_exact_draft() {
    let draft = draft();
    let SentenceAssessment::Accepted(value) = parse(&accepted().to_string(), &draft).unwrap()
    else {
        panic!("expected accepted sentence");
    };
    assert_eq!(value.draft(), &draft);
    assert_eq!(
        value.mandarin_assessment().unwrap().analysis.translation,
        "I go to school."
    );
    let mut wrong = accepted();
    wrong["source"] = json!("我去了学校。");
    assert_eq!(
        parse(&wrong.to_string(), &draft),
        Err(AssessmentError::SourceMismatch)
    );
}

#[test]
fn accepted_assessment_reuses_existing_linguistic_evidence_validation() {
    let mut wrong = accepted();
    wrong["analysis"]["vocabulary"][0]["hanzi"] = json!("苹果");
    assert!(matches!(
        parse(&wrong.to_string(), &draft()),
        Err(AssessmentError::InvalidAnalysis(_))
    ));
    let mut wrong = accepted();
    wrong["pinyin"] = Value::Null;
    assert_eq!(
        parse(&wrong.to_string(), &draft()),
        Err(AssessmentError::InvalidPinyin)
    );
}

#[test]
fn revisions_are_never_accepted_without_reassessment() {
    let original = draft();
    let mut correction = json!({"source":original.text(), "intended_meaning":original.intended_meaning(), "verdict":"needs_correction", "explanation":"Use completed aspect.", "suggested_revision":"我去了学校。", "pinyin":null, "analysis":null});
    let SentenceAssessment::NeedsCorrection {
        suggested_revision, ..
    } = parse(&correction.to_string(), &original).unwrap()
    else {
        panic!("expected correction");
    };
    assert_eq!(suggested_revision.text(), "我去了学校。");
    assert_eq!(
        suggested_revision.intended_meaning(),
        original.intended_meaning()
    );
    correction["suggested_revision"] = json!(original.text());
    assert_eq!(
        parse(&correction.to_string(), &original),
        Err(AssessmentError::InvalidRevision)
    );
    correction["suggested_revision"] = json!("我去了学校。");
    correction["analysis"] = accepted()["analysis"].clone();
    assert_eq!(
        parse(&correction.to_string(), &original),
        Err(AssessmentError::InvalidVerdictPayload)
    );
}

#[test]
fn prompt_keeps_user_context_in_data_message() {
    let draft = draft();
    let messages = messages(&draft);
    let payload: Value = serde_json::from_str(messages[1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(payload["hanzi"], draft.text());
    assert_eq!(
        payload["intended_meaning"],
        draft.intended_meaning().unwrap()
    );
}

#[test]
fn rejects_missing_fields_and_old_context() {
    let mut missing = accepted();
    missing
        .as_object_mut()
        .unwrap()
        .remove("suggested_revision");
    assert!(matches!(
        parse(&missing.to_string(), &draft()),
        Err(AssessmentError::InvalidJson(_))
    ));
    let changed =
        SentenceDraft::new_mandarin("我去学校。", Some("I went to school yesterday.")).unwrap();
    assert_eq!(
        parse(&accepted().to_string(), &changed),
        Err(AssessmentError::ContextMismatch)
    );
}

#[test]
fn saved_translation_reuses_the_existing_tile_validation() {
    let SentenceAssessment::Accepted(sentence) = parse(&accepted().to_string(), &draft()).unwrap()
    else {
        panic!("expected accepted sentence");
    };
    for direction in [
        TranslationDirection::ChineseToEnglish,
        TranslationDirection::EnglishToChinese,
    ] {
        let prepared = prepare_translation(&sentence, direction).unwrap();
        assert_eq!(prepared.chinese, sentence.draft().text());
        assert_eq!(
            prepared.english,
            sentence.mandarin_assessment().unwrap().analysis.translation
        );
        assert_eq!(prepared.direction, direction.code());
        assert_eq!(prepared.target_words, vec!["学校".to_owned()]);
    }
}

#[test]
fn incompatible_transformation_is_distinct_from_invalid_ai_output() {
    let SentenceAssessment::Accepted(sentence) = parse(&accepted().to_string(), &draft()).unwrap()
    else {
        panic!("expected accepted sentence");
    };
    let request = TransformationRequest {
        sentence: &sentence,
        grammar_pattern_id: 42,
        grammar_label: "把",
        grammar_explanation: "Disposal construction",
    };
    let mut response = json!({"source":sentence.draft().text(), "grammar_pattern_id":42, "status":"incompatible_pattern", "reason":"The verb has no suitable object for the construction.", "challenge":null});
    assert!(matches!(
        parse_transformation(&response.to_string(), request),
        Ok(TransformationPreparation::IncompatiblePattern { .. })
    ));
    response["source"] = json!("我做完了作业。");
    assert_eq!(
        parse_transformation(&response.to_string(), request),
        Err(TransformationError::SourceMismatch)
    );
}

#[test]
fn saved_transformation_copies_the_validated_source_reading() {
    let SentenceAssessment::Accepted(sentence) = parse(&accepted().to_string(), &draft()).unwrap()
    else {
        panic!("expected accepted sentence");
    };
    let request = TransformationRequest {
        sentence: &sentence,
        grammar_pattern_id: 42,
        grammar_label: "Topic fronting",
        grammar_explanation: "Place the destination first as a topic.",
    };
    let mut response = json!({
        "source": sentence.draft().text(),
        "grammar_pattern_id": 42,
        "status": "ready",
        "reason": null,
        "challenge": {
            "original": sentence.draft().text(),
            "target_structure": "Topic fronting",
            "instruction": "Place the destination first.",
            "bank": ["学校", "我", "去"],
            "accepted_orders": [[0, 1, 2]],
            "explanation": "The destination is the topic.",
            "incorrect_feedback": "Check the order."
        }
    });
    let TransformationPreparation::Ready(content) =
        parse_transformation(&response.to_string(), request).unwrap()
    else {
        panic!("expected ready transformation");
    };
    assert_eq!(
        content.original_pinyin,
        sentence.mandarin_assessment().unwrap().pinyin.as_str()
    );
    assert_eq!(content.bank_pinyin, vec![String::new(); 3]);
    response["challenge"]["bank_pinyin"] = json!(["untrusted", "untrusted", "untrusted"]);
    assert!(parse_transformation(&response.to_string(), request).is_err());
}

#[test]
fn unsupported_language_is_rejected_before_assessment_or_saved_exercise_preparation() {
    let form = WrittenForm::new(
        "eng".parse().unwrap(),
        "standard".parse().unwrap(),
        "Hello".into(),
    )
    .unwrap();
    let draft = SentenceDraft::new(vec![form], None).unwrap();
    assert_eq!(
        validate_request(&draft),
        Err(AssessmentError::UnsupportedLanguage)
    );
    assert_eq!(
        parse("{}", &draft),
        Err(AssessmentError::UnsupportedLanguage)
    );
    let content = ValidatedSentence::new(draft, None).unwrap();
    assert!(prepare_translation(&content, TranslationDirection::EnglishToChinese).is_err());
}
