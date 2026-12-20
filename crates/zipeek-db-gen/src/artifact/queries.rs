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
SELECT to_json(graphic_decompositions)::VARCHAR
FROM graphic_decompositions
ORDER BY id
"#;

pub const CHARACTER_COMPONENTS: &str = r#"
SELECT to_json(graphic_decomposition_members)::VARCHAR
FROM graphic_decomposition_members
ORDER BY decomposition_id, ordinal
"#;

pub const HANZI_BUILD_LAYOUTS: &str = r#"
SELECT to_json(hanzi_build_layouts)::VARCHAR
FROM hanzi_build_layouts
ORDER BY character
"#;

pub const STROKE_REFERENCES: &str = r#"
SELECT
    to_json(graphic_handwriting_references)::VARCHAR
FROM graphic_handwriting_references
ORDER BY character
"#;

pub const GRAPHIC_INDEXING_SCHEMES: &str = "SELECT to_json(t)::VARCHAR FROM graphic_indexing_schemes AS t ORDER BY code";

pub const RADICALS: &str = r#"
SELECT
    to_json(graphic_index_categories)::VARCHAR
FROM graphic_index_categories
ORDER BY id
"#;
pub const RADICAL_FORMS: &str = r#"
SELECT
    to_json(graphic_index_category_forms)::VARCHAR
FROM graphic_index_category_forms
ORDER BY category_id, source_form_key, source_id
"#;
pub const CHARACTER_RADICALS: &str = r#"
SELECT
    to_json(graphic_index_assignments)::VARCHAR
FROM graphic_index_assignments
ORDER BY unit_id, category_id, source_form_key, relation_code, source_id, form_source_id
"#;
pub const STROKE_COUNTS: &str = r#"
SELECT
    to_json(graphic_stroke_counts)::VARCHAR
FROM graphic_stroke_counts
ORDER BY unit_id, source_id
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
    to_json(t)::VARCHAR
FROM (SELECT r.text AS character, r.unicode_scalar FROM lexical_graphic_units u
      JOIN graphic_unit_representations r ON r.unit_id = u.unit_id AND r.ordinal = 1) t
ORDER BY unicode_scalar, character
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
  AND table_schema = 'main'
  AND table_name = 'lexical_entries'
ORDER BY ordinal_position
"#;

pub const CONSTRAINTS: &str = r#"
SELECT
    to_json(
        struct_pack(kind := constraint_type, definition := constraint_text, columns := constraint_column_names))::VARCHAR
FROM duckdb_constraints()
WHERE database_name = current_database()
  AND schema_name = 'main'
  AND table_name = 'lexical_entries'
ORDER BY constraint_type, constraint_text
"#;

pub const INDEXES: &str = r#"
SELECT
    to_json(
        struct_pack(name := index_name, unique_index := is_unique, primary_index := is_primary, expressions := expressions))::VARCHAR
FROM duckdb_indexes()
WHERE database_name = current_database()
  AND schema_name = 'main'
  AND table_name = 'lexical_entries'
ORDER BY index_name
"#;

pub const PARTS_OF_SPEECH: &str =
    "SELECT to_json(parts_of_speech)::VARCHAR FROM parts_of_speech ORDER BY code";

