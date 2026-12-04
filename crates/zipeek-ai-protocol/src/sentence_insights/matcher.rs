use super::evidence::GrammarEvidenceMatch;
use super::{EvidenceSource, GrammarEvidence, GrammarEvidenceSet, GrammarFamily};
use crate::sentence_analysis::GrammarObservation;

fn detected_families(fragment: &str, pattern: &str) -> Vec<GrammarFamily> {
    let pattern = pattern.to_lowercase();
    let contains = |token: &str| fragment.contains(token) || pattern.contains(token);
    let mut families = Vec::new();
    if contains("虽然") || contains("但是") || contains("however") {
        families.push(GrammarFamily::Contrast);
    }
    if contains("如果") || contains("要是") || contains("条件") || contains("condition") {
        families.push(GrammarFamily::Condition);
    }
    if contains("因为") || contains("所以") || contains("原因") || contains("cause") {
        families.push(GrammarFamily::CauseAndEffect);
    }
    if contains("比") || contains("更") || contains("comparison") || contains("compare") {
        families.push(GrammarFamily::Comparison);
    }
    if contains("把") {
        families.push(GrammarFamily::Disposal);
    }
    if contains("被") || contains("passive") {
        families.push(GrammarFamily::Passive);
    }
    if contains("结果补语") || contains("趋向补语") || contains("complement") || contains("得 +")
    {
        families.push(GrammarFamily::Complement);
    }
    if contains("过") || contains("着") || contains("了") || contains("aspect") {
        families.push(GrammarFamily::Aspect);
    }
    if contains("要")
        || contains("打算")
        || contains("想")
        || contains("intend")
        || contains("plan")
    {
        families.push(GrammarFamily::Intention);
    }
    if contains("量词") || contains("measure word") || contains("classifier") {
        families.push(GrammarFamily::Quantity);
    }
    families
}

pub fn grammar_evidence(sentence: &str, observation: &GrammarObservation) -> GrammarEvidence {
    let fragment = observation.example_fragment.as_str();
    if fragment.is_empty() || !sentence.contains(fragment) {
        return GrammarEvidence {
            family: GrammarFamily::Other,
            anchored: false,
        };
    }
    GrammarEvidence {
        family: detected_families(fragment, &observation.pattern)
            .into_iter()
            .next()
            .unwrap_or(GrammarFamily::Other),
        anchored: true,
    }
}

pub fn grammar_evidence_set(
    sentence: &str,
    observations: &[GrammarObservation],
) -> GrammarEvidenceSet {
    let mut matches = Vec::new();
    for observation in observations {
        let fragment = observation.example_fragment.as_str();
        if fragment.is_empty() {
            continue;
        }
        let families = detected_families(fragment, &observation.pattern);
        for (start, _) in sentence.match_indices(fragment) {
            for family in &families {
                let finding = GrammarEvidenceMatch {
                    family: *family,
                    pattern: observation.pattern.clone(),
                    fragment: fragment.to_owned(),
                    span: start..start + fragment.len(),
                    source: EvidenceSource::AiObservation,
                };
                if !matches.contains(&finding) {
                    matches.push(finding);
                }
            }
        }
    }
    GrammarEvidenceSet { matches }
}
