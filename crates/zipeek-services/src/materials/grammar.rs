use crate::dictionary::DbError;
use serde::Deserialize;
use serde_json::json;
use std::ops::Range;

use super::MaterialRepository;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GrammarCategory {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GrammarPatternRow {
    pub id: u32,
    pub label: String,
    pub notation: String,
    pub notation_system: Option<String>,
    pub explanation: String,
    pub short_label: Option<String>,
    pub template: Option<String>,
    pub function_labels: String,
    pub icon_key: Option<String>,
    pub example: Option<String>,
    pub translation: Option<String>,
    #[serde(default)]
    pub categories: Vec<GrammarCategory>,
}

impl GrammarPatternRow {
    pub fn matches_query(&self, needle: &str) -> bool {
        [
            self.label.as_str(),
            self.explanation.as_str(),
            self.notation.as_str(),
            self.short_label.as_deref().unwrap_or_default(),
            self.template.as_deref().unwrap_or_default(),
            self.function_labels.as_str(),
        ]
        .iter()
        .any(|text| text.to_lowercase().contains(needle))
            || self
                .categories
                .iter()
                .any(|category| category.name.to_lowercase().contains(needle))
            || (self.notation_system.as_deref() == Some("pinyin")
                && !self.notation.is_empty()
                && !pinyin_search_key(needle).is_empty()
                && pinyin_search_key(&self.notation).contains(&pinyin_search_key(needle)))
    }

    pub fn topic(&self) -> String {
        self.categories
            .iter()
            .map(|category| category.name.as_str())
            .collect::<Vec<_>>()
            .join(" · ")
    }

    pub fn learning_id(&self) -> String {
        format!("grammar-pattern-{}", self.id)
    }
}

#[derive(Deserialize)]
struct CategoryAssignment {
    pattern_id: u32,
    id: u32,
    name: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrammarMatchKind {
    ExactCatalogueExample,
    MarkerSequenceCandidate,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogueGrammarMatch {
    pub pattern_id: u32,
    pub label: String,
    pub span: Range<usize>,
    pub kind: GrammarMatchKind,
}

#[derive(Deserialize)]
struct MarkerCandidate {
    pattern_id: u32,
    label: String,
    first_marker: String,
    second_marker: String,
}

impl MaterialRepository {
    pub async fn grammar_catalogue(&self) -> Result<Vec<GrammarPatternRow>, DbError> {
        let mut rows: Vec<GrammarPatternRow> = self
            .0
            .query(zipeek_db::dictionary::grammar_sql::CATALOGUE, vec![])
            .await?;
        let categories: Vec<CategoryAssignment> = self.0.query(
            "SELECT m.pattern_id, c.id, c.name FROM grammar_pattern_categories m JOIN grammar_categories c ON c.id = m.category_id ORDER BY m.pattern_id, c.id",
            vec![]).await?;
        for category in categories {
            if let Ok(index) = rows.binary_search_by_key(&category.pattern_id, |row| row.id) {
                rows[index].categories.push(GrammarCategory {
                    id: category.id,
                    name: category.name,
                });
            }
        }
        Ok(rows)
    }

    pub async fn grammar_required_markers(&self, pattern_id: u32) -> Result<Vec<String>, DbError> {
        #[derive(Deserialize)]
        struct MarkerRow {
            marker: String,
        }
        let rows: Vec<MarkerRow> = self
            .0
            .query(
                "SELECT marker FROM grammar_required_markers WHERE pattern_id = ? ORDER BY marker",
                vec![json!(pattern_id)],
            )
            .await?;
        Ok(rows.into_iter().map(|row| row.marker).collect())
    }

    pub async fn match_catalogue_grammar(
        &self,
        sentence: &str,
    ) -> Result<Vec<CatalogueGrammarMatch>, DbError> {
        let trimmed = sentence.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let exact: Vec<GrammarMatchRow> = self.0.query(
            "SELECT DISTINCT p.id AS pattern_id, p.label FROM grammar_teaching e JOIN grammar_patterns p ON p.id = e.pattern_id WHERE e.example_text = ? ORDER BY p.id",
            vec![json!(trimmed)]).await?;
        let mut matches = exact
            .into_iter()
            .map(|row| CatalogueGrammarMatch {
                pattern_id: row.pattern_id,
                label: row.label,
                span: 0..sentence.len(),
                kind: GrammarMatchKind::ExactCatalogueExample,
            })
            .collect::<Vec<_>>();
        let candidates: Vec<MarkerCandidate> = self.0.query(
            "SELECT r.pattern_id, p.label, r.first_marker, r.second_marker FROM grammar_marker_rules r JOIN grammar_patterns p ON p.id = r.pattern_id WHERE contains(?, r.first_marker) AND contains(?, r.second_marker) ORDER BY r.pattern_id, r.first_marker, r.second_marker",
            vec![json!(sentence), json!(sentence)]).await?;
        for rule in candidates {
            if matches.iter().any(|item| {
                item.pattern_id == rule.pattern_id
                    && item.kind == GrammarMatchKind::ExactCatalogueExample
            }) {
                continue;
            }
            for span in marker_spans(sentence, &rule.first_marker, &rule.second_marker) {
                if !matches
                    .iter()
                    .any(|item| item.pattern_id == rule.pattern_id && item.span == span)
                {
                    matches.push(CatalogueGrammarMatch {
                        pattern_id: rule.pattern_id,
                        label: rule.label.clone(),
                        span,
                        kind: GrammarMatchKind::MarkerSequenceCandidate,
                    });
                }
            }
        }
        matches.sort_by_key(|item| (item.span.start, item.span.end, item.pattern_id));
        Ok(matches)
    }
}

#[derive(Deserialize)]
struct GrammarMatchRow {
    pattern_id: u32,
    label: String,
}

fn marker_spans(sentence: &str, first: &str, second: &str) -> Vec<Range<usize>> {
    if first.is_empty() || second.is_empty() {
        return Vec::new();
    }
    sentence
        .match_indices(first)
        .filter_map(|(start, _)| {
            let after_first = start + first.len();
            let offset = sentence[after_first..].find(second)?;
            (offset > 0).then_some(start..after_first + offset + second.len())
        })
        .collect()
}

fn pinyin_search_key(value: &str) -> String {
    value
        .to_lowercase()
        .chars()
        .filter_map(|ch| match ch {
            'ā' | 'á' | 'ǎ' | 'à' => Some('a'),
            'ē' | 'é' | 'ě' | 'è' => Some('e'),
            'ī' | 'í' | 'ǐ' | 'ì' => Some('i'),
            'ō' | 'ó' | 'ǒ' | 'ò' => Some('o'),
            'ū' | 'ú' | 'ǔ' | 'ù' => Some('u'),
            'ü' | 'ǖ' | 'ǘ' | 'ǚ' | 'ǜ' => Some('v'),
            'ń' | 'ň' | 'ǹ' => Some('n'),
            'ḿ' => Some('m'),
            ' ' | '\t' | '\n' | '\'' | '’' | '1'..='5' | '\u{0300}'..='\u{036f}' => None,
            _ => Some(ch),
        })
        .collect()
}