macro_rules! snapshot_queries {
    ($($table:literal),+ $(,)?) => { &[$(($table, concat!("SELECT to_json(t)::VARCHAR FROM ", $table, " AS t ORDER BY 1"))),+] };
}
pub const GRAPHIC_TABLES: &[(&str, &str)] = snapshot_queries!(
    "graphic_units",
    "graphic_unit_types",
    "graphic_unit_representations",
    "lexical_graphic_units",
    "graphic_relation_types",
    "graphic_unit_relations",
    "graphic_layout_operators",
    "graphic_component_roles",
    "graphic_glyphs",
    "graphic_strokes",
    "graphic_handwriting_selections",
);
pub const LEXICAL_TABLES: &[(&str, &str)] = snapshot_queries!(
    "dictionary_language",
    "language_varieties",
    "language_variety_parents",
    "scripts",
    "graphic_unit_scripts",
    "graphic_unit_classifications",
    "writing_system_types",
    "writing_systems",
    "writing_system_type_assignments",
    "writing_system_scripts",
    "orthographies",
    "orthography_scripts",
    "transcription_systems",
    "transcription_system_scripts",
    "definition_languages",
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
    "proficiency_frameworks",
    "proficiency_levels",
    "lexical_proficiency_assignments",
    "lexical_form_proficiency_assignments",
    "graphic_proficiency_assignments",
    "grammar_proficiency_assignments",
    "linguistic_property_types",
    "language_property_assertions",
    "dictionary_capability_types",
    "dictionary_capabilities",
    "lexical_entry_types",
    "lexical_entry_type_assignments",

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
    "difficulty_assessment_results",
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
    "visual_assessment_results",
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
    "product_plugins",
    "exercise_implementation_plugins",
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
    "exercise_parameter_types",
    "exercise_parameters",
    "exercise_parameter_groups",
    "exercise_parameter_bindings",
    "exercise_parameter_options",
    "exercise_parameter_exclusions",
    "exercise_parameter_visibility",
    "exercise_presets",
    "exercise_preset_values",
    "exercise_preparations",
    "exercise_preparation_services",
    "exercise_hosts",
    "exercise_assessment_services",
    "exercise_feedback",
    "exercise_capability_requirements",
);

pub const GRAMMAR_CORE_TABLES: &[(&str, &str)] = &[
    ("grammar_categories", "SELECT to_json(grammar_categories)::VARCHAR FROM grammar_categories ORDER BY id"),
    ("grammar_patterns", "SELECT to_json(grammar_patterns)::VARCHAR FROM grammar_patterns ORDER BY id"),
    ("grammar_pattern_categories", "SELECT to_json(grammar_pattern_categories)::VARCHAR FROM grammar_pattern_categories ORDER BY pattern_id, category_id"),
];

