use thiserror::Error;

pub const SCHEMA_SQL: &str = include_str!("schema.sql");
pub const DICTIONARY_SCHEMA_VERSION: u32 = 1;

const REQUIRED_TABLES: &[&str] = &[
    "ambient_characters",
    "categories",
    "character_components",
    "character_decompositions",
    "character_gloss_candidates",
    "character_radicals",
    "character_readings",
    "character_stroke_counts",
    "character_stroke_references",
    "characters",
    "data_sources",
    "dictionary_schema",
    "difficulty_assessment_values",
    "difficulty_assessments",
    "difficulty_calibration_examples",
    "difficulty_calibration_values",
    "difficulty_frameworks",
    "difficulty_levels",
    "difficulty_metric_rubrics",
    "difficulty_metrics",
    "entry_example_sentences",
    "example_sentence_sources",
    "example_sentences",
    "grammar_categories",
    "grammar_pattern_categories",
    "grammar_pattern_relations",
    "grammar_patterns",
    "grammar_teaching",
    "hanzi_build_layouts",
    "lexical_authored_entries",
    "lexical_classifiers",
    "lexical_entries",
    "lexical_form_senses",
    "lexical_forms",
    "lexical_glosses",
    "lexical_grammar_links",
    "lexical_metadata",
    "lexical_raw_records",
    "lexical_relations",
    "lexical_retired_ids",
    "lexical_search_updates",
    "lexical_sense_categories",
    "lexical_sense_pos",
    "lexical_sense_qualifiers",
    "lexical_sense_regions",
    "lexical_senses",
    "lexical_source_omissions",
    "lexical_source_references",
    "lexical_source_resolutions",
    "lexical_source_snapshots",
    "material_character_members",
    "material_grammar_members",
    "material_member_lookup",
    "material_pinyin_members",
    "material_progress_manifest",
    "material_radical_members",
    "material_sets",
    "material_vocabulary_members",
    "parts_of_speech",
    "pinyin_examples",
    "pinyin_items",
    "pinyin_syllable_candidates",
    "radical_forms",
    "radicals",
    "word_characters",
    "word_english_glosses",
    "word_search_documents",
    "word_search_keys",
    "word_summaries",
    "world_feature_sets",
    "world_features",
    "world_regions",
];

