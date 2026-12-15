pub const TABLES: &str = r#"
SELECT
    table_name
FROM duckdb_tables()
WHERE database_name = current_database()
  AND schema_name = 'main'
  AND NOT internal
ORDER BY table_name
"#;

pub const ROWS: &str = r#"
SELECT
    to_json(lexical_entries)::VARCHAR
FROM lexical_entries
ORDER BY id
"#;

pub const DATA_SOURCES: &str = r#"
SELECT
    to_json(data_sources)::VARCHAR
FROM data_sources
ORDER BY source_id
"#;

pub const CHARACTER_DECOMPOSITIONS: &str = r#"
SELECT to_json(character_decompositions)::VARCHAR
FROM character_decompositions
ORDER BY token
"#;

pub const CHARACTER_COMPONENTS: &str = r#"
SELECT to_json(character_components)::VARCHAR
FROM character_components
ORDER BY token, component_order
"#;

pub const HANZI_BUILD_LAYOUTS: &str = r#"
SELECT to_json(hanzi_build_layouts)::VARCHAR
FROM hanzi_build_layouts
ORDER BY character
"#;

pub const STROKE_REFERENCES: &str = r#"
SELECT
    to_json(character_stroke_references)::VARCHAR
FROM character_stroke_references
ORDER BY character
"#;

pub const RADICALS: &str = r#"
SELECT
    to_json(radicals)::VARCHAR
FROM radicals
ORDER BY radical_number
"#;
pub const RADICAL_FORMS: &str = r#"
SELECT
    to_json(radical_forms)::VARCHAR
FROM radical_forms
ORDER BY radical_number, source_radical_key, source_id
"#;
pub const CHARACTER_RADICALS: &str = r#"
SELECT
    to_json(character_radicals)::VARCHAR
FROM character_radicals
ORDER BY character, radical_number, source_radical_key, relation_kind, source_id
"#;
pub const STROKE_COUNTS: &str = r#"
SELECT
    to_json(character_stroke_counts)::VARCHAR
FROM character_stroke_counts
ORDER BY character, source_id
"#;

pub const PROVERBS: &str = r#"
SELECT to_json(lexical_entries)::VARCHAR FROM lexical_entries
WHERE kind = 'proverb' AND review_status = 'reviewed' ORDER BY id
"#;

pub const WORD_ENGLISH_GLOSSES: &str = r#"
SELECT to_json(word_english_glosses)::VARCHAR
FROM word_english_glosses
ORDER BY word_id, normalized_gloss
"#;

pub const WORD_SUMMARIES: &str = r#"
SELECT to_json(word_summaries)::VARCHAR
FROM word_summaries
ORDER BY word_id
"#;

pub const SEARCH_DOCUMENTS: &str = r#"
SELECT
    to_json(word_search_documents)::VARCHAR
FROM word_search_documents
ORDER BY word_id
"#;

pub const SEARCH_KEYS: &str = r#"
SELECT
    to_json(word_search_keys)::VARCHAR
FROM word_search_keys
ORDER BY word_id, form_order
"#;

pub const CHARACTERS: &str = r#"
SELECT
    to_json(characters)::VARCHAR
FROM characters
ORDER BY unicode_scalar
"#;

pub const PINYIN_SYLLABLE_CANDIDATES: &str = r#"
SELECT
    to_json(pinyin_syllable_candidates)::VARCHAR
FROM pinyin_syllable_candidates
ORDER BY pinyin_numeric
"#;

pub const CHARACTER_GLOSS_CANDIDATES: &str = r#"
SELECT
    to_json(character_gloss_candidates)::VARCHAR
FROM character_gloss_candidates
ORDER BY character, source_word_id, sense_order
"#;

pub const CHARACTER_READINGS: &str = r#"
SELECT
    to_json(character_readings)::VARCHAR
FROM character_readings
ORDER BY character, pinyin_numeric
"#;

pub const WORD_CHARACTERS: &str = r#"
SELECT
    to_json(word_characters)::VARCHAR
FROM word_characters
ORDER BY word_id, character_position
"#;

pub const CATEGORIES: &str = r#"
SELECT
    to_json(categories)::VARCHAR
FROM categories
ORDER BY slug
"#;

pub const COLUMNS: &str = r#"
SELECT
    to_json(
        struct_pack(name := column_name, type := data_type, nullable := is_nullable, position := ordinal_position))::VARCHAR
FROM information_schema.columns
WHERE table_catalog = current_database()
  AND table_name = 'lexical_entries'
ORDER BY ordinal_position
"#;

pub const CONSTRAINTS: &str = r#"
SELECT
    to_json(
        struct_pack(kind := constraint_type, definition := constraint_text, columns := constraint_column_names))::VARCHAR
FROM duckdb_constraints()
WHERE database_name = current_database()
  AND table_name = 'lexical_entries'
ORDER BY constraint_type, constraint_text
"#;

pub const INDEXES: &str = r#"
SELECT
    to_json(
        struct_pack(name := index_name, unique_index := is_unique, primary_index := is_primary, expressions := expressions))::VARCHAR
FROM duckdb_indexes()
WHERE database_name = current_database()
  AND table_name = 'lexical_entries'
ORDER BY index_name
"#;

pub const GRAMMAR_CATEGORIES: &str =
    "SELECT to_json(grammar_categories)::VARCHAR FROM grammar_categories ORDER BY id";

pub const GRAMMAR_PATTERNS: &str =
    "SELECT to_json(grammar_patterns)::VARCHAR FROM grammar_patterns ORDER BY id";

