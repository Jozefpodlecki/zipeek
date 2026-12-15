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
    "exercise_assessment_services",
    "exercise_capability_requirements",
    "exercise_capability_types",
    "exercise_categories",
    "exercise_definitions",
    "exercise_external_services",
    "exercise_feedback",
    "exercise_feedback_types",
    "exercise_hosts",
    "exercise_implementations",
    "exercise_interaction_types",
    "exercise_interactions",
    "exercise_material_capabilities",
    "exercise_modalities",
    "exercise_preparation_kinds",
    "exercise_preparation_services",
    "exercise_preparations",
    "exercise_presentation_types",
    "exercise_presentations",
    "exercise_response_types",
    "exercise_responses",
    "exercise_session_hosts",
    "exercise_stimuli",
    "exercise_stimulus_types",
    "exercise_variant_stimuli",
    "exercise_variants",
    "exercise_verdict_authorities",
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
    "visual_assessment_outcomes",
    "visual_assessment_representations",
    "visual_assessments",
    "visual_families",
    "visual_family_aliases",
    "visual_family_members",
    "visual_interpretation_types",
    "visual_methodologies",
    "visual_methodology_kinds",
    "visual_representation_kinds",
    "visual_representations",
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
    ('exercise_categories', 'id', 'UTINYINT', 'NO'),
    ('exercise_categories', 'code', 'VARCHAR', 'NO'),
    ('exercise_categories', 'title', 'VARCHAR', 'NO'),
    ('exercise_categories', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_interaction_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_interaction_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_material_capabilities', 'id', 'UTINYINT', 'NO'),
    ('exercise_material_capabilities', 'code', 'VARCHAR', 'NO'),
    ('exercise_verdict_authorities', 'id', 'UTINYINT', 'NO'),
    ('exercise_verdict_authorities', 'code', 'VARCHAR', 'NO'),
    ('exercise_external_services', 'id', 'UTINYINT', 'NO'),
    ('exercise_external_services', 'code', 'VARCHAR', 'NO'),
    ('exercise_preparation_kinds', 'id', 'UTINYINT', 'NO'),
    ('exercise_preparation_kinds', 'code', 'VARCHAR', 'NO'),
    ('exercise_session_hosts', 'id', 'UTINYINT', 'NO'),
    ('exercise_session_hosts', 'code', 'VARCHAR', 'NO'),
    ('exercise_implementations', 'id', 'USMALLINT', 'NO'),
    ('exercise_implementations', 'code', 'VARCHAR', 'NO'),
    ('exercise_implementations', 'contract_version', 'UINTEGER', 'NO'),
    ('exercise_definitions', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'implementation_id', 'USMALLINT', 'NO'),
    ('exercise_definitions', 'category_id', 'UTINYINT', 'NO'),
    ('exercise_definitions', 'material_capability_id', 'UTINYINT', 'NO'),
    ('exercise_definitions', 'verdict_authority_id', 'UTINYINT', 'NO'),
    ('exercise_definitions', 'title', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'presentation_description', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'icon_code', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'configuration_tab', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'quick', 'BOOLEAN', 'NO'),
    ('exercise_definitions', 'configuration_order', 'UINTEGER', 'NO'),
    ('exercise_definitions', 'playlist_order', 'UINTEGER', 'NO'),
    ('exercise_definitions', 'description', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'visible_input_contract', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'learner_output_contract', 'VARCHAR', 'NO'),
    ('exercise_definitions', 'enabled', 'BOOLEAN', 'NO'),
    ('exercise_stimulus_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_stimulus_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_presentation_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_presentation_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_response_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_response_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_feedback_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_feedback_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_capability_types', 'id', 'UTINYINT', 'NO'),
    ('exercise_capability_types', 'code', 'VARCHAR', 'NO'),
    ('exercise_stimuli', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_stimuli', 'role', 'VARCHAR', 'NO'),
    ('exercise_stimuli', 'type_id', 'UTINYINT', 'NO'),
    ('exercise_stimuli', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_stimuli', 'optional', 'BOOLEAN', 'NO'),
    ('exercise_stimuli', 'repeated', 'BOOLEAN', 'NO'),
    ('exercise_presentations', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_presentations', 'role', 'VARCHAR', 'NO'),
    ('exercise_presentations', 'type_id', 'UTINYINT', 'NO'),
    ('exercise_presentations', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_presentations', 'optional', 'BOOLEAN', 'NO'),
    ('exercise_presentations', 'repeated', 'BOOLEAN', 'NO'),
    ('exercise_responses', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_responses', 'role', 'VARCHAR', 'NO'),
    ('exercise_responses', 'type_id', 'UTINYINT', 'NO'),
    ('exercise_responses', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_responses', 'optional', 'BOOLEAN', 'NO'),
    ('exercise_responses', 'repeated', 'BOOLEAN', 'NO'),
    ('exercise_interactions', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_interactions', 'role', 'VARCHAR', 'NO'),
    ('exercise_interactions', 'mechanic_id', 'UTINYINT', 'NO'),
    ('exercise_interactions', 'response_role', 'VARCHAR', 'NO'),
    ('exercise_interactions', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_interactions', 'alternative_group', 'VARCHAR', 'YES'),
    ('exercise_modalities', 'id', 'UTINYINT', 'NO'),
    ('exercise_modalities', 'code', 'VARCHAR', 'NO'),
    ('exercise_variants', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_variants', 'code', 'VARCHAR', 'NO'),
    ('exercise_variants', 'ordinal', 'UINTEGER', 'NO'),
    ('exercise_variant_stimuli', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_variant_stimuli', 'variant_code', 'VARCHAR', 'NO'),
    ('exercise_variant_stimuli', 'stimulus_role', 'VARCHAR', 'NO'),
    ('exercise_variant_stimuli', 'modality_id', 'UTINYINT', 'NO'),
    ('exercise_preparations', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_preparations', 'preparation_id', 'UTINYINT', 'NO'),
    ('exercise_preparations', 'is_default', 'BOOLEAN', 'NO'),
    ('exercise_preparation_services', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_preparation_services', 'preparation_id', 'UTINYINT', 'NO'),
    ('exercise_preparation_services', 'service_id', 'UTINYINT', 'NO'),
    ('exercise_hosts', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_hosts', 'host_id', 'UTINYINT', 'NO'),
    ('exercise_assessment_services', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_assessment_services', 'type_id', 'UTINYINT', 'NO'),
    ('exercise_feedback', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_feedback', 'type_id', 'UTINYINT', 'NO'),
    ('exercise_capability_requirements', 'exercise_code', 'VARCHAR', 'NO'),
    ('exercise_capability_requirements', 'type_id', 'UTINYINT', 'NO'),
    ('visual_assessment_outcomes', 'id', 'UTINYINT', 'NO'),
    ('visual_assessment_outcomes', 'code', 'VARCHAR', 'NO'),
    ('visual_assessment_representations', 'methodology_id', 'VARCHAR', 'NO'),
    ('visual_assessment_representations', 'version', 'UINTEGER', 'NO'),
    ('visual_assessment_representations', 'sense_id', 'UINTEGER', 'NO'),
    ('visual_assessment_representations', 'representation_id', 'VARCHAR', 'NO'),
    ('visual_assessment_representations', 'interpretation_id', 'UTINYINT', 'NO'),
    ('visual_assessment_representations', 'rationale', 'VARCHAR', 'NO'),
    ('visual_assessment_representations', 'rank', 'UINTEGER', 'NO'),
    ('visual_assessment_representations', 'review_status', 'VARCHAR', 'NO'),
    ('visual_assessments', 'methodology_id', 'VARCHAR', 'NO'),
    ('visual_assessments', 'version', 'UINTEGER', 'NO'),
    ('visual_assessments', 'entry_id', 'UINTEGER', 'NO'),
    ('visual_assessments', 'sense_id', 'UINTEGER', 'NO'),
    ('visual_assessments', 'outcome_id', 'UTINYINT', 'NO'),
    ('visual_assessments', 'rationale', 'VARCHAR', 'NO'),
    ('visual_assessments', 'input_sha256', 'VARCHAR', 'NO'),
    ('visual_assessments', 'input_current', 'BOOLEAN', 'NO'),
    ('visual_assessments', 'origin', 'VARCHAR', 'NO'),
    ('visual_assessments', 'model_provider', 'VARCHAR', 'YES'),
    ('visual_assessments', 'model_name', 'VARCHAR', 'YES'),
    ('visual_assessments', 'proposal_sha256', 'VARCHAR', 'YES'),
    ('visual_assessments', 'review_status', 'VARCHAR', 'NO'),
    ('visual_families', 'family_id', 'VARCHAR', 'NO'),
    ('visual_families', 'label', 'VARCHAR', 'NO'),
    ('visual_families', 'normalized_label', 'VARCHAR', 'NO'),
    ('visual_families', 'definition', 'VARCHAR', 'NO'),
    ('visual_families', 'origin', 'VARCHAR', 'NO'),
    ('visual_families', 'model_provider', 'VARCHAR', 'YES'),
    ('visual_families', 'model_name', 'VARCHAR', 'YES'),
    ('visual_families', 'proposal_sha256', 'VARCHAR', 'YES'),
    ('visual_families', 'review_status', 'VARCHAR', 'NO'),
    ('visual_family_aliases', 'normalized_alias', 'VARCHAR', 'NO'),
    ('visual_family_aliases', 'family_id', 'VARCHAR', 'NO'),
    ('visual_family_aliases', 'alias', 'VARCHAR', 'NO'),
    ('visual_family_members', 'representation_id', 'VARCHAR', 'NO'),
    ('visual_family_members', 'family_id', 'VARCHAR', 'NO'),
    ('visual_interpretation_types', 'id', 'UTINYINT', 'NO'),
    ('visual_interpretation_types', 'code', 'VARCHAR', 'NO'),
    ('visual_methodologies', 'methodology_id', 'VARCHAR', 'NO'),
    ('visual_methodologies', 'version', 'UINTEGER', 'NO'),
    ('visual_methodologies', 'description', 'VARCHAR', 'NO'),
    ('visual_methodologies', 'max_subject_chars', 'UINTEGER', 'NO'),
    ('visual_methodologies', 'max_rationale_chars', 'UINTEGER', 'NO'),
    ('visual_methodologies', 'max_family_memberships', 'UINTEGER', 'NO'),
    ('visual_methodologies', 'max_representations', 'UINTEGER', 'NO'),
    ('visual_methodologies', 'fingerprint_contract', 'VARCHAR', 'NO'),
    ('visual_methodologies', 'definition_sha256', 'VARCHAR', 'NO'),
    ('visual_methodology_kinds', 'methodology_id', 'VARCHAR', 'NO'),
    ('visual_methodology_kinds', 'version', 'UINTEGER', 'NO'),
    ('visual_methodology_kinds', 'kind_id', 'UTINYINT', 'NO'),
    ('visual_methodology_kinds', 'description', 'VARCHAR', 'NO'),
    ('visual_representation_kinds', 'id', 'UTINYINT', 'NO'),
    ('visual_representation_kinds', 'code', 'VARCHAR', 'NO'),
    ('visual_representations', 'representation_id', 'VARCHAR', 'NO'),
    ('visual_representations', 'kind_id', 'UTINYINT', 'NO'),
    ('visual_representations', 'visual_subject', 'VARCHAR', 'NO'),
    ('visual_representations', 'origin', 'VARCHAR', 'NO'),
    ('visual_representations', 'model_provider', 'VARCHAR', 'YES'),
    ('visual_representations', 'model_name', 'VARCHAR', 'YES'),
    ('visual_representations', 'proposal_sha256', 'VARCHAR', 'YES'),
    ('visual_representations', 'review_status', 'VARCHAR', 'NO'),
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
    ('difficulty_assessments', 'input_sha256', 'VARCHAR', 'YES'),
    ('difficulty_assessments', 'input_current', 'BOOLEAN', 'NO'),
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