const REQUIRED_COLUMNS: &str = r#"
    ('ambient_characters', 'position', 'UINTEGER', 'NO'),
    ('ambient_characters', 'character', 'VARCHAR', 'NO'),
    ('material_member_lookup', 'domain', 'VARCHAR', 'NO'),
    ('material_member_lookup', 'item_id', 'VARCHAR', 'NO'),
    ('material_member_lookup', 'set_id', 'VARCHAR', 'NO'),
    ('material_progress_manifest', 'set_id', 'VARCHAR', 'NO'),
    ('material_progress_manifest', 'total_items', 'UINTEGER', 'NO'),
    ('material_progress_manifest', 'membership_fingerprint', 'VARCHAR', 'NO'),
    ('example_sentences', 'id', 'UINTEGER', 'NO'),
    ('example_sentences', 'chinese', 'VARCHAR', 'NO'),
    ('example_sentences', 'traditional', 'VARCHAR', 'YES'),
    ('example_sentences', 'english', 'VARCHAR', 'YES'),
    ('example_sentences', 'pinyin', 'VARCHAR', 'YES'),
    ('example_sentences', 'source_kind', 'VARCHAR', 'NO'),
    ('example_sentences', 'model_provider', 'VARCHAR', 'YES'),
    ('example_sentences', 'model_name', 'VARCHAR', 'YES'),
    ('example_sentences', 'review_status', 'VARCHAR', 'NO'),
    ('entry_example_sentences', 'entry_id', 'UINTEGER', 'NO'),
    ('entry_example_sentences', 'sentence_id', 'UINTEGER', 'NO'),
    ('entry_example_sentences', 'sense_id', 'UINTEGER', 'YES'),
    ('entry_example_sentences', 'sense_key', 'UINTEGER', 'NO'),
    ('entry_example_sentences', 'display_order', 'UINTEGER', 'NO'),
    ('example_sentence_sources', 'sentence_id', 'UINTEGER', 'NO'),
    ('example_sentence_sources', 'reference_order', 'UINTEGER', 'NO'),
    ('example_sentence_sources', 'snapshot_id', 'UINTEGER', 'NO'),
    ('example_sentence_sources', 'record_id', 'UINTEGER', 'NO'),
    ('example_sentence_sources', 'original_text', 'VARCHAR', 'YES'),
    ('lexical_entries', 'id', 'UINTEGER', 'NO'),
    ('lexical_entries', 'simplified', 'VARCHAR', 'NO'),
    ('lexical_entries', 'traditional', 'VARCHAR', 'NO'),
    ('lexical_entries', 'pinyin', 'VARCHAR', 'NO'),
    ('lexical_entries', 'pinyin_numeric', 'VARCHAR', 'NO'),
    ('lexical_entries', 'hsk2_level', 'UTINYINT', 'YES'),
    ('lexical_entries', 'hsk3_level', 'UTINYINT', 'YES'),
    ('lexical_entries', 'frequency_rank', 'UINTEGER', 'YES'),
    ('lexical_entries', 'kind', 'VARCHAR', 'NO'),
    ('lexical_entries', 'expression_subtype', 'VARCHAR', 'YES'),
    ('lexical_entries', 'literal_gloss', 'VARCHAR', 'YES'),
    ('lexical_entries', 'origin', 'VARCHAR', 'YES'),
    ('lexical_entries', 'story', 'VARCHAR', 'YES'),
    ('lexical_entries', 'review_status', 'VARCHAR', 'NO'),
    ('lexical_entries', 'hanzi_count', 'USMALLINT', 'NO'),
    ('lexical_entries', 'character_count', 'USMALLINT', 'NO'),
    ('lexical_senses', 'id', 'UINTEGER', 'NO'),
    ('lexical_senses', 'entry_id', 'UINTEGER', 'NO'),
    ('lexical_senses', 'sense_order', 'INTEGER', 'NO'),
    ('lexical_senses', 'definition', 'VARCHAR', 'YES'),
    ('lexical_senses', 'definition_zh', 'VARCHAR', 'YES'),
    ('lexical_senses', 'usage_note', 'VARCHAR', 'YES'),
    ('lexical_glosses', 'sense_id', 'UINTEGER', 'NO'),
    ('lexical_glosses', 'gloss_order', 'INTEGER', 'NO'),
    ('lexical_glosses', 'gloss', 'VARCHAR', 'NO'),
    ('lexical_sense_pos', 'sense_id', 'UINTEGER', 'NO'),
    ('lexical_sense_pos', 'code', 'VARCHAR', 'NO'),
    ('lexical_sense_categories', 'sense_id', 'UINTEGER', 'NO'),
    ('lexical_sense_categories', 'category_id', 'UINTEGER', 'NO'),
    ('word_english_glosses', 'word_id', 'UINTEGER', 'NO'),
    ('word_english_glosses', 'normalized_gloss', 'VARCHAR', 'NO'),
    ('word_summaries', 'word_id', 'UINTEGER', 'NO'),
    ('word_summaries', 'english', 'VARCHAR', 'YES'),
    ('word_summaries', 'first_english', 'VARCHAR', 'YES'),
    ('word_summaries', 'part_of_speech', 'VARCHAR', 'YES'),
    ('word_search_documents', 'word_id', 'UINTEGER', 'NO'),
    ('word_search_documents', 'english_text', 'VARCHAR', 'NO'),
    ('word_search_keys', 'word_id', 'UINTEGER', 'NO'),
    ('word_search_keys', 'form_order', 'INTEGER', 'NO'),
    ('word_search_keys', 'simplified', 'VARCHAR', 'NO'),
    ('word_search_keys', 'traditional', 'VARCHAR', 'NO'),
    ('word_search_keys', 'pinyin_plain', 'VARCHAR', 'NO'),
    ('word_search_keys', 'pinyin_numeric', 'VARCHAR', 'NO'),
    ('lexical_forms', 'entry_id', 'UINTEGER', 'NO'),
    ('lexical_forms', 'form_order', 'INTEGER', 'NO'),
    ('lexical_forms', 'kind', 'VARCHAR', 'NO'),
    ('lexical_forms', 'simplified', 'VARCHAR', 'NO'),
    ('lexical_forms', 'traditional', 'VARCHAR', 'NO'),
    ('lexical_forms', 'pinyin', 'VARCHAR', 'NO'),
    ('lexical_forms', 'hsk2_level', 'UTINYINT', 'YES'),
    ('lexical_forms', 'hsk3_level', 'UTINYINT', 'YES'),
    ('grammar_patterns', 'short_label', 'VARCHAR', 'YES'),
    ('grammar_patterns', 'pattern', 'VARCHAR', 'YES'),
    ('grammar_patterns', 'function', 'VARCHAR', 'YES'),
    ('difficulty_frameworks', 'framework_id', 'VARCHAR', 'NO'),
    ('difficulty_frameworks', 'version', 'UINTEGER', 'NO'),
    ('difficulty_levels', 'level', 'UTINYINT', 'NO'),
    ('difficulty_metrics', 'metric_id', 'VARCHAR', 'NO'),
    ('difficulty_metrics', 'weight', 'UTINYINT', 'NO'),
    ('difficulty_metric_rubrics', 'score', 'UTINYINT', 'NO'),
    ('difficulty_calibration_examples', 'example_order', 'UINTEGER', 'NO'),
    ('difficulty_calibration_values', 'score', 'UTINYINT', 'YES'),
    ('difficulty_assessments', 'target_key', 'VARCHAR', 'NO'),
    ('difficulty_assessments', 'entity_type', 'VARCHAR', 'NO'),
    ('difficulty_assessments', 'character', 'VARCHAR', 'YES'),
    ('difficulty_assessments', 'entry_id', 'UINTEGER', 'YES'),
    ('difficulty_assessments', 'sense_id', 'UINTEGER', 'YES'),
    ('difficulty_assessments', 'pattern_id', 'INTEGER', 'YES'),
    ('difficulty_assessments', 'review_status', 'VARCHAR', 'NO'),
    ('difficulty_assessments', 'assessed_weight', 'UTINYINT', 'NO'),
    ('difficulty_assessments', 'score_hundredths', 'USMALLINT', 'YES'),
    ('difficulty_assessments', 'level', 'UTINYINT', 'YES'),
    ('difficulty_assessment_values', 'metric_id', 'VARCHAR', 'NO'),
    ('difficulty_assessment_values', 'score', 'UTINYINT', 'YES'),
    ('difficulty_assessment_values', 'rationale', 'VARCHAR', 'YES'),
    ('dictionary_schema', 'version', 'UINTEGER', 'NO')
