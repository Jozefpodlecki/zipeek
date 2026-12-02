pub(super) struct SqlExample {
    pub label: &'static str,
    pub sql: &'static str,
}

pub(super) const EXAMPLES: [SqlExample; 21] = [
    SqlExample {
        label: "First 10 words",
        sql: "SELECT id, simplified, pinyin FROM lexical_entries ORDER BY id LIMIT 10",
    },
    SqlExample {
        label: "Word count",
        sql: "SELECT count(*) AS word_count FROM lexical_entries",
    },
    SqlExample {
        label: "Simplified and traditional",
        sql: "SELECT simplified, traditional, pinyin FROM lexical_entries WHERE traditional IS NOT NULL LIMIT 20",
    },
    SqlExample {
        label: "Search by Hanzi",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE simplified LIKE '%学%' LIMIT 20",
    },
    SqlExample {
        label: "Search English meanings",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE d.english_text ILIKE '%learn%' LIMIT 20",
    },
    SqlExample {
        label: "HSK 2.0 level 1",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE hsk2_level = 1 LIMIT 20",
    },
    SqlExample {
        label: "HSK 3.0 level 1",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE hsk3_level = 1 LIMIT 20",
    },
    SqlExample {
        label: "HSK 2.0 counts",
        sql: "SELECT hsk2_level, count(*) AS words FROM lexical_entries WHERE hsk2_level IS NOT NULL GROUP BY hsk2_level ORDER BY hsk2_level",
    },
    SqlExample {
        label: "HSK 3.0 counts",
        sql: "SELECT hsk3_level, count(*) AS words FROM lexical_entries WHERE hsk3_level IS NOT NULL GROUP BY hsk3_level ORDER BY hsk3_level",
    },
    SqlExample {
        label: "Words without HSK",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE hsk2_level IS NULL AND hsk3_level IS NULL LIMIT 20",
    },
    SqlExample {
        label: "Shortest words",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id ORDER BY character_count, w.id LIMIT 20",
    },
    SqlExample {
        label: "Longest words",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id ORDER BY character_count DESC, w.id LIMIT 20",
    },
    SqlExample {
        label: "One-character entries",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE hanzi_count = 1 AND character_count = 1 LIMIT 20",
    },
    SqlExample {
        label: "Four-character entries",
        sql: "SELECT w.simplified, w.pinyin, d.english_text FROM lexical_entries w JOIN word_search_documents d ON d.word_id=w.id WHERE hanzi_count = 4 AND character_count = 4 LIMIT 20",
    },
    SqlExample {
        label: "Common frequency",
        sql: "SELECT simplified, pinyin, frequency_rank FROM lexical_entries WHERE frequency_rank IS NOT NULL ORDER BY frequency_rank ASC LIMIT 20",
    },
    SqlExample {
        label: "Part-of-speech counts",
        sql: "SELECT p.code AS part_of_speech, count(DISTINCT s.entry_id) AS words FROM lexical_senses s JOIN lexical_sense_pos p ON p.sense_id=s.id GROUP BY p.code ORDER BY words DESC LIMIT 20",
    },
    SqlExample {
        label: "Duplicate Hanzi readings",
        sql: "SELECT simplified, count(*) AS readings FROM lexical_entries GROUP BY simplified HAVING count(*) > 1 ORDER BY readings DESC LIMIT 20",
    },
    SqlExample {
        label: "Missing English glosses",
        sql: "SELECT w.simplified, w.pinyin FROM lexical_entries w WHERE NOT EXISTS (SELECT 1 FROM lexical_senses s JOIN lexical_glosses g ON g.sense_id=s.id WHERE s.entry_id=w.id) LIMIT 20",
    },
    SqlExample {
        label: "Dictionary tables",
        sql: "SELECT table_name FROM information_schema.tables ORDER BY table_name LIMIT 50",
    },
    SqlExample {
        label: "Relationship resolution",
        sql: "SELECT kind, COUNT(*) AS total FROM lexical_relations GROUP BY 1 ORDER BY total DESC",
    },
    SqlExample {
        label: "Database storage",
        sql: "SELECT database_size, block_size, total_blocks, used_blocks, wal_size FROM pragma_database_size()",
    },
];

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use super::*;
    use crate::pages::system::debug::sql::bounded_select;

    #[test]
    fn examples_are_unique_and_bounded() {
        let mut labels = BTreeSet::new();
        assert_eq!(EXAMPLES.len(), 21);
        for example in EXAMPLES {
            assert!(labels.insert(example.label));
            assert!(bounded_select(example.sql).is_ok(), "{}", example.label);
        }
    }
}
