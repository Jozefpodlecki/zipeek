use serde_json::{Value, json};

use super::*;

fn draft() -> SentenceDraft {
    SentenceDraft::new("我去学校。", Some("I go to school.")).unwrap()
}

fn accepted() -> Value {
    json!({
        "source": "我去学校。", "intended_meaning":"I go to school.", "verdict": "natural", "explanation": "Natural statement.",
        "suggested_revision": null, "pinyin": "Wǒ qù xuéxiào.",
        "analysis": {"translation":"I go to school.", "alternatives":[], "features":[],
            "nuance":[], "difficulty":"beginner", "estimated_hsk":1, "rationale":"Basic verb phrase.",
            "vocabulary":[{"hanzi":"学校","meaning":"school","pinyin":"xuéxiào"}], "grammar":[], "notes":[]}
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
    assert_eq!(value.analysis().translation, "I go to school.");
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
    let mut correction = json!({"source":original.hanzi(), "intended_meaning":original.intended_meaning(), "verdict":"needs_correction", "explanation":"Use completed aspect.", "suggested_revision":"我去了学校。", "pinyin":null, "analysis":null});
    let SentenceAssessment::NeedsCorrection {
        suggested_revision, ..
    } = parse(&correction.to_string(), &original).unwrap()
    else {
        panic!("expected correction");
    };
    assert_eq!(suggested_revision.hanzi(), "我去了学校。");
    assert_eq!(
        suggested_revision.intended_meaning(),
        original.intended_meaning()
    );
    correction["suggested_revision"] = json!(original.hanzi());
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
    assert_eq!(payload["hanzi"], draft.hanzi());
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
    let changed = SentenceDraft::new("我去学校。", Some("I went to school yesterday.")).unwrap();
    assert_eq!(
        parse(&accepted().to_string(), &changed),
        Err(AssessmentError::ContextMismatch)
    );
}

#[test]
fn saved_translation_reuses_the_existing_tile_validation() {
    use crate::saved_sentence_exercises::prepare_translation;
    use zipeek_exercises::translation::TranslationDirection;

    let SentenceAssessment::Accepted(sentence) = parse(&accepted().to_string(), &draft()).unwrap()
    else {
        panic!("expected accepted sentence");
    };
    for direction in [
        TranslationDirection::ChineseToEnglish,
        TranslationDirection::EnglishToChinese,
    ] {
        let prepared = prepare_translation(&sentence, direction).unwrap();
        assert_eq!(prepared.chinese, sentence.draft().hanzi());
        assert_eq!(prepared.english, sentence.analysis().translation);
        assert_eq!(prepared.direction, direction.code());
        assert_eq!(prepared.target_words, vec!["学校".to_owned()]);
    }
}

#[test]
fn incompatible_transformation_is_distinct_from_invalid_ai_output() {
    use crate::saved_sentence_exercises::{
        TransformationError, TransformationPreparation, TransformationRequest, parse_transformation,
    };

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
    let mut response = json!({"source":sentence.draft().hanzi(), "grammar_pattern_id":42, "status":"incompatible_pattern", "reason":"The verb has no suitable object for the construction.", "challenge":null});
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
