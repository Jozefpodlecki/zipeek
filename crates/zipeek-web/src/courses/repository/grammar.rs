use crate::platform::database::queries::DbError;
use crate::practice::grammar_entries;
use serde::Deserialize;
use zipeek_pedagogy::grammar::catalogue::GrammarFunction;

use super::CourseRepository;

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GrammarPatternRow {
    pub id: u16,
    pub region: usize,
    pub topic: String,
    pub label: String,
    pub pinyin: String,
    pub explanation: String,
    pub short_label: Option<String>,
    pub pattern: Option<String>,
    pub function: Option<GrammarFunction>,
}

impl GrammarPatternRow {
    pub fn matches_query(&self, needle: &str) -> bool {
        [
            self.label.as_str(),
            self.explanation.as_str(),
            self.topic.as_str(),
            self.pinyin.as_str(),
            self.short_label.as_deref().unwrap_or_default(),
            self.pattern.as_deref().unwrap_or_default(),
            self.function.map(GrammarFunction::key).unwrap_or_default(),
        ]
        .iter()
        .any(|text| text.to_lowercase().contains(needle))
            || self
                .function
                .is_some_and(|function| function.key().replace('_', " ").contains(needle))
            || (!self.pinyin.is_empty()
                && !needle.is_empty()
                && pinyin_search_key(&self.pinyin).contains(&pinyin_search_key(needle))
                && !pinyin_search_key(needle).is_empty())
    }
    pub fn learning_id(&self) -> String {
        if self.id < 800 {
            format!("grammar-{}:{}", usize::from(self.id) / 8 + 1, self.id % 8)
        } else {
            format!("grammar-pattern-{}", self.id)
        }
    }
}

impl CourseRepository {
    pub async fn grammar_catalogue(&self) -> Result<Vec<GrammarPatternRow>, DbError> {
        let rows: Vec<GrammarPatternRow> = self
            .0
            .query(
                r#"
SELECT
    p.id, c.id AS region, c.name AS topic, p.label,
    coalesce(p.pinyin, '') AS pinyin, p.explanation, p.short_label, p.pattern, p."function"
FROM grammar_patterns p
JOIN grammar_pattern_categories m ON m.pattern_id = p.id
JOIN grammar_categories c ON c.id = m.category_id
ORDER BY p.id
"#,
                vec![],
            )
            .await?;
        let authored = grammar_entries().collect::<Vec<_>>();
        if rows.len() != authored.len()
            || rows.iter().zip(authored).any(|(row, expected)| {
                row.id != expected.id
                    || row.region != expected.category_id
                    || row.label != expected.label
                    || row.topic != expected.category
                    || row.explanation != expected.explanation
                    || row.pinyin != expected.pinyin
                    || row.short_label.as_deref() != expected.short_label
                    || row.pattern.as_deref() != expected.pattern
                    || row.function != expected.function
            })
        {
            return Err(DbError::Decode(
                "Missing or ambiguous grammar catalogue; regenerate the dictionary".into(),
            ));
        }
        Ok(rows)
    }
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
