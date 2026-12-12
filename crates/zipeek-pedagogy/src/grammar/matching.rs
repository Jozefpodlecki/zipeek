use super::curriculum::GrammarPoint;
use std::{collections::HashMap, ops::Range, sync::OnceLock};

use super::course;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GrammarPointId {
    pub region: u8,
    pub index: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrammarMatchKind {
    ExactCatalogueExample,
    MarkerSequenceCandidate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueGrammarMatch {
    pub id: GrammarPointId,
    pub label: &'static str,
    pub span: Range<usize>,
    pub kind: GrammarMatchKind,
}

#[derive(Clone, Copy)]
struct MarkerRule {
    region: u8,
    label: &'static str,
    first: &'static str,
    second: &'static str,
}

const MARKER_RULES: &[MarkerRule] = &[
    MarkerRule {
        region: 17,
        label: "只有 ... 才 ...",
        first: "只有",
        second: "才",
    },
    MarkerRule {
        region: 17,
        label: "不仅 ... 还 ...",
        first: "不仅",
        second: "还",
    },
    MarkerRule {
        region: 18,
        label: "因为 ... 所以 ...",
        first: "因为",
        second: "所以",
    },
    MarkerRule {
        region: 18,
        label: "如果 ... 就 ...",
        first: "如果",
        second: "就",
    },
    MarkerRule {
        region: 18,
        label: "要是 ... 就 ...",
        first: "要是",
        second: "就",
    },
    MarkerRule {
        region: 18,
        label: "只要 ... 就 ...",
        first: "只要",
        second: "就",
    },
    MarkerRule {
        region: 18,
        label: "既然 ... 就 ...",
        first: "既然",
        second: "就",
    },
    MarkerRule {
        region: 19,
        label: "虽然 ... 但是 ...",
        first: "虽然",
        second: "但是",
    },
    MarkerRule {
        region: 19,
        label: "即使 ... 也 ...",
        first: "即使",
        second: "也",
    },
    MarkerRule {
        region: 19,
        label: "尽管 ... 还是 ...",
        first: "尽管",
        second: "还是",
    },
    MarkerRule {
        region: 20,
        label: "先 ... 再 ...",
        first: "先",
        second: "再",
    },
    MarkerRule {
        region: 20,
        label: "一边 ... 一边 ... in narration",
        first: "一边",
        second: "一边",
    },
    MarkerRule {
        region: 20,
        label: "直到 ... 才 ...",
        first: "直到",
        second: "才",
    },
];

fn point_id(region: u8, label: &str) -> Option<GrammarPointId> {
    course(usize::from(region))?
        .points
        .iter()
        .position(|point| point.label == label)
        .and_then(|index| u8::try_from(index).ok())
        .map(|index| GrammarPointId { region, index })
}

pub fn catalogue_point(id: GrammarPointId) -> Option<&'static GrammarPoint> {
    course(usize::from(id.region))?
        .points
        .get(usize::from(id.index))
}

fn marker_spans(sentence: &str, first: &str, second: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    for (start, _) in sentence.match_indices(first) {
        let after_first = start + first.len();
        if let Some(offset) = sentence[after_first..].find(second) {
            let second_start = after_first + offset;
            if second_start > after_first {
                spans.push(start..second_start + second.len());
            }
        }
    }
    spans
}

type ExampleEntry = (GrammarPointId, &'static str);

fn example_index() -> &'static HashMap<&'static str, Vec<ExampleEntry>> {
    static INDEX: OnceLock<HashMap<&'static str, Vec<ExampleEntry>>> = OnceLock::new();
    INDEX.get_or_init(|| {
        let mut examples: HashMap<&'static str, Vec<ExampleEntry>> = HashMap::new();
        for region in 1_u8..=100 {
            if let Some(course) = course(usize::from(region)) {
                for (index, point) in course.points.iter().enumerate() {
                    if let Ok(index) = u8::try_from(index) {
                        examples
                            .entry(point.example.trim())
                            .or_default()
                            .push((GrammarPointId { region, index }, point.label));
                    }
                }
            }
        }
        examples
    })
}

pub fn match_catalogue_grammar(sentence: &str) -> Vec<CatalogueGrammarMatch> {
    let trimmed = sentence.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    let mut matches = Vec::new();
    if let Some(entries) = example_index().get(trimmed) {
        for &(id, label) in entries {
            matches.push(CatalogueGrammarMatch {
                id,
                label,
                span: 0..sentence.len(),
                kind: GrammarMatchKind::ExactCatalogueExample,
            });
        }
    }

    for rule in MARKER_RULES {
        if let Some(id) = point_id(rule.region, rule.label) {
            if matches.iter().any(|finding| {
                finding.id == id && finding.kind == GrammarMatchKind::ExactCatalogueExample
            }) {
                continue;
            }
            for span in marker_spans(sentence, rule.first, rule.second) {
                if !matches
                    .iter()
                    .any(|finding| finding.id == id && finding.span == span)
                {
                    matches.push(CatalogueGrammarMatch {
                        id,
                        label: rule.label,
                        span,
                        kind: GrammarMatchKind::MarkerSequenceCandidate,
                    });
                }
            }
        }
    }
    matches.sort_by_key(|finding| (finding.span.start, finding.id.region, finding.id.index));
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalogue_point_has_a_stable_round_trip_identity() {
        let mut count = 0;
        for region in 1_u8..=100 {
            let course = course(usize::from(region)).unwrap();
            for (index, point) in course.points.iter().enumerate() {
                let id = GrammarPointId {
                    region,
                    index: index as u8,
                };
                assert_eq!(catalogue_point(id).unwrap().label, point.label);
                count += 1;
            }
        }
        assert_eq!(count, 550);
        assert!(
            catalogue_point(GrammarPointId {
                region: 101,
                index: 0
            })
            .is_none()
        );
    }

    #[test]
    fn exact_example_index_includes_all_authored_points() {
        let total = example_index().values().map(Vec::len).sum::<usize>();
        assert_eq!(total, 550);
        for (_, entries) in example_index() {
            for &(id, label) in entries {
                assert_eq!(catalogue_point(id).unwrap().label, label);
            }
        }
    }

    #[test]
    fn exact_catalogue_example_is_identified_without_substring_guessing() {
        let sentence = "如果明天下雨，我们就不去。";
        let findings = match_catalogue_grammar(sentence);
        assert!(
            findings
                .iter()
                .any(|finding| finding.label == "如果 ... 就 ..."
                    && finding.kind == GrammarMatchKind::ExactCatalogueExample)
        );
        assert!(
            findings
                .iter()
                .all(|finding| sentence.get(finding.span.clone()).is_some())
        );
    }

    #[test]
    fn several_patterns_can_be_found_with_provenance() {
        let sentence = "虽然很累，但是如果下雨就回家。";
        let findings = match_catalogue_grammar(sentence);
        assert!(
            findings
                .iter()
                .any(|finding| finding.label == "虽然 ... 但是 ..."
                    && finding.kind == GrammarMatchKind::MarkerSequenceCandidate)
        );
        assert!(
            findings
                .iter()
                .any(|finding| finding.label == "如果 ... 就 ..."
                    && finding.kind == GrammarMatchKind::MarkerSequenceCandidate)
        );
    }

    #[test]
    fn isolated_markers_are_not_evidence() {
        for sentence in ["我了解他。", "他要去", "天气更冷了", "虽然下雨", "先吃饭"]
        {
            assert!(match_catalogue_grammar(sentence).is_empty(), "{sentence}");
        }
    }

    #[test]
    fn marker_pair_requires_order_and_distinct_occurrences() {
        assert!(
            !match_catalogue_grammar("就回家如果下雨")
                .iter()
                .any(|finding| finding.label == "如果 ... 就 ...")
        );
        assert!(
            !match_catalogue_grammar("他一边看书")
                .iter()
                .any(|finding| finding.label.contains("一边"))
        );
        assert!(
            match_catalogue_grammar("他一边做饭一边听歌")
                .iter()
                .any(|finding| finding.label.contains("一边"))
        );
    }
}