"#;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum DictionarySchemaError {
    #[error(
        "Dictionary schema contract has {mismatches} mismatches; regenerate and install the dictionary (expected schema version {expected_version})"
    )]
    Incompatible {
        mismatches: u32,
        expected_version: u32,
    },
    #[error("Dictionary schema verification did not return exactly one result")]
    MissingResult,
}

pub struct DictionarySchema;

impl DictionarySchema {
    /// One authoritative query for both the strict mismatch count and diagnostics.
    pub fn structure_details_query() -> String {
        let tables = REQUIRED_TABLES
            .iter()
            .map(|table| format!("('{table}')"))
            .collect::<Vec<_>>()
            .join(",\n            ");
        format!(
            r#"
WITH expected_tables AS (
    SELECT * FROM (VALUES {tables}) AS expected(table_name)
), expected_columns AS (
    SELECT * FROM (VALUES {REQUIRED_COLUMNS})
        AS expected(table_name, column_name, data_type, is_nullable)
), actual_tables AS (
    SELECT table_name, table_type FROM information_schema.tables
    WHERE table_catalog = current_database() AND table_schema = 'main'
), actual_columns AS (
    SELECT table_name, column_name, data_type, is_nullable FROM information_schema.columns
    WHERE table_catalog = current_database() AND table_schema = 'main'
)
SELECT 'table' AS kind, expected.table_name, CAST(NULL AS VARCHAR) AS column_name,
       'BASE TABLE' AS expected, actual.table_type AS actual
FROM expected_tables AS expected
LEFT JOIN actual_tables AS actual ON actual.table_name = expected.table_name
WHERE actual.table_type IS DISTINCT FROM 'BASE TABLE'
UNION ALL
SELECT 'column', expected.table_name, expected.column_name,
       expected.data_type || CASE WHEN expected.is_nullable = 'NO' THEN ' NOT NULL' ELSE ' NULL' END,
       actual.data_type || CASE WHEN actual.is_nullable = 'NO' THEN ' NOT NULL' ELSE ' NULL' END
FROM expected_columns AS expected
LEFT JOIN actual_columns AS actual
    ON actual.table_name = expected.table_name AND actual.column_name = expected.column_name
WHERE actual.data_type IS DISTINCT FROM expected.data_type
   OR actual.is_nullable IS DISTINCT FROM expected.is_nullable
UNION ALL
SELECT 'view', 'category_ancestry', NULL, 'VIEW', NULL
WHERE NOT EXISTS (
    SELECT 1 FROM information_schema.views
    WHERE table_catalog = current_database()
      AND table_schema = 'main' AND table_name = 'category_ancestry'
)
"#
        )
    }

