use super::*;
use serde_json::{Value, json};
use crate::saved_sentence_exercises::{prepare_translation, transformation_messages, TransformationRequest};
use zipeek_exercises::translation::TranslationDirection;

fn draft() -> SentenceDraft { serde_json::from_str(r#"{"forms": [{"language_code": "cmn", "orthography_code": "simplified", "text": "\u6211\u53bb\u5b66\u6821\u3002"}], "intended_meaning": "I go to school."}"#).unwrap() }
fn registry() -> DictionaryWritingProfile { serde_json::from_str(r#"{"language_code": "cmn", "language_tag": "cmn", "name": "Mandarin", "native_name": "Mandarin", "orthographies": [{"code": "simplified", "label": "Simplified"}, {"code": "traditional", "label": "Traditional"}], "notations": [{"code": "pinyin", "label": "Pinyin"}, {"code": "ipa", "label": "IPA"}], "varieties": [{"code": "standard", "label": "Standard Mandarin"}], "proficiency_frameworks": [{"code": "hsk3", "label": "HSK 3.0", "levels": [{"code": "1", "label": "1"}, {"code": "7-9", "label": "7-9"}]}]}"#).unwrap() }
fn accepted() -> Value { serde_json::from_str(r#"{"forms": [{"language_code": "cmn", "orthography_code": "simplified", "text": "\u6211\u53bb\u5b66\u6821\u3002"}], "intended_meaning": "I go to school.", "verdict": "natural", "explanation": {"language_code": "eng", "text": "Natural statement."}, "suggested_revision": null, "analysis": {"pronunciations": [{"form_position": 0, "transcription": {"notation_code": "pinyin", "variety_code": null, "text": "W\u01d2 q\u00f9 xu\u00e9xi\u00e0o."}}], "translations": [{"language_code": "eng", "kind": "natural", "text": "I go to school."}], "proficiency": [{"framework_code": "hsk3", "level_code": "1"}], "alternatives": ["I am going to school."], "features": ["Subject verb object"], "nuance": ["Tense depends on context."], "rationale": "Basic verb phrase.", "vocabulary": [{"form_position": 0, "surface_text": "\u6211", "span": {"start": 0, "end": 1}, "meaning": {"language_code": "eng", "text": "I"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "w\u01d2"}, "lexical_reference": null}, {"form_position": 0, "surface_text": "\u53bb", "span": {"start": 1, "end": 2}, "meaning": {"language_code": "eng", "text": "go"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "q\u00f9"}, "lexical_reference": null}, {"form_position": 0, "surface_text": "\u5b66\u6821", "span": {"start": 2, "end": 4}, "meaning": {"language_code": "eng", "text": "school"}, "pronunciation": {"notation_code": "pinyin", "variety_code": null, "text": "xu\u00e9xi\u00e0o"}, "lexical_reference": null}], "grammar": [{"form_position": 0, "pattern": "destination", "explanation": {"language_code": "eng", "text": "The verb precedes the destination."}, "example_fragment": "\u53bb\u5b66\u6821", "span": {"start": 1, "end": 4}}], "notes": ["Use context to determine tense."]}}"#).unwrap() }

#[test]
fn accepted_content_is_bound_to_exact_forms_context_revision_and_actual_provenance() {
    let draft = draft(); let registry = registry();
    let provenance = ModelProvenance { provider: "http://fixture/v1".into(), model: "fixture-model".into() };
    let request = MANDARIN_ENGLISH.prepare(&draft, &registry, Revision::new(7).unwrap(), Some(provenance.clone())).unwrap();
    let SentenceAssessment::Accepted(content) = parse(&accepted().to_string(), &request).unwrap() else { panic!("expected accepted") };
    assert_eq!(content.draft(), &draft);
    let assessment = content.assessment().unwrap();
    assert_eq!(assessment.sentence_revision.get(), 7);
    assert_eq!(assessment.provenance, Some(provenance));
    assert_eq!(assessment.analysis.translations[0].text, "I go to school.");
    let mut wrong = accepted(); wrong["forms"][0]["text"] = json!("other");
    assert_eq!(parse(&wrong.to_string(), &request), Err(AssessmentError::SourceMismatch));
    let mut wrong = accepted(); wrong["intended_meaning"] = json!("different");
    assert_eq!(parse(&wrong.to_string(), &request), Err(AssessmentError::ContextMismatch));
}

#[test]
fn validates_occurrences_registry_pairs_and_requested_capabilities() {
    let draft = draft(); let registry = registry(); let request = MANDARIN_ENGLISH.prepare(&draft, &registry, Revision::INITIAL, None).unwrap();
    for (path, value) in [
        ("surface",json!("wrong")), ("form",json!(4)), ("notation",json!("unknown")),
        ("level",json!("10")), ("translation",json!("fra")), ("explanation",json!("fra")),
    ] {
        let mut wrong = accepted();
        match path {
            "surface" => wrong["analysis"]["vocabulary"][0]["surface_text"] = value,
            "form" => wrong["analysis"]["vocabulary"][0]["form_position"] = value,
            "notation" => wrong["analysis"]["pronunciations"][0]["transcription"]["notation_code"] = value,
            "level" => wrong["analysis"]["proficiency"][0]["level_code"] = value,
            "translation" => wrong["analysis"]["translations"][0]["language_code"] = value,
            _ => wrong["explanation"]["language_code"] = value,
        }
        assert!(parse(&wrong.to_string(), &request).is_err(), "{path}");
    }
}

#[test]
fn optional_collections_are_not_filled_with_placeholders() {
    let draft = draft(); let registry = registry(); let request = MANDARIN_ENGLISH.prepare(&draft, &registry, Revision::INITIAL, None).unwrap();
    let mut response = accepted();
    for field in ["pronunciations", "translations", "proficiency", "vocabulary", "grammar"] { response["analysis"][field] = json!([]); }
    let SentenceAssessment::Accepted(content) = parse(&response.to_string(), &request).unwrap() else { panic!("expected accepted") };
    assert!(content.assessment().unwrap().analysis.translations.is_empty());
    assert!(prepare_translation(&content, TranslationDirection::EnglishToChinese).is_err());
    let request = TransformationRequest { sentence: &content, grammar_pattern_id: 1, grammar_label: "fixture", grammar_explanation: "fixture" };
    assert!(transformation_messages(request).is_err());
}

#[test]
fn generic_validation_accepts_non_mandarin_without_claiming_ai_capability() {
    let form = WrittenForm::new("eng".parse().unwrap(), "standard".parse().unwrap(), "Hello".into()).unwrap();
    let draft = SentenceDraft::new(vec![form], None).unwrap();
    let mut response = accepted()["analysis"].clone();
    for field in ["pronunciations", "translations", "proficiency", "vocabulary", "grammar"] { response[field] = json!([]); }
    let analysis: SentenceAnalysis = serde_json::from_value(response).unwrap();
    assert!(analysis.validate(draft.forms()).is_ok());
    assert!(matches!(MANDARIN_ENGLISH.prepare(&draft, &registry(), Revision::INITIAL, None), Err(AssessmentError::UnsupportedLanguage)));
}

#[test]
fn correction_is_a_new_draft_and_does_not_bypass_linguistic_admission() {
    let draft = draft(); let registry = registry(); let request = MANDARIN_ENGLISH.prepare(&draft, &registry, Revision::INITIAL, None).unwrap();
    let mut response = accepted(); response["verdict"] = json!("needs_correction"); response["analysis"] = Value::Null;
    let mut revised = draft.clone();
    let text = format!("{}\u{4e86}", draft.text());
    revised = SentenceDraft::new(vec![WrittenForm::new(draft.primary_form().language_code().clone(), draft.primary_form().orthography_code().clone(), text).unwrap()], draft.intended_meaning()).unwrap();
    response["suggested_revision"] = serde_json::to_value(&revised).unwrap();
    assert!(matches!(parse(&response.to_string(), &request), Ok(SentenceAssessment::NeedsCorrection { .. })));
    response["suggested_revision"] = serde_json::to_value(&draft).unwrap();
    assert_eq!(parse(&response.to_string(), &request), Err(AssessmentError::InvalidRevision));
}

#[test]
fn missing_duplicate_registration_and_unsupported_languages_are_explicit() {
    let draft = draft(); let english = "eng".parse().unwrap();
    assert!(matches!(AssessmentRegistry::new(&[]).select(&draft, &english, &english), Err(AssessmentError::UnsupportedLanguage)));
    let registrations = [MANDARIN_ENGLISH, MANDARIN_ENGLISH];
    assert!(matches!(AssessmentRegistry::new(&registrations).select(&draft, &english, &english), Err(AssessmentError::AmbiguousCapability)));
    let request_registry = registry();
    let request = MANDARIN_ENGLISH.prepare(&draft, &request_registry, Revision::INITIAL, None).unwrap();
    let messages = messages(&request).unwrap();
    let data: Value = serde_json::from_str(messages[1]["content"].as_str().unwrap()).unwrap();
    assert_eq!(data["forms"], accepted()["forms"]);
    assert_eq!(data["translation_languages"], json!(["eng"]));
}