pub const GRAMMAR_PATTERN_CATEGORIES: &str = "SELECT to_json(grammar_pattern_categories)::VARCHAR FROM grammar_pattern_categories ORDER BY pattern_id, category_id";

pub const GRAMMAR_PATTERN_RELATIONS: &str = "SELECT to_json(grammar_pattern_relations)::VARCHAR FROM grammar_pattern_relations ORDER BY pattern_id, related_pattern_id, relation";

pub const PARTS_OF_SPEECH: &str =
    "SELECT to_json(parts_of_speech)::VARCHAR FROM parts_of_speech ORDER BY code";

macro_rules! snapshot_queries {
    ($($table:literal),+ $(,)?) => { &[$(($table, concat!("SELECT to_json(t)::VARCHAR FROM ", $table, " AS t ORDER BY 1"))),+] };
}
pub const LEXICAL_TABLES: &[(&str, &str)] = snapshot_queries!(
    "lexical_metadata",
    "lexical_source_snapshots",
    "lexical_search_updates",
    "lexical_authored_entries",
    "lexical_raw_records",
    "lexical_source_resolutions",
    "lexical_retired_ids",
    "lexical_source_omissions",
    "lexical_senses",
    "lexical_glosses",
    "lexical_sense_pos",
    "lexical_sense_categories",
    "lexical_sense_qualifiers",
    "lexical_sense_regions",
    "lexical_forms",
    "lexical_form_senses",
    "lexical_classifiers",
    "lexical_grammar_links",
    "lexical_relations",
    "example_sentences",
    "entry_example_sentences",
    "example_sentence_sources",
    "difficulty_frameworks",
    "difficulty_levels",
    "difficulty_metrics",
    "difficulty_metric_rubrics",
    "difficulty_calibration_examples",
    "difficulty_calibration_values",
    "difficulty_assessments",
    "difficulty_assessment_values",
    "visual_representation_kinds",
    "visual_interpretation_types",
    "visual_assessment_outcomes",
    "visual_methodologies",
    "visual_methodology_kinds",
    "visual_families",
    "visual_family_aliases",
    "visual_representations",
    "visual_family_members",
    "visual_assessments",
    "visual_assessment_representations",
    "lexical_source_references"
);

pub const EXERCISE_TABLES: &[(&str, &str)] = snapshot_queries!(
    "exercise_categories",
    "exercise_interaction_types",
    "exercise_material_capabilities",
    "exercise_verdict_authorities",
    "exercise_external_services",
    "exercise_preparation_kinds",
    "exercise_session_hosts",
    "exercise_implementations",
    "exercise_definitions",
    "exercise_stimulus_types",
    "exercise_presentation_types",
    "exercise_response_types",
    "exercise_feedback_types",
    "exercise_capability_types",
    "exercise_stimuli",
    "exercise_presentations",
    "exercise_responses",
    "exercise_interactions",
    "exercise_modalities",
    "exercise_variants",
    "exercise_variant_stimuli",
    "exercise_preparations",
    "exercise_preparation_services",
    "exercise_hosts",
    "exercise_assessment_services",
    "exercise_feedback",
    "exercise_capability_requirements",
);

pub const WORLD_TABLES: &[(&str, &str)] = &[
    (
        "world_regions",
        "SELECT to_json(world_regions)::VARCHAR FROM world_regions ORDER BY display_order",
    ),
    (
        "world_features",
        "SELECT to_json(world_features)::VARCHAR FROM world_features ORDER BY region_id, display_order",
    ),
    (
        "material_sets",
        "SELECT to_json(material_sets)::VARCHAR FROM material_sets ORDER BY display_order",
    ),
    (
        "world_feature_sets",
        "SELECT to_json(world_feature_sets)::VARCHAR FROM world_feature_sets ORDER BY feature_id, display_order",
    ),
    (
        "pinyin_items",
        "SELECT to_json(pinyin_items)::VARCHAR FROM pinyin_items ORDER BY id",
    ),
    (
        "pinyin_examples",
        "SELECT to_json(pinyin_examples)::VARCHAR FROM pinyin_examples ORDER BY item_id, position",
    ),
    (
        "grammar_teaching",
        "SELECT to_json(grammar_teaching)::VARCHAR FROM grammar_teaching ORDER BY id",
    ),
    (
        "material_vocabulary_members",
        "SELECT to_json(material_vocabulary_members)::VARCHAR FROM material_vocabulary_members ORDER BY set_id, position",
    ),
    (
        "material_grammar_members",
        "SELECT to_json(material_grammar_members)::VARCHAR FROM material_grammar_members ORDER BY set_id, position",
    ),
    (
        "material_character_members",
        "SELECT to_json(material_character_members)::VARCHAR FROM material_character_members ORDER BY set_id, position",
    ),
    (
        "material_radical_members",
        "SELECT to_json(material_radical_members)::VARCHAR FROM material_radical_members ORDER BY set_id, position",
    ),
    (
        "material_pinyin_members",
        "SELECT to_json(material_pinyin_members)::VARCHAR FROM material_pinyin_members ORDER BY set_id, position",
    ),
    (
        "material_member_lookup",
        "SELECT to_json(material_member_lookup)::VARCHAR FROM material_member_lookup ORDER BY domain, item_id, set_id",
    ),
    (
        "material_progress_manifest",
        "SELECT to_json(material_progress_manifest)::VARCHAR FROM material_progress_manifest ORDER BY set_id",
    ),
];