pub const GRAMMAR_DETAIL_TABLES: &[(&str, &str)] = &[
    (
        "grammar_pattern_notations",
        "SELECT to_json(grammar_pattern_notations)::VARCHAR FROM grammar_pattern_notations ORDER BY ALL",
    ),
    (
        "grammar_functions",
        "SELECT to_json(grammar_functions)::VARCHAR FROM grammar_functions ORDER BY ALL",
    ),
    (
        "grammar_pattern_functions",
        "SELECT to_json(grammar_pattern_functions)::VARCHAR FROM grammar_pattern_functions ORDER BY ALL",
    ),
    (
        "grammar_relation_types",
        "SELECT to_json(grammar_relation_types)::VARCHAR FROM grammar_relation_types ORDER BY ALL",
    ),
    (
        "grammar_pattern_relations",
        "SELECT to_json(grammar_pattern_relations)::VARCHAR FROM grammar_pattern_relations ORDER BY ALL",
    ),
    (
        "grammar_realizations",
        "SELECT to_json(grammar_realizations)::VARCHAR FROM grammar_realizations ORDER BY ALL",
    ),
    (
        "grammatical_feature_roles",
        "SELECT to_json(grammatical_feature_roles)::VARCHAR FROM grammatical_feature_roles ORDER BY ALL",
    ),
    (
        "grammatical_features",
        "SELECT to_json(grammatical_features)::VARCHAR FROM grammatical_features ORDER BY ALL",
    ),
    (
        "grammatical_feature_values",
        "SELECT to_json(grammatical_feature_values)::VARCHAR FROM grammatical_feature_values ORDER BY ALL",
    ),
    (
        "grammar_realization_slots",
        "SELECT to_json(grammar_realization_slots)::VARCHAR FROM grammar_realization_slots ORDER BY ALL",
    ),
    (
        "grammar_slot_feature_constraints",
        "SELECT to_json(grammar_slot_feature_constraints)::VARCHAR FROM grammar_slot_feature_constraints ORDER BY ALL",
    ),
    (
        "grammar_slot_agreements",
        "SELECT to_json(grammar_slot_agreements)::VARCHAR FROM grammar_slot_agreements ORDER BY ALL",
    ),
    (
        "grammar_usage_constraints",
        "SELECT to_json(grammar_usage_constraints)::VARCHAR FROM grammar_usage_constraints ORDER BY ALL",
    ),
    (
        "grammar_pattern_localizations",
        "SELECT to_json(grammar_pattern_localizations)::VARCHAR FROM grammar_pattern_localizations ORDER BY ALL",
    ),
    (
        "grammar_required_markers",
        "SELECT to_json(grammar_required_markers)::VARCHAR FROM grammar_required_markers ORDER BY ALL",
    ),
    (
        "grammar_marker_rules",
        "SELECT to_json(grammar_marker_rules)::VARCHAR FROM grammar_marker_rules ORDER BY ALL",
    ),
    (
        "grammar_teaching",
        "SELECT to_json(grammar_teaching)::VARCHAR FROM grammar_teaching ORDER BY ALL",
    ),
    (
        "grammar_example_transcriptions",
        "SELECT to_json(grammar_example_transcriptions)::VARCHAR FROM grammar_example_transcriptions ORDER BY ALL",
    ),
    (
        "grammar_example_translations",
        "SELECT to_json(grammar_example_translations)::VARCHAR FROM grammar_example_translations ORDER BY ALL",
    ),
    (
        "grammar_guided_questions",
        "SELECT to_json(grammar_guided_questions)::VARCHAR FROM grammar_guided_questions ORDER BY ALL",
    ),
    (
        "grammar_guided_choices",
        "SELECT to_json(grammar_guided_choices)::VARCHAR FROM grammar_guided_choices ORDER BY ALL",
    ),
    (
        "grammar_slot_order_constraints",
        "SELECT to_json(grammar_slot_order_constraints)::VARCHAR FROM grammar_slot_order_constraints ORDER BY ALL",
    ),
    (
        "grammar_example_realizations",
        "SELECT to_json(grammar_example_realizations)::VARCHAR FROM grammar_example_realizations ORDER BY ALL",
    ),
];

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
        "learning_target_types",
        "SELECT to_json(learning_target_types)::VARCHAR FROM learning_target_types ORDER BY code",
    ),
    (
        "collection_types",
        "SELECT to_json(collection_types)::VARCHAR FROM collection_types ORDER BY display_order",
    ),
    (
        "collection_type_targets",
        "SELECT to_json(collection_type_targets)::VARCHAR FROM collection_type_targets ORDER BY collection_kind, target_type",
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
        "learning_targets",
        "SELECT to_json(learning_targets)::VARCHAR FROM learning_targets ORDER BY target_type, item_id",
    ),
    (
        "lexical_entry_targets",
        "SELECT to_json(lexical_entry_targets)::VARCHAR FROM lexical_entry_targets ORDER BY target_type, item_id",
    ),
    (
        "grammar_construction_targets",
        "SELECT to_json(grammar_construction_targets)::VARCHAR FROM grammar_construction_targets ORDER BY target_type, item_id",
    ),
    (
        "graphic_unit_targets",
        "SELECT to_json(graphic_unit_targets)::VARCHAR FROM graphic_unit_targets ORDER BY target_type, item_id",
    ),
    (
        "graphic_index_category_targets",
        "SELECT to_json(graphic_index_category_targets)::VARCHAR FROM graphic_index_category_targets ORDER BY target_type, item_id",
    ),
    (
        "pronunciation_lesson_targets",
        "SELECT to_json(pronunciation_lesson_targets)::VARCHAR FROM pronunciation_lesson_targets ORDER BY target_type, item_id",
    ),
    (
        "material_members",
        "SELECT to_json(material_members)::VARCHAR FROM material_members ORDER BY set_id, position",
    ),
    (
        "material_progress_manifest",
        "SELECT to_json(material_progress_manifest)::VARCHAR FROM material_progress_manifest ORDER BY set_id",
    ),
];

// Only numeric IDs from the source table are aggregated for the copy statements.
// Starting at roots avoids recursive expansion of an invalid disconnected cycle;
// the logical snapshot comparison rejects any omitted rows before publication.
pub(super) const CATEGORY_COPY_LEVELS: &str = r#"
    WITH RECURSIVE hierarchy(id, depth) AS (
        SELECT id, 0
        FROM memory.categories
        WHERE parent_id IS NULL
        UNION ALL
        SELECT category.id, hierarchy.depth + 1
        FROM memory.categories AS category
        JOIN hierarchy ON category.parent_id = hierarchy.id
    )
    SELECT string_agg(CAST(id AS VARCHAR), ',' ORDER BY id)
    FROM hierarchy
    GROUP BY depth
    ORDER BY depth
"#;