    pub fn structure_query() -> String {
        format!("SELECT CAST(count(*) AS INTEGER) AS mismatches FROM ({}) AS contract",
            Self::structure_details_query())
    }

    pub fn version_details_query() -> String {
        let version = DICTIONARY_SCHEMA_VERSION;
        format!(
            r#"
SELECT count(*) AS row_count,
       count(*) FILTER (WHERE version = {version}) AS matching_rows,
       CAST(min(version) AS VARCHAR) AS minimum_version,
       CAST(max(version) AS VARCHAR) AS maximum_version
FROM dictionary_schema
"#
        )
    }

    pub fn version_query() -> String {
        format!("SELECT CAST(CASE WHEN row_count = 1 AND matching_rows = 1 THEN 0 ELSE 1 END AS INTEGER) AS mismatches FROM ({}) AS contract",
            Self::version_details_query())
    }

    pub fn validate(mismatches: u32) -> Result<(), DictionarySchemaError> {
        if mismatches == 0 {
            return Ok(());
        }
        Err(DictionarySchemaError::Incompatible {
            mismatches,
            expected_version: DICTIONARY_SCHEMA_VERSION,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_tables_match_the_authoritative_ddl() {
        let mut tables = SCHEMA_SQL
            .lines()
            .filter_map(|line| line.strip_prefix("CREATE TABLE "))
            .map(|line| line.split_once('(').expect("table definition").0.trim())
            .collect::<Vec<_>>();
        tables.sort_unstable();
        assert_eq!(tables.as_slice(), REQUIRED_TABLES);
    }

    #[test]
    fn nonzero_mismatch_counts_are_rejected() {
        assert!(DictionarySchema::validate(0).is_ok());
        assert!(matches!(
            DictionarySchema::validate(1),
            Err(DictionarySchemaError::Incompatible { mismatches: 1, .. })
        ));
    }
}
