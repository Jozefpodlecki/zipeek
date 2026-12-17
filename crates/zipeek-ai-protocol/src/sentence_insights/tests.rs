use super::*;
use crate::sentence_analysis::GrammarObservation;
use zipeek_core::material::{TextSpan, LocalizedText};

fn grammar(pattern: &str, fragment: &str, start: u32) -> GrammarObservation {
    GrammarObservation {
        form_position: 0,
        pattern: pattern.into(),
        explanation: LocalizedText { language_code: "eng".parse().unwrap(), text: "Example".into() },
        example_fragment: fragment.into(),
        span: TextSpan::new(start, start + fragment.chars().count() as u32).unwrap(),
    }
}

#[test]
fn categorizes_only_when_evidence_occurs_in_sentence() {
    let sentence = "我已经把作业做完了。";
    assert_eq!(
        grammar_evidence(sentence, &grammar("把 + object", "把作业", 3)),
        GrammarEvidence {
            family: GrammarFamily::Disposal,
            anchored: true
        }
    );
    assert_eq!(
        grammar_evidence(sentence, &grammar("被 + verb", "被老师", 0)),
        GrammarEvidence {
            family: GrammarFamily::Other,
            anchored: false
        }
    );
}

#[test]
fn explicit_patterns_can_describe_intention_and_condition() {
    assert_eq!(
        grammar_evidence("我明天要去学校", &grammar("要 + Verb", "要去", 3)).family,
        GrammarFamily::Intention
    );
    assert_eq!(
        grammar_evidence("如果下雨就回家", &grammar("如果…就…", "如果下雨", 0)).family,
        GrammarFamily::Condition
    );
}

#[test]
fn unknown_grammar_is_not_forced_into_a_named_category() {
    assert_eq!(
        grammar_evidence("我喜欢中文", &grammar("Topic comment", "中文", 3)).family,
        GrammarFamily::Other
    );
}

#[test]
fn coverage_notes_do_not_claim_complete_segmentation() {
    let partial = LexicalCoverage {
        observed: 3,
        matched: 2,
        hsk_tagged: 1,
        ambiguous: 1,
        highest_verified_hsk3: Some(4),
    };
    assert!(!partial.complete());
    assert!(partial.scope_note().contains("missing or ambiguous"));
    let complete = LexicalCoverage {
        observed: 2,
        matched: 2,
        hsk_tagged: 2,
        ambiguous: 0,
        highest_verified_hsk3: Some(3),
    };
    assert!(complete.scope_note().contains("may still omit"));
}

#[test]
fn collects_multiple_families_and_occurrences() {
    let sentence = "如果他把书拿来了，如果他把书拿来了";
    let mut observations = vec![GrammarObservation {
        form_position: 0,
        pattern: "如果…把…了".into(),
        explanation: LocalizedText { language_code: "eng".parse().unwrap(), text: "Example".into() },
        example_fragment: "如果他把书拿来了".into(),
        span: TextSpan::new(0, 8).unwrap(),
    }];
    let mut repeated = observations[0].clone();
    repeated.span = TextSpan::new(9, 17).unwrap();
    observations.push(repeated);
    let evidence = grammar_evidence_set(sentence, &observations);
    assert!(evidence.families().contains(&GrammarFamily::Condition));
    assert!(evidence.families().contains(&GrammarFamily::Disposal));
    assert!(evidence.families().contains(&GrammarFamily::Aspect));
    assert_eq!(
        evidence
            .matches
            .iter()
            .filter(|m| m.family == GrammarFamily::Condition)
            .count(),
        2
    );
    assert!(
        evidence
            .matches
            .iter()
            .all(|m| m.span.matches(sentence, &m.fragment))
    );
}

#[test]
fn rejects_unanchored_and_deduplicates_identical_observations() {
    let observation = grammar("把 + object", "把书", 1);
    assert!(grammar_evidence_set("我喜欢书", &[observation.clone()]).is_empty());
    let result = grammar_evidence_set("我把书放好", &[observation.clone(), observation]);
    assert_eq!(result.matches.len(), 1);
}
