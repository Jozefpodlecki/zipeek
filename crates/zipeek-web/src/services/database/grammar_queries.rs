use serde::Deserialize;
use super::{Database, DbError};

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub(crate) struct GrammarPatternRow {
    pub id: u16,
    pub region: usize,
    pub topic: String,
    pub label: String,
    pub pinyin: String,
    pub explanation: String,
}

impl GrammarPatternRow {
    pub(crate) fn matches_query(&self, needle: &str) -> bool {
        [self.label.as_str(), self.explanation.as_str(), self.topic.as_str(), self.pinyin.as_str()]
            .iter().any(|text| text.to_lowercase().contains(needle))
            || (!self.pinyin.is_empty() && !needle.is_empty() && pinyin_search_key(&self.pinyin).contains(&pinyin_search_key(needle)) && !pinyin_search_key(needle).is_empty())
    }
    pub(crate) fn learning_id(&self) -> String {
        if self.id < 800 {
            format!("grammar-{}:{}", usize::from(self.id) / 8 + 1, self.id % 8)
        } else {
            format!("grammar-pattern-{}", self.id)
        }
    }
}

impl Database {
    pub(crate) async fn grammar_catalogue(&self) -> Result<Vec<GrammarPatternRow>, DbError> {
        let rows: Vec<GrammarPatternRow> = self.query(
            "SELECT p.id, c.id AS region, c.name AS topic, p.label, coalesce(p.pinyin, '') AS pinyin, p.explanation FROM grammar_patterns p JOIN grammar_pattern_categories m ON m.pattern_id = p.id JOIN grammar_categories c ON c.id = m.category_id ORDER BY p.id", vec![]).await?;
        let authored = crate::models::grammar_selection::grammar_entries().collect::<Vec<_>>();
        if rows.len() != authored.len() || rows.iter().zip(authored).any(|(row, expected)| {
            row.id != expected.id || row.region != expected.category_id || row.label != expected.label
                || row.topic != expected.category || row.explanation != expected.explanation || row.pinyin != expected.pinyin
        }) {
            return Err(DbError::Decode("Missing or ambiguous grammar catalogue; regenerate the dictionary".into()));
        }
        Ok(rows)
    }
}

fn pinyin_search_key(value: &str) -> String {
    value.to_lowercase().chars().filter_map(|ch| match ch {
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
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinyin_search_accepts_marks_and_unmarked_syllables() {
        let row = GrammarPatternRow { id: 1, region: 1, topic: "Identity".into(), label: "是 for identity".into(), pinyin: "shì".into(), explanation: "Identity statement".into() };
        assert!(row.matches_query("shi"));
        assert!(row.matches_query("shi4"));
        assert!(row.matches_query("shì"));
        assert!(row.matches_query("是"));
        assert!(!row.matches_query("ba"));
        assert_eq!(pinyin_search_key("nǚ ér"), "nver");
    }
}
