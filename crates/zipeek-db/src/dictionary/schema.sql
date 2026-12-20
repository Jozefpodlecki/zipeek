CREATE TABLE dictionary_language (
    id UTINYINT PRIMARY KEY CHECK (id = 1),
    language_code VARCHAR NOT NULL CHECK (length(language_code) = 3),
    language_tag VARCHAR NOT NULL CHECK (length(trim(language_tag)) > 0),
    name VARCHAR NOT NULL CHECK (length(trim(name)) > 0),
    native_name VARCHAR NOT NULL CHECK (length(trim(native_name)) > 0)
);

CREATE TABLE language_varieties (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE language_variety_parents (
    variety_code VARCHAR NOT NULL REFERENCES language_varieties(code),
    parent_code VARCHAR NOT NULL REFERENCES language_varieties(code),
    PRIMARY KEY (variety_code, parent_code),
    CHECK (variety_code <> parent_code)
);

CREATE TABLE scripts (
    code VARCHAR PRIMARY KEY CHECK (length(code) = 4),
    label VARCHAR NOT NULL,
    direction VARCHAR NOT NULL CHECK (direction IN ('ltr', 'rtl', 'ttb', 'contextual'))
);

CREATE TABLE writing_system_types (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE writing_systems (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE writing_system_type_assignments (
    writing_system_code VARCHAR NOT NULL REFERENCES writing_systems(code),
    type_code VARCHAR NOT NULL REFERENCES writing_system_types(code),
    PRIMARY KEY (writing_system_code, type_code)
);

CREATE TABLE writing_system_scripts (
    writing_system_code VARCHAR NOT NULL REFERENCES writing_systems(code),
    script_code VARCHAR NOT NULL REFERENCES scripts(code),
    PRIMARY KEY (writing_system_code, script_code)
);

CREATE TABLE orthographies (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL,
    writing_system_code VARCHAR NOT NULL REFERENCES writing_systems(code),
    variety_code VARCHAR REFERENCES language_varieties(code),
    UNIQUE (code, writing_system_code)
);

CREATE TABLE orthography_scripts (
    orthography_code VARCHAR NOT NULL,
    writing_system_code VARCHAR NOT NULL,
    script_code VARCHAR NOT NULL,
    PRIMARY KEY (orthography_code, script_code),
    FOREIGN KEY (orthography_code, writing_system_code) REFERENCES orthographies(code, writing_system_code),
    FOREIGN KEY (writing_system_code, script_code) REFERENCES writing_system_scripts(writing_system_code, script_code)
);

CREATE TABLE transcription_systems (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE transcription_system_scripts (
    system_code VARCHAR NOT NULL REFERENCES transcription_systems(code),
    script_code VARCHAR NOT NULL REFERENCES scripts(code),
    PRIMARY KEY (system_code, script_code)
);

CREATE TABLE definition_languages (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE lexical_entries (
    id UINTEGER PRIMARY KEY,
    simplified VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    pinyin_numeric VARCHAR NOT NULL,
    frequency_rank UINTEGER,
    kind VARCHAR NOT NULL,
    expression_subtype VARCHAR,
    literal_gloss VARCHAR,
    origin VARCHAR,
    story VARCHAR,
    review_status VARCHAR NOT NULL,
    hanzi_count USMALLINT NOT NULL,
    character_count USMALLINT NOT NULL,
    CHECK (id > 0),
    CHECK (character_count = length(simplified)),
    CHECK (hanzi_count <= character_count)
);


CREATE TABLE word_summaries (
    word_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id),
    english VARCHAR,
    first_english VARCHAR,
    part_of_speech VARCHAR
);

CREATE TABLE word_english_glosses (
    word_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    normalized_gloss VARCHAR NOT NULL,
    PRIMARY KEY (word_id, normalized_gloss)
);

CREATE TABLE word_search_documents (
    word_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id),
    english_text VARCHAR NOT NULL
);

CREATE TABLE lexical_authored_entries (
    entry_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id)
);

CREATE TABLE word_search_keys (
    word_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    form_order INTEGER NOT NULL DEFAULT 0,
    simplified VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin_plain VARCHAR NOT NULL,
    pinyin_numeric VARCHAR NOT NULL,
    pinyin_sequence VARCHAR NOT NULL,
    PRIMARY KEY (word_id, form_order)
);

CREATE TABLE lexical_search_updates (
    word_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id)
);

CREATE INDEX idx_word_search_keys_simplified ON word_search_keys (simplified);
CREATE INDEX idx_word_search_keys_traditional ON word_search_keys (traditional);
CREATE INDEX idx_word_search_keys_pinyin_plain ON word_search_keys (pinyin_plain);
CREATE INDEX idx_word_search_keys_pinyin_numeric ON word_search_keys (pinyin_numeric);

CREATE TABLE graphic_units (
    id VARCHAR PRIMARY KEY CHECK (length(trim(id)) > 0)
);

CREATE TABLE graphic_unit_types (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE graphic_unit_classifications (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    type_code VARCHAR NOT NULL REFERENCES graphic_unit_types(code),
    PRIMARY KEY (unit_id, type_code)
);

CREATE TABLE graphic_unit_scripts (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    script_code VARCHAR NOT NULL REFERENCES scripts(code),
    PRIMARY KEY (unit_id, script_code)
);

CREATE TABLE graphic_unit_representations (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(text) > 0),
    unicode_scalar INTEGER CHECK (unicode_scalar BETWEEN 1 AND 1114111 AND unicode_scalar NOT BETWEEN 55296 AND 57343),
    PRIMARY KEY (unit_id, ordinal),
    UNIQUE (unit_id, text),
    CHECK (unicode_scalar IS NULL OR (length(text) = 1 AND unicode(text) = unicode_scalar))
);

CREATE TABLE lexical_graphic_units (
    unit_id VARCHAR PRIMARY KEY REFERENCES graphic_units(id)
);

CREATE TABLE graphic_relation_types (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE data_sources (
    source_id VARCHAR PRIMARY KEY,
    source_name VARCHAR NOT NULL,
    source_version VARCHAR NOT NULL,
    source_sha256 VARCHAR NOT NULL CHECK (length(source_sha256) = 64),
    license_id VARCHAR NOT NULL,
    provenance_uri VARCHAR NOT NULL
);

CREATE TABLE graphic_unit_relations (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    related_unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    relation_code VARCHAR NOT NULL REFERENCES graphic_relation_types(code),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (unit_id, related_unit_id, relation_code, source_id),
    CHECK (unit_id <> related_unit_id)
);

CREATE TABLE graphic_indexing_schemes (
    code VARCHAR PRIMARY KEY CHECK (length(trim(code)) > 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE graphic_index_categories (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    scheme_code VARCHAR NOT NULL REFERENCES graphic_indexing_schemes(code),
    category_key VARCHAR NOT NULL CHECK (length(trim(category_key)) > 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (scheme_code, category_key)
);

CREATE TABLE graphic_index_category_forms (
    category_id INTEGER NOT NULL REFERENCES graphic_index_categories(id),
    source_form_key VARCHAR NOT NULL CHECK (length(trim(source_form_key)) > 0),
    symbol_unit_id VARCHAR REFERENCES graphic_units(id),
    representation_unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    role_code VARCHAR NOT NULL CHECK (role_code IN ('canonical', 'variant')),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (category_id, source_form_key, source_id)
);

CREATE TABLE graphic_index_assignments (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    category_id INTEGER NOT NULL REFERENCES graphic_index_categories(id),
    source_form_key VARCHAR NOT NULL,
    form_source_id VARCHAR NOT NULL,
    residual_strokes INTEGER,
    relation_code VARCHAR NOT NULL CHECK (length(trim(relation_code)) > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (unit_id, category_id, source_form_key, relation_code, source_id, form_source_id),
    FOREIGN KEY (category_id, source_form_key, form_source_id) REFERENCES graphic_index_category_forms(category_id, source_form_key, source_id)
);

CREATE INDEX idx_graphic_index_assignments_category ON graphic_index_assignments (category_id, residual_strokes);

CREATE TABLE graphic_stroke_counts (
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    stroke_count INTEGER NOT NULL CHECK (stroke_count > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (unit_id, source_id)
);

CREATE TABLE graphic_layout_operators (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL,
    minimum_children UINTEGER NOT NULL CHECK (minimum_children > 0),
    maximum_children UINTEGER CHECK (maximum_children >= minimum_children)
);

CREATE TABLE graphic_component_roles (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE graphic_decompositions (
    id VARCHAR PRIMARY KEY,
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    source_key VARCHAR NOT NULL,
    source_operator_code VARCHAR NOT NULL CHECK (length(trim(source_operator_code)) > 0),
    operator_code VARCHAR REFERENCES graphic_layout_operators(code),
    component_count INTEGER NOT NULL CHECK (component_count >= 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (unit_id, source_id, source_key),
    UNIQUE (id, unit_id)
);

CREATE TABLE graphic_decomposition_members (
    decomposition_id VARCHAR NOT NULL REFERENCES graphic_decompositions(id),
    ordinal INTEGER NOT NULL CHECK (ordinal > 0),
    component_unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    component_source_key VARCHAR NOT NULL,
    role_code VARCHAR REFERENCES graphic_component_roles(code),
    PRIMARY KEY (decomposition_id, ordinal)
);

CREATE INDEX idx_graphic_decomposition_members_unit ON graphic_decomposition_members (component_unit_id);

CREATE TABLE hanzi_build_layouts (
    character VARCHAR PRIMARY KEY REFERENCES graphic_units(id) CHECK (length(character) = 1),
    decomposition_id VARCHAR NOT NULL,
    slots_json VARCHAR NOT NULL CHECK (length(slots_json) > 0),
    FOREIGN KEY (decomposition_id, character) REFERENCES graphic_decompositions(id, unit_id)
);

CREATE TABLE graphic_glyphs (
    id VARCHAR PRIMARY KEY,
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    source_key VARCHAR NOT NULL,
    style_code VARCHAR,
    context_code VARCHAR,
    stroke_count INTEGER CHECK (stroke_count > 0),
    UNIQUE (id, unit_id),
    UNIQUE (unit_id, source_id, source_key)
);

CREATE TABLE graphic_handwriting_selections (
    unit_id VARCHAR PRIMARY KEY REFERENCES graphic_units(id),
    glyph_id VARCHAR NOT NULL,
    FOREIGN KEY (glyph_id, unit_id) REFERENCES graphic_glyphs(id, unit_id)
);

CREATE TABLE graphic_strokes (
    glyph_id VARCHAR NOT NULL REFERENCES graphic_glyphs(id),
    ordinal INTEGER NOT NULL CHECK (ordinal > 0),
    path_json VARCHAR NOT NULL CHECK (length(trim(path_json)) > 0),
    median_json VARCHAR NOT NULL CHECK (length(trim(median_json)) > 0),
    PRIMARY KEY (glyph_id, ordinal)
);

CREATE VIEW graphic_handwriting_references AS
SELECT selected.unit_id AS character,
       glyph.stroke_count,
       '[' || string_agg(stroke.path_json, ',' ORDER BY stroke.ordinal) || ']' AS strokes_json,
       '[' || string_agg(stroke.median_json, ',' ORDER BY stroke.ordinal) || ']' AS medians_json,
       glyph.source_id
FROM graphic_handwriting_selections selected
JOIN graphic_glyphs glyph ON glyph.id = selected.glyph_id
JOIN graphic_strokes stroke ON stroke.glyph_id = glyph.id
GROUP BY selected.unit_id, glyph.source_id, glyph.stroke_count;

CREATE VIEW incomplete_graphic_structures AS
SELECT 'decomposition' AS kind, d.id AS item_id
FROM graphic_decompositions d LEFT JOIN graphic_decomposition_members m ON m.decomposition_id = d.id
GROUP BY d.id, d.component_count
HAVING count(m.ordinal) <> d.component_count
    OR (d.component_count > 0 AND (min(m.ordinal) <> 1 OR max(m.ordinal) <> d.component_count))
UNION ALL
SELECT 'glyph_strokes', glyph.id
FROM graphic_glyphs glyph LEFT JOIN graphic_strokes stroke ON stroke.glyph_id = glyph.id
WHERE glyph.stroke_count IS NOT NULL
GROUP BY glyph.id, glyph.stroke_count
HAVING count(stroke.ordinal) <> glyph.stroke_count OR min(stroke.ordinal) <> 1 OR max(stroke.ordinal) <> glyph.stroke_count
UNION ALL
SELECT 'handwriting', selected.unit_id
FROM graphic_handwriting_selections selected JOIN graphic_glyphs glyph ON glyph.id = selected.glyph_id
WHERE glyph.stroke_count IS NULL
UNION ALL
SELECT 'lexical_representation', lexical.unit_id
FROM lexical_graphic_units lexical
WHERE NOT EXISTS (SELECT 1 FROM graphic_unit_representations r WHERE r.unit_id = lexical.unit_id AND r.ordinal = 1);

CREATE TABLE character_readings (
    character VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin_numeric VARCHAR NOT NULL,
    source_line INTEGER NOT NULL CHECK (source_line > 0),
    PRIMARY KEY (character, pinyin_numeric)
);

CREATE TABLE pinyin_syllable_candidates (
    pinyin_numeric VARCHAR PRIMARY KEY,
    attested_character_count INTEGER NOT NULL CHECK (attested_character_count > 0)
);

CREATE TABLE word_characters (
    word_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    character_position INTEGER NOT NULL CHECK (character_position > 0),
    character VARCHAR NOT NULL REFERENCES graphic_units(id),
    PRIMARY KEY (word_id, character_position)
);

CREATE TABLE parts_of_speech (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL
);

CREATE TABLE categories (
    id UINTEGER NOT NULL UNIQUE CHECK (id > 0),
    slug VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL,
    parent_id UINTEGER REFERENCES categories(id),
    taxonomy_version INTEGER NOT NULL CHECK (taxonomy_version > 0),
    status VARCHAR NOT NULL CHECK (status IN ('active', 'retired')),
    description VARCHAR NOT NULL CHECK (length(trim(description)) > 0),
    CHECK (parent_id IS NULL OR parent_id <> id)
);

CREATE VIEW category_ancestry AS
WITH RECURSIVE ancestry(descendant_slug, ancestor_slug, parent_id) AS (
    SELECT slug, slug, parent_id FROM categories
    UNION ALL
    SELECT a.descendant_slug, p.slug, p.parent_id
    FROM ancestry a JOIN categories p ON p.id = a.parent_id
)
SELECT descendant_slug, ancestor_slug FROM ancestry;

CREATE TABLE grammar_categories (
    id INTEGER PRIMARY KEY CHECK (id > 0),
    name VARCHAR NOT NULL,
    description VARCHAR NOT NULL
);

CREATE TABLE grammar_patterns (
    id INTEGER PRIMARY KEY CHECK (id >= 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    explanation VARCHAR NOT NULL CHECK (length(trim(explanation)) > 0),
    provenance VARCHAR NOT NULL CHECK (length(trim(provenance)) > 0),
    short_label VARCHAR CHECK (length(trim(short_label)) > 0)
);

CREATE TABLE grammar_pattern_categories (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    category_id INTEGER NOT NULL REFERENCES grammar_categories(id),
    PRIMARY KEY (pattern_id, category_id)
);

CREATE TABLE grammar_pattern_notations (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    system_code VARCHAR NOT NULL REFERENCES transcription_systems(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    PRIMARY KEY (pattern_id, system_code, ordinal)
);

CREATE TABLE grammar_pattern_localizations (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    explanation VARCHAR NOT NULL CHECK (length(trim(explanation)) > 0),
    PRIMARY KEY (pattern_id, language_code)
);

CREATE TABLE grammar_functions (
    code VARCHAR PRIMARY KEY CHECK (length(trim(code)) > 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    icon_key VARCHAR
);

CREATE TABLE grammar_pattern_functions (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    function_code VARCHAR NOT NULL REFERENCES grammar_functions(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    PRIMARY KEY (pattern_id, function_code),
    UNIQUE (pattern_id, ordinal)
);

CREATE TABLE grammar_relation_types (
    code VARCHAR PRIMARY KEY CHECK (length(trim(code)) > 0),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0)
);

CREATE TABLE grammar_pattern_relations (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    related_pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    relation VARCHAR NOT NULL REFERENCES grammar_relation_types(code),
    CHECK (pattern_id <> related_pattern_id),
    PRIMARY KEY (pattern_id, related_pattern_id, relation)
);

CREATE TABLE grammar_realizations (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    realization_id UINTEGER NOT NULL CHECK (realization_id > 0),
    template VARCHAR NOT NULL CHECK (length(trim(template)) > 0),
    description VARCHAR,
    PRIMARY KEY (pattern_id, realization_id)
);

CREATE TABLE grammatical_features (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0)
);

CREATE TABLE grammatical_feature_values (
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    value_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    PRIMARY KEY (feature_code, value_code)
);

CREATE TABLE grammatical_feature_roles (
    code VARCHAR PRIMARY KEY
);

CREATE TABLE grammar_realization_slots (
    pattern_id INTEGER NOT NULL,
    realization_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL CHECK (slot_id > 0),
    role_code VARCHAR NOT NULL REFERENCES grammatical_feature_roles(code),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    min_occurrences UINTEGER NOT NULL,
    max_occurrences UINTEGER CHECK (max_occurrences >= min_occurrences AND max_occurrences > 0),
    PRIMARY KEY (pattern_id, realization_id, slot_id),
    FOREIGN KEY (pattern_id, realization_id) REFERENCES grammar_realizations(pattern_id, realization_id)
);

CREATE TABLE grammar_slot_feature_constraints (
    pattern_id INTEGER NOT NULL,
    realization_id UINTEGER NOT NULL,
    slot_id UINTEGER NOT NULL,
    feature_code VARCHAR NOT NULL,
    value_code VARCHAR NOT NULL,
    PRIMARY KEY (pattern_id, realization_id, slot_id, feature_code, value_code),
    FOREIGN KEY (pattern_id, realization_id, slot_id) REFERENCES grammar_realization_slots(pattern_id, realization_id, slot_id),
    FOREIGN KEY (feature_code, value_code) REFERENCES grammatical_feature_values(feature_code, value_code)
);

CREATE TABLE grammar_slot_agreements (
    pattern_id INTEGER NOT NULL,
    realization_id UINTEGER NOT NULL,
    left_slot_id UINTEGER NOT NULL,
    right_slot_id UINTEGER NOT NULL,
    feature_code VARCHAR NOT NULL REFERENCES grammatical_features(code),
    PRIMARY KEY (pattern_id, realization_id, left_slot_id, right_slot_id, feature_code),
    FOREIGN KEY (pattern_id, realization_id, left_slot_id) REFERENCES grammar_realization_slots(pattern_id, realization_id, slot_id),
    FOREIGN KEY (pattern_id, realization_id, right_slot_id) REFERENCES grammar_realization_slots(pattern_id, realization_id, slot_id),
    CHECK (left_slot_id < right_slot_id)
);

CREATE TABLE grammar_usage_constraints (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    description VARCHAR NOT NULL CHECK (length(trim(description)) > 0),
    PRIMARY KEY (pattern_id, ordinal)
);

CREATE TABLE grammar_required_markers (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    marker VARCHAR NOT NULL CHECK (length(trim(marker)) > 0),
    PRIMARY KEY (pattern_id, marker)
);

CREATE TABLE grammar_marker_rules (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    first_marker VARCHAR NOT NULL CHECK (length(trim(first_marker)) > 0),
    second_marker VARCHAR NOT NULL CHECK (length(trim(second_marker)) > 0),
    PRIMARY KEY (pattern_id, first_marker, second_marker)
);

CREATE TABLE lexical_metadata (
    schema_version UINTEGER NOT NULL,
    taxonomy_version UINTEGER NOT NULL,
    category_sha256 VARCHAR NOT NULL,
    grammar_sha256 VARCHAR NOT NULL,
    entry_id_high_water UINTEGER NOT NULL,
    sense_id_high_water UINTEGER NOT NULL,
    sentence_id_high_water UINTEGER NOT NULL,
    dictionary_sha256 VARCHAR PRIMARY KEY
);

CREATE TABLE lexical_source_snapshots (
    id UINTEGER PRIMARY KEY,
    kind VARCHAR NOT NULL,
    filename VARCHAR NOT NULL,
    sha256 VARCHAR NOT NULL,
    attribution VARCHAR NOT NULL,
    license VARCHAR NOT NULL,
    upstream_reference VARCHAR,
    record_count UINTEGER NOT NULL,
    license_status VARCHAR NOT NULL
);

CREATE TABLE lexical_retired_ids (
    kind VARCHAR NOT NULL,
    id UINTEGER NOT NULL,
    PRIMARY KEY (kind, id)
);

CREATE TABLE lexical_raw_records (
    snapshot_id UINTEGER NOT NULL REFERENCES lexical_source_snapshots(id),
    record_id UINTEGER NOT NULL,
    source_line_number UINTEGER,
    raw_content VARCHAR NOT NULL,
    content_sha256 VARCHAR NOT NULL,
    PRIMARY KEY (snapshot_id, record_id)
);

CREATE TABLE lexical_source_resolutions (
    snapshot_id UINTEGER NOT NULL,
    record_id UINTEGER NOT NULL,
    status VARCHAR NOT NULL,
    entry_id UINTEGER REFERENCES lexical_entries(id),
    detail VARCHAR,
    PRIMARY KEY (snapshot_id, record_id),
    FOREIGN KEY (snapshot_id, record_id) REFERENCES lexical_raw_records(snapshot_id, record_id)
);

CREATE TABLE lexical_source_omissions (
    snapshot_id UINTEGER REFERENCES lexical_source_snapshots(id),
    record_id UINTEGER NOT NULL,
    reason VARCHAR NOT NULL,
    PRIMARY KEY (snapshot_id, record_id)
);

CREATE TABLE lexical_senses (
    id UINTEGER PRIMARY KEY,
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    sense_order INTEGER NOT NULL CHECK (sense_order > 0),
    definition VARCHAR,
    definition_zh VARCHAR,
    usage_note VARCHAR,
    UNIQUE (entry_id, sense_order),
    UNIQUE (entry_id, id)
);

CREATE TABLE lexical_glosses (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    gloss_order INTEGER NOT NULL,
    gloss VARCHAR NOT NULL,
    PRIMARY KEY (sense_id, gloss_order)
);

CREATE TABLE lexical_sense_pos (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    code VARCHAR NOT NULL REFERENCES parts_of_speech(code),
    PRIMARY KEY (sense_id, code)
);

CREATE TABLE lexical_sense_categories (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    category_id UINTEGER NOT NULL REFERENCES categories(id),
    PRIMARY KEY (sense_id, category_id)
);

CREATE TABLE lexical_sense_qualifiers (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    code VARCHAR NOT NULL,
    PRIMARY KEY (sense_id, code)
);

CREATE TABLE lexical_sense_regions (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    region VARCHAR NOT NULL,
    PRIMARY KEY (sense_id, region)
);

CREATE TABLE lexical_forms (
    entry_id UINTEGER REFERENCES lexical_entries(id),
    form_order INTEGER NOT NULL,
    kind VARCHAR NOT NULL,
    simplified VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    PRIMARY KEY (entry_id, form_order)
);

CREATE TABLE lexical_form_senses (
    entry_id UINTEGER NOT NULL,
    form_order INTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    PRIMARY KEY (entry_id, form_order, sense_id),
    FOREIGN KEY (entry_id, form_order) REFERENCES lexical_forms(entry_id, form_order),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE lexical_classifiers (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    relation_order INTEGER NOT NULL,
    target_entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    target_sense_id UINTEGER,
    PRIMARY KEY (sense_id, relation_order),
    FOREIGN KEY (target_entry_id, target_sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE lexical_grammar_links (
    sense_id UINTEGER REFERENCES lexical_senses(id),
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    role VARCHAR NOT NULL,
    note VARCHAR,
    PRIMARY KEY (sense_id, pattern_id, role)
);

CREATE TABLE lexical_relations (
    entry_id UINTEGER REFERENCES lexical_entries(id),
    sense_id UINTEGER,
    relation_order INTEGER NOT NULL,
    kind VARCHAR NOT NULL,
    target_entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    target_sense_id UINTEGER,
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    FOREIGN KEY (target_entry_id, target_sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE example_sentences (
    id UINTEGER PRIMARY KEY CHECK (id > 0),
    chinese VARCHAR NOT NULL CHECK (length(trim(chinese)) BETWEEN 1 AND 16384),
    traditional VARCHAR CHECK (length(trim(traditional)) BETWEEN 1 AND 16384),
    english VARCHAR CHECK (length(trim(english)) BETWEEN 1 AND 16384),
    pinyin VARCHAR CHECK (length(trim(pinyin)) BETWEEN 1 AND 16384),
    source_kind VARCHAR NOT NULL CHECK (source_kind IN ('source_attested', 'ai_generated')),
    model_provider VARCHAR,
    model_name VARCHAR,
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    CHECK ((source_kind = 'source_attested' AND model_provider IS NULL AND model_name IS NULL) OR
           (source_kind = 'ai_generated' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND
            length(trim(model_provider)) BETWEEN 1 AND 256 AND length(trim(model_name)) BETWEEN 1 AND 256)),
    CHECK (review_status <> 'reviewed' OR (traditional IS NOT NULL AND english IS NOT NULL AND pinyin IS NOT NULL))
);

CREATE TABLE entry_example_sentences (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    sentence_id UINTEGER NOT NULL REFERENCES example_sentences(id),
    sense_id UINTEGER,
    sense_key UINTEGER NOT NULL CHECK (sense_key = coalesce(sense_id, 0)),
    display_order UINTEGER NOT NULL CHECK (display_order > 0),
    PRIMARY KEY (entry_id, sentence_id, sense_key),
    UNIQUE (entry_id, display_order),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id)
);

CREATE TABLE example_sentence_sources (
    sentence_id UINTEGER NOT NULL REFERENCES example_sentences(id),
    reference_order UINTEGER NOT NULL CHECK (reference_order > 0),
    snapshot_id UINTEGER NOT NULL REFERENCES lexical_source_snapshots(id),
    record_id UINTEGER NOT NULL CHECK (record_id > 0),
    original_text VARCHAR,
    PRIMARY KEY (sentence_id, reference_order)
);

CREATE TABLE lexical_source_references (
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    sense_id UINTEGER,
    form_order INTEGER,
    reference_order INTEGER NOT NULL,
    snapshot_id UINTEGER NOT NULL REFERENCES lexical_source_snapshots(id),
    record_id UINTEGER NOT NULL,
    original_text VARCHAR,
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    FOREIGN KEY (entry_id, form_order) REFERENCES lexical_forms(entry_id, form_order),
    CHECK (form_order IS NULL OR sense_id IS NULL)
);

-- Canonical ZDF metadata and identity-linked material difficulty. These tables
-- contain no personal proficiency, learning history or Knowledge Points.
CREATE TABLE difficulty_frameworks (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL CHECK (version > 0),
    reference_population VARCHAR NOT NULL,
    status VARCHAR NOT NULL,
    min_score UTINYINT NOT NULL CHECK (min_score = 1),
    max_score UTINYINT NOT NULL CHECK (max_score = 10),
    minimum_weight_coverage UTINYINT NOT NULL CHECK (minimum_weight_coverage = 100),
    aggregation_method VARCHAR NOT NULL,
    rounding_method VARCHAR NOT NULL,
    missing_policy VARCHAR NOT NULL,
    weight_unit VARCHAR NOT NULL,
    calibration_status VARCHAR NOT NULL,
    PRIMARY KEY (framework_id, version)
);

CREATE TABLE difficulty_levels (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    level UTINYINT NOT NULL CHECK (level BETWEEN 1 AND 10),
    label VARCHAR NOT NULL,
    description VARCHAR NOT NULL,
    PRIMARY KEY (framework_id, version, level),
    FOREIGN KEY (framework_id, version) REFERENCES difficulty_frameworks(framework_id, version)
);

CREATE TABLE difficulty_metrics (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL CHECK (entity_type IN ('hanzi', 'vocabulary', 'grammar')),
    metric_id VARCHAR NOT NULL,
    metric_order UINTEGER NOT NULL CHECK (metric_order > 0),
    weight UTINYINT NOT NULL CHECK (weight BETWEEN 1 AND 100),
    assessment_method VARCHAR NOT NULL CHECK (assessment_method IN ('deterministic', 'editorial_or_ai')),
    description VARCHAR NOT NULL,
    PRIMARY KEY (framework_id, version, entity_type, metric_id),
    UNIQUE (framework_id, version, entity_type, metric_order),
    FOREIGN KEY (framework_id, version) REFERENCES difficulty_frameworks(framework_id, version)
);

CREATE TABLE difficulty_metric_rubrics (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL,
    metric_id VARCHAR NOT NULL,
    score UTINYINT NOT NULL CHECK (score BETWEEN 1 AND 10),
    description VARCHAR NOT NULL,
    PRIMARY KEY (framework_id, version, entity_type, metric_id, score),
    FOREIGN KEY (framework_id, version, entity_type, metric_id)
        REFERENCES difficulty_metrics(framework_id, version, entity_type, metric_id)
);

CREATE TABLE difficulty_calibration_examples (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    example_order UINTEGER NOT NULL CHECK (example_order > 0),
    entity_type VARCHAR NOT NULL CHECK (entity_type IN ('hanzi', 'vocabulary', 'grammar')),
    display VARCHAR NOT NULL,
    meaning VARCHAR NOT NULL,
    rationale VARCHAR NOT NULL,
    PRIMARY KEY (framework_id, version, example_order),
    UNIQUE (framework_id, version, example_order, entity_type),
    FOREIGN KEY (framework_id, version) REFERENCES difficulty_frameworks(framework_id, version)
);

CREATE TABLE difficulty_calibration_values (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    example_order UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL,
    metric_id VARCHAR NOT NULL,
    score UTINYINT CHECK (score BETWEEN 1 AND 10),
    PRIMARY KEY (framework_id, version, example_order, metric_id),
    FOREIGN KEY (framework_id, version, example_order, entity_type)
        REFERENCES difficulty_calibration_examples(framework_id, version, example_order, entity_type),
    FOREIGN KEY (framework_id, version, entity_type, metric_id)
        REFERENCES difficulty_metrics(framework_id, version, entity_type, metric_id)
);

CREATE TABLE difficulty_assessments (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL CHECK (entity_type IN ('hanzi', 'vocabulary', 'grammar')),
    target_key VARCHAR NOT NULL,
    character VARCHAR REFERENCES graphic_units(id),
    entry_id UINTEGER REFERENCES lexical_entries(id),
    sense_id UINTEGER,
    pattern_id INTEGER REFERENCES grammar_patterns(id),
    PRIMARY KEY (framework_id, version, entity_type, target_key),
    FOREIGN KEY (framework_id, version) REFERENCES difficulty_frameworks(framework_id, version),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    CHECK ((entity_type = 'hanzi' AND character IS NOT NULL AND entry_id IS NULL AND sense_id IS NULL AND pattern_id IS NULL AND target_key = character) OR
           (entity_type = 'vocabulary' AND character IS NULL AND entry_id IS NOT NULL AND pattern_id IS NULL AND target_key = CAST(entry_id AS VARCHAR) || ':' || CAST(coalesce(sense_id, 0) AS VARCHAR)) OR
           (entity_type = 'grammar' AND character IS NULL AND entry_id IS NULL AND sense_id IS NULL AND pattern_id IS NOT NULL AND target_key = CAST(pattern_id AS VARCHAR)))
);

CREATE TABLE difficulty_assessment_results (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL,
    target_key VARCHAR NOT NULL,
    origin VARCHAR NOT NULL CHECK (origin IN ('deterministic', 'editorial', 'ai_assisted')),
    model_provider VARCHAR,
    model_name VARCHAR,
    proposal_sha256 VARCHAR CHECK (length(proposal_sha256) = 64),
    input_sha256 VARCHAR CHECK (regexp_full_match(input_sha256, '[0-9a-f]{64}')),
    input_current BOOLEAN NOT NULL CHECK (NOT input_current OR input_sha256 IS NOT NULL),
    editorial_note VARCHAR NOT NULL CHECK (length(trim(editorial_note)) > 0),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    assessed_weight UTINYINT NOT NULL CHECK (assessed_weight BETWEEN 0 AND 100),
    score_hundredths USMALLINT CHECK (score_hundredths BETWEEN 100 AND 1000),
    level UTINYINT CHECK (level BETWEEN 1 AND 10),
    PRIMARY KEY (framework_id, version, entity_type, target_key),
    FOREIGN KEY (framework_id, version, entity_type, target_key)
        REFERENCES difficulty_assessments(framework_id, version, entity_type, target_key),
    FOREIGN KEY (framework_id, version, level) REFERENCES difficulty_levels(framework_id, version, level),
    CHECK ((model_provider IS NULL AND model_name IS NULL) OR
           (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND length(trim(model_provider)) > 0 AND length(trim(model_name)) > 0)),
    CHECK ((assessed_weight = 100 AND score_hundredths IS NOT NULL AND level IS NOT NULL AND level = CAST(floor((score_hundredths + 50) / 100.0) AS INTEGER)) OR
           (assessed_weight < 100 AND score_hundredths IS NULL AND level IS NULL))
);

CREATE VIEW difficulty_assessment_details AS
SELECT a.*, r.origin,r.model_provider,r.model_name,r.proposal_sha256,r.input_sha256,
    r.input_current,r.editorial_note,r.review_status,r.assessed_weight,r.score_hundredths,r.level
FROM difficulty_assessments a JOIN difficulty_assessment_results r
    USING (framework_id,version,entity_type,target_key);

CREATE TABLE difficulty_assessment_values (
    framework_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entity_type VARCHAR NOT NULL,
    target_key VARCHAR NOT NULL,
    metric_id VARCHAR NOT NULL,
    score UTINYINT CHECK (score BETWEEN 1 AND 10),
    rationale VARCHAR,
    PRIMARY KEY (framework_id, version, entity_type, target_key, metric_id),
    FOREIGN KEY (framework_id, version, entity_type, target_key)
        REFERENCES difficulty_assessments(framework_id, version, entity_type, target_key),
    FOREIGN KEY (framework_id, version, entity_type, metric_id)
        REFERENCES difficulty_metrics(framework_id, version, entity_type, metric_id),
    CHECK (score IS NULL OR (rationale IS NOT NULL AND length(trim(rationale)) > 0))
);

CREATE INDEX idx_difficulty_target_entry ON difficulty_assessments(entry_id, sense_id);
CREATE INDEX idx_difficulty_target_character ON difficulty_assessments(character);
CREATE INDEX idx_difficulty_target_grammar ON difficulty_assessments(pattern_id);
CREATE INDEX idx_difficulty_metric_score ON difficulty_assessment_values(entity_type, metric_id, score);

CREATE TABLE character_gloss_candidates (
    character VARCHAR NOT NULL REFERENCES graphic_units(id),
    source_word_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    sense_order INTEGER NOT NULL,
    gloss VARCHAR NOT NULL,
    PRIMARY KEY (character, source_word_id, sense_order),
    FOREIGN KEY (source_word_id, sense_order) REFERENCES lexical_senses(entry_id, sense_order)
);

CREATE INDEX idx_lexical_forms_simplified ON lexical_forms(simplified);
CREATE INDEX idx_lexical_forms_traditional ON lexical_forms(traditional);
CREATE INDEX idx_lexical_senses_entry ON lexical_senses(entry_id);
CREATE INDEX idx_lexical_categories_category ON lexical_sense_categories(category_id);
CREATE INDEX idx_lexical_grammar_pattern ON lexical_grammar_links(pattern_id);

CREATE TABLE world_regions (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(id) <= 96),
    title VARCHAR NOT NULL CHECK (length(trim(title)) > 0),
    display_order UINTEGER NOT NULL UNIQUE CHECK (display_order > 0)
);

CREATE TABLE world_features (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(id) <= 96),
    region_id VARCHAR NOT NULL REFERENCES world_regions(id),
    title VARCHAR NOT NULL CHECK (length(trim(title)) > 0),
    display_order UINTEGER NOT NULL CHECK (display_order > 0),
    UNIQUE (region_id, display_order)
);

CREATE TABLE learning_target_types (
    code VARCHAR PRIMARY KEY,
    recognition_domain VARCHAR NOT NULL UNIQUE
);

CREATE TABLE collection_types (
    code VARCHAR PRIMARY KEY,
    label VARCHAR NOT NULL,
    display_order UINTEGER NOT NULL UNIQUE CHECK (display_order > 0)
);

CREATE TABLE collection_type_targets (
    collection_kind VARCHAR NOT NULL REFERENCES collection_types(code),
    target_type VARCHAR NOT NULL REFERENCES learning_target_types(code),
    PRIMARY KEY (collection_kind, target_type)
);

CREATE TABLE material_sets (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(id) <= 96),
    kind VARCHAR NOT NULL REFERENCES collection_types(code),
    title VARCHAR NOT NULL CHECK (length(trim(title)) > 0),
    description VARCHAR NOT NULL,
    display_order UINTEGER NOT NULL UNIQUE CHECK (display_order > 0),
    UNIQUE (id, kind)
);

CREATE TABLE world_feature_sets (
    feature_id VARCHAR NOT NULL REFERENCES world_features(id),
    set_id VARCHAR NOT NULL REFERENCES material_sets(id),
    display_order UINTEGER NOT NULL CHECK (display_order > 0),
    PRIMARY KEY (feature_id, set_id),
    UNIQUE (feature_id, display_order)
);

CREATE TABLE pinyin_items (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(id) <= 96),
    title VARCHAR NOT NULL CHECK (length(trim(title)) > 0),
    summary VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL CHECK (length(trim(explanation)) > 0)
);

CREATE TABLE pinyin_examples (
    item_id VARCHAR NOT NULL REFERENCES pinyin_items(id),
    position UINTEGER NOT NULL CHECK (position > 0),
    example_text VARCHAR NOT NULL CHECK (length(trim(example_text)) > 0),
    explanation VARCHAR NOT NULL CHECK (length(trim(explanation)) > 0),
    PRIMARY KEY (item_id, position)
);

CREATE TABLE grammar_teaching (
    id UINTEGER PRIMARY KEY,
    category_id INTEGER REFERENCES grammar_categories(id),
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    label VARCHAR NOT NULL CHECK (length(trim(label)) > 0),
    explanation VARCHAR NOT NULL CHECK (length(trim(explanation)) > 0),
    orthography_code VARCHAR NOT NULL REFERENCES orthographies(code),
    example_text VARCHAR NOT NULL CHECK (length(trim(example_text)) > 0),
    UNIQUE (id, pattern_id)
);

CREATE TABLE grammar_example_transcriptions (
    example_id UINTEGER NOT NULL REFERENCES grammar_teaching(id),
    system_code VARCHAR NOT NULL REFERENCES transcription_systems(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    PRIMARY KEY (example_id, system_code, ordinal)
);

CREATE TABLE grammar_example_translations (
    example_id UINTEGER NOT NULL REFERENCES grammar_teaching(id),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    PRIMARY KEY (example_id, language_code, ordinal)
);

CREATE TABLE grammar_guided_questions (
    category_id INTEGER NOT NULL REFERENCES grammar_categories(id),
    question_id UINTEGER NOT NULL CHECK (question_id > 0),
    prompt VARCHAR NOT NULL CHECK (length(trim(prompt)) > 0),
    rationale VARCHAR NOT NULL CHECK (length(trim(rationale)) > 0),
    language_code VARCHAR NOT NULL REFERENCES definition_languages(code),
    PRIMARY KEY (category_id, question_id)
);

CREATE TABLE grammar_guided_choices (
    category_id INTEGER NOT NULL,
    question_id UINTEGER NOT NULL,
    ordinal UINTEGER NOT NULL CHECK (ordinal > 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    is_correct BOOLEAN NOT NULL,
    PRIMARY KEY (category_id, question_id, ordinal),
    UNIQUE (category_id, question_id, text),
    FOREIGN KEY (category_id, question_id) REFERENCES grammar_guided_questions(category_id, question_id)
);

CREATE TABLE grammar_slot_order_constraints (
    pattern_id INTEGER NOT NULL,
    realization_id UINTEGER NOT NULL,
    before_slot_id UINTEGER NOT NULL,
    after_slot_id UINTEGER NOT NULL,
    PRIMARY KEY (pattern_id, realization_id, before_slot_id, after_slot_id),
    FOREIGN KEY (pattern_id, realization_id, before_slot_id) REFERENCES grammar_realization_slots(pattern_id, realization_id, slot_id),
    FOREIGN KEY (pattern_id, realization_id, after_slot_id) REFERENCES grammar_realization_slots(pattern_id, realization_id, slot_id),
    CHECK (before_slot_id <> after_slot_id)
);

CREATE TABLE grammar_example_realizations (
    example_id UINTEGER NOT NULL,
    pattern_id INTEGER NOT NULL,
    realization_id UINTEGER NOT NULL,
    PRIMARY KEY (example_id, pattern_id, realization_id),
    FOREIGN KEY (example_id, pattern_id) REFERENCES grammar_teaching(id, pattern_id),
    FOREIGN KEY (pattern_id, realization_id) REFERENCES grammar_realizations(pattern_id, realization_id)
);

CREATE TABLE learning_targets (
    target_type VARCHAR NOT NULL REFERENCES learning_target_types(code),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    PRIMARY KEY (target_type, item_id)
);

CREATE TABLE lexical_entry_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'lexical_entry'),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (entry_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    CHECK (item_id = CAST(entry_id AS VARCHAR))
);

CREATE TABLE grammar_construction_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'grammar_construction'),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (pattern_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    CHECK (item_id = CAST(pattern_id AS VARCHAR))
);

CREATE TABLE graphic_unit_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'graphic_unit'),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    unit_id VARCHAR NOT NULL REFERENCES graphic_units(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (unit_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    CHECK (item_id = unit_id)
);

CREATE TABLE graphic_index_category_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'graphic_index_category'),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    category_id INTEGER NOT NULL REFERENCES graphic_index_categories(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (category_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    CHECK (item_id = CAST(category_id AS VARCHAR))
);

CREATE TABLE pronunciation_lesson_targets (
    target_type VARCHAR NOT NULL CHECK (target_type = 'pronunciation_lesson'),
    item_id VARCHAR NOT NULL CHECK (length(item_id) > 0),
    pronunciation_item_id VARCHAR NOT NULL REFERENCES pinyin_items(id),
    PRIMARY KEY (target_type, item_id),
    UNIQUE (pronunciation_item_id),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id),
    CHECK (item_id = pronunciation_item_id)
);

CREATE VIEW resolved_learning_targets AS
SELECT target_type, item_id FROM lexical_entry_targets
UNION ALL
SELECT target_type, item_id FROM grammar_construction_targets
UNION ALL
SELECT target_type, item_id FROM graphic_unit_targets
UNION ALL
SELECT target_type, item_id FROM graphic_index_category_targets
UNION ALL
SELECT target_type, item_id FROM pronunciation_lesson_targets;

CREATE VIEW unresolved_learning_targets AS
SELECT t.target_type, t.item_id
FROM learning_targets t
LEFT JOIN resolved_learning_targets r
    ON t.target_type = r.target_type AND t.item_id = r.item_id
GROUP BY t.target_type, t.item_id
HAVING count(r.item_id) <> 1;

CREATE TABLE material_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL,
    position UINTEGER NOT NULL CHECK (position > 0),
    target_type VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, target_type, item_id),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind),
    FOREIGN KEY (kind, target_type) REFERENCES collection_type_targets(collection_kind, target_type),
    FOREIGN KEY (target_type, item_id) REFERENCES learning_targets(target_type, item_id)
);

CREATE VIEW material_membership AS
SELECT m.set_id, m.kind, m.position, m.target_type, m.item_id AS material_id,
    t.recognition_domain AS domain
FROM material_members m
JOIN learning_target_types t ON t.code = m.target_type;

CREATE TABLE material_progress_manifest (
    set_id VARCHAR PRIMARY KEY REFERENCES material_sets(id),
    total_items UINTEGER NOT NULL CHECK (total_items > 0),
    membership_fingerprint VARCHAR NOT NULL CHECK (length(membership_fingerprint) = 64)
);

CREATE INDEX idx_material_member_target ON material_members(target_type, item_id);

CREATE TABLE ambient_characters (
    position UINTEGER PRIMARY KEY CHECK (position BETWEEN 1 AND 256),
    character VARCHAR NOT NULL UNIQUE REFERENCES graphic_units(id)
);

CREATE TABLE dictionary_schema (
    version UINTEGER PRIMARY KEY CHECK (version > 0)
);

CREATE TABLE exercise_categories (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE,
    title VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL UNIQUE
);

CREATE TABLE exercise_interaction_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_material_capabilities (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_verdict_authorities (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_external_services (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_preparation_kinds (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_session_hosts (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_implementations (
    id USMALLINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE,
    contract_version UINTEGER NOT NULL CHECK (contract_version > 0)
);

CREATE TABLE exercise_definitions (
    exercise_code VARCHAR PRIMARY KEY,
    implementation_id USMALLINT NOT NULL REFERENCES exercise_implementations(id),
    category_id UTINYINT NOT NULL REFERENCES exercise_categories(id),
    material_capability_id UTINYINT NOT NULL REFERENCES exercise_material_capabilities(id),
    verdict_authority_id UTINYINT NOT NULL REFERENCES exercise_verdict_authorities(id),
    title VARCHAR NOT NULL,
    presentation_description VARCHAR NOT NULL,
    icon_code VARCHAR NOT NULL,
    configuration_tab VARCHAR NOT NULL,
    quick BOOLEAN NOT NULL,
    configuration_order UINTEGER NOT NULL,
    playlist_order UINTEGER NOT NULL,
    description VARCHAR NOT NULL,
    visible_input_contract VARCHAR NOT NULL,
    learner_output_contract VARCHAR NOT NULL,
    enabled BOOLEAN NOT NULL
);

CREATE TABLE product_plugins (
    id USMALLINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE CHECK (length(code) > 0),
    name VARCHAR NOT NULL CHECK (length(name) > 0)
);

CREATE TABLE exercise_implementation_plugins (
    implementation_id USMALLINT PRIMARY KEY REFERENCES exercise_implementations(id),
    plugin_id USMALLINT NOT NULL REFERENCES product_plugins(id)
);

CREATE TABLE exercise_stimulus_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_presentation_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_response_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_feedback_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_capability_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_stimuli (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    role VARCHAR NOT NULL,
    type_id UTINYINT NOT NULL REFERENCES exercise_stimulus_types(id),
    ordinal UINTEGER NOT NULL,
    optional BOOLEAN NOT NULL,
    repeated BOOLEAN NOT NULL,
    PRIMARY KEY (exercise_code, role),
    UNIQUE (exercise_code, ordinal)
);

CREATE TABLE exercise_presentations (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    role VARCHAR NOT NULL,
    type_id UTINYINT NOT NULL REFERENCES exercise_presentation_types(id),
    ordinal UINTEGER NOT NULL,
    optional BOOLEAN NOT NULL,
    repeated BOOLEAN NOT NULL,
    PRIMARY KEY (exercise_code, role),
    UNIQUE (exercise_code, ordinal)
);

CREATE TABLE exercise_responses (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    role VARCHAR NOT NULL,
    type_id UTINYINT NOT NULL REFERENCES exercise_response_types(id),
    ordinal UINTEGER NOT NULL,
    optional BOOLEAN NOT NULL,
    repeated BOOLEAN NOT NULL,
    PRIMARY KEY (exercise_code, role),
    UNIQUE (exercise_code, ordinal)
);

CREATE TABLE exercise_interactions (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    role VARCHAR NOT NULL,
    mechanic_id UTINYINT NOT NULL REFERENCES exercise_interaction_types(id),
    response_role VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    alternative_group VARCHAR,
    PRIMARY KEY (exercise_code, role),
    UNIQUE (exercise_code, ordinal),
    FOREIGN KEY (exercise_code, response_role) REFERENCES exercise_responses(exercise_code, role)
);

CREATE TABLE exercise_modalities (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE exercise_variants (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    code VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    PRIMARY KEY (exercise_code, code),
    UNIQUE (exercise_code, ordinal)
);

CREATE TABLE exercise_variant_stimuli (
    exercise_code VARCHAR NOT NULL,
    variant_code VARCHAR NOT NULL,
    stimulus_role VARCHAR NOT NULL,
    modality_id UTINYINT NOT NULL REFERENCES exercise_modalities(id),
    PRIMARY KEY (exercise_code, variant_code, stimulus_role),
    FOREIGN KEY (exercise_code, variant_code) REFERENCES exercise_variants(exercise_code, code),
    FOREIGN KEY (exercise_code, stimulus_role) REFERENCES exercise_stimuli(exercise_code, role)
);

CREATE TABLE exercise_preparations (
    exercise_code VARCHAR NOT NULL,
    preparation_id UTINYINT NOT NULL REFERENCES exercise_preparation_kinds(id),
    is_default BOOLEAN NOT NULL,
    PRIMARY KEY (exercise_code, preparation_id),
    FOREIGN KEY (exercise_code) REFERENCES exercise_definitions(exercise_code)
);

CREATE TABLE exercise_preparation_services (
    exercise_code VARCHAR NOT NULL,
    preparation_id UTINYINT NOT NULL,
    service_id UTINYINT NOT NULL REFERENCES exercise_external_services(id),
    PRIMARY KEY (exercise_code, preparation_id, service_id),
    FOREIGN KEY (exercise_code, preparation_id) REFERENCES exercise_preparations(exercise_code, preparation_id)
);

CREATE TABLE exercise_hosts (
    exercise_code VARCHAR NOT NULL,
    host_id UTINYINT NOT NULL REFERENCES exercise_session_hosts(id),
    PRIMARY KEY (exercise_code, host_id),
    FOREIGN KEY (exercise_code) REFERENCES exercise_definitions(exercise_code)
);

CREATE TABLE exercise_assessment_services (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    type_id UTINYINT NOT NULL REFERENCES exercise_external_services(id),
    PRIMARY KEY (exercise_code, type_id)
);

CREATE TABLE exercise_feedback (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    type_id UTINYINT NOT NULL REFERENCES exercise_feedback_types(id),
    PRIMARY KEY (exercise_code, type_id)
);

CREATE TABLE exercise_capability_requirements (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    type_id UTINYINT NOT NULL REFERENCES exercise_capability_types(id),
    PRIMARY KEY (exercise_code, type_id)
);

CREATE TABLE visual_representation_kinds (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE visual_interpretation_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE visual_assessment_outcomes (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);

CREATE TABLE visual_methodologies (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    description VARCHAR NOT NULL,
    max_subject_chars UINTEGER NOT NULL CHECK (max_subject_chars > 0),
    max_rationale_chars UINTEGER NOT NULL CHECK (max_rationale_chars > 0),
    max_family_memberships UINTEGER NOT NULL CHECK (max_family_memberships > 0),
    max_representations UINTEGER NOT NULL CHECK (max_representations > 0),
    fingerprint_contract VARCHAR NOT NULL,
    definition_sha256 VARCHAR NOT NULL CHECK (length(definition_sha256) = 64),
    PRIMARY KEY (methodology_id, version)
);

CREATE TABLE visual_methodology_kinds (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    kind_id UTINYINT NOT NULL REFERENCES visual_representation_kinds(id),
    description VARCHAR NOT NULL,
    PRIMARY KEY (methodology_id, version, kind_id),
    FOREIGN KEY (methodology_id, version) REFERENCES visual_methodologies(methodology_id, version)
);

CREATE TABLE visual_families (
    family_id VARCHAR PRIMARY KEY CHECK (length(family_id) = 64),
    label VARCHAR NOT NULL,
    normalized_label VARCHAR NOT NULL UNIQUE,
    definition VARCHAR NOT NULL,
    origin VARCHAR NOT NULL CHECK (origin IN ('editorial', 'ai_assisted')),
    model_provider VARCHAR,
    model_name VARCHAR,
    proposal_sha256 VARCHAR CHECK (proposal_sha256 IS NULL OR length(proposal_sha256) = 64),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    CHECK ((origin = 'editorial' AND model_provider IS NULL AND model_name IS NULL AND proposal_sha256 IS NULL) OR (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND proposal_sha256 IS NOT NULL))
);

CREATE TABLE visual_family_aliases (
    normalized_alias VARCHAR PRIMARY KEY,
    family_id VARCHAR NOT NULL REFERENCES visual_families(family_id),
    alias VARCHAR NOT NULL
);

CREATE TABLE visual_representations (
    representation_id VARCHAR PRIMARY KEY CHECK (length(representation_id) = 64),
    kind_id UTINYINT NOT NULL REFERENCES visual_representation_kinds(id),
    visual_subject VARCHAR NOT NULL,
    origin VARCHAR NOT NULL CHECK (origin IN ('editorial', 'ai_assisted')),
    model_provider VARCHAR,
    model_name VARCHAR,
    proposal_sha256 VARCHAR CHECK (proposal_sha256 IS NULL OR length(proposal_sha256) = 64),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    UNIQUE (kind_id, visual_subject),
    CHECK ((origin = 'editorial' AND model_provider IS NULL AND model_name IS NULL AND proposal_sha256 IS NULL) OR (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND proposal_sha256 IS NOT NULL))
);

CREATE TABLE visual_family_members (
    representation_id VARCHAR NOT NULL REFERENCES visual_representations(representation_id),
    family_id VARCHAR NOT NULL REFERENCES visual_families(family_id),
    PRIMARY KEY (representation_id, family_id)
);

CREATE TABLE visual_assessments (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    rationale VARCHAR NOT NULL,
    input_sha256 VARCHAR NOT NULL CHECK (length(input_sha256) = 64),
    input_current BOOLEAN NOT NULL,
    origin VARCHAR NOT NULL CHECK (origin IN ('editorial', 'ai_assisted')),
    model_provider VARCHAR,
    model_name VARCHAR,
    proposal_sha256 VARCHAR CHECK (proposal_sha256 IS NULL OR length(proposal_sha256) = 64),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (methodology_id, version, sense_id),
    FOREIGN KEY (methodology_id, version) REFERENCES visual_methodologies(methodology_id, version),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    CHECK ((origin = 'editorial' AND model_provider IS NULL AND model_name IS NULL AND proposal_sha256 IS NULL) OR (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND proposal_sha256 IS NOT NULL))
);

CREATE TABLE visual_assessment_results (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    outcome_id UTINYINT NOT NULL REFERENCES visual_assessment_outcomes(id),
    PRIMARY KEY (methodology_id, version, sense_id),
    FOREIGN KEY (methodology_id, version, sense_id)
        REFERENCES visual_assessments(methodology_id, version, sense_id)
);

CREATE TABLE visual_assessment_representations (
    methodology_id VARCHAR NOT NULL,
    version UINTEGER NOT NULL,
    sense_id UINTEGER NOT NULL,
    representation_id VARCHAR NOT NULL REFERENCES visual_representations(representation_id),
    interpretation_id UTINYINT NOT NULL REFERENCES visual_interpretation_types(id),
    rationale VARCHAR NOT NULL,
    rank UINTEGER NOT NULL CHECK (rank > 0),
    review_status VARCHAR NOT NULL CHECK (review_status IN ('pending', 'reviewed')),
    PRIMARY KEY (methodology_id, version, sense_id, representation_id),
    UNIQUE (methodology_id, version, sense_id, rank),
    FOREIGN KEY (methodology_id, version, sense_id) REFERENCES visual_assessments(methodology_id, version, sense_id)
);

CREATE INDEX idx_visual_assessments_entry ON visual_assessments(entry_id);
CREATE INDEX idx_visual_family_members_family ON visual_family_members(family_id);
CREATE INDEX idx_visual_assessment_representations_subject ON visual_assessment_representations(representation_id);
CREATE INDEX idx_visual_family_aliases_family ON visual_family_aliases(family_id);

CREATE TABLE exercise_parameter_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);
CREATE TABLE exercise_parameters (
    code VARCHAR PRIMARY KEY,
    type_id UTINYINT NOT NULL REFERENCES exercise_parameter_types(id),
    title VARCHAR NOT NULL,
    description VARCHAR
);
CREATE TABLE exercise_parameter_groups (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    code VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    PRIMARY KEY (exercise_code, code),
    UNIQUE (exercise_code, ordinal)
);
CREATE TABLE exercise_parameter_bindings (
    exercise_code VARCHAR NOT NULL,
    parameter_code VARCHAR NOT NULL REFERENCES exercise_parameters(code),
    group_code VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    min_count UTINYINT NOT NULL,
    max_count UTINYINT NOT NULL,
    execution_path VARCHAR NOT NULL,
    is_collection BOOLEAN NOT NULL,
    title_override VARCHAR,
    description_override VARCHAR,
    PRIMARY KEY (exercise_code, parameter_code),
    FOREIGN KEY (exercise_code, group_code) REFERENCES exercise_parameter_groups(exercise_code, code),
    UNIQUE (exercise_code, group_code, ordinal),
    CHECK (min_count > 0 AND max_count >= min_count),
    CHECK (is_collection OR (min_count = 1 AND max_count = 1))
);
CREATE TABLE exercise_parameter_options (
    exercise_code VARCHAR NOT NULL,
    parameter_code VARCHAR NOT NULL,
    option_code VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    boolean_value BOOLEAN,
    integer_value INTEGER,
    text_value VARCHAR,
    variant_code VARCHAR,
    is_default BOOLEAN NOT NULL,
    description VARCHAR,
    PRIMARY KEY (exercise_code, parameter_code, option_code),
    FOREIGN KEY (exercise_code, parameter_code) REFERENCES exercise_parameter_bindings(exercise_code, parameter_code),
    FOREIGN KEY (exercise_code, variant_code) REFERENCES exercise_variants(exercise_code, code),
    UNIQUE (exercise_code, parameter_code, ordinal),
    CHECK ((CASE WHEN boolean_value IS NULL THEN 0 ELSE 1 END + CASE WHEN integer_value IS NULL THEN 0 ELSE 1 END + CASE WHEN text_value IS NULL THEN 0 ELSE 1 END) = 1),
    CHECK (variant_code IS NULL OR (text_value IS NOT NULL AND variant_code = text_value))
);
CREATE TABLE exercise_parameter_exclusions (
    exercise_code VARCHAR NOT NULL,
    parameter_code VARCHAR NOT NULL,
    option_code VARCHAR NOT NULL,
    other_parameter_code VARCHAR NOT NULL,
    other_option_code VARCHAR NOT NULL,
    PRIMARY KEY (exercise_code, parameter_code, option_code, other_parameter_code, other_option_code),
    FOREIGN KEY (exercise_code, parameter_code, option_code) REFERENCES exercise_parameter_options(exercise_code, parameter_code, option_code),
    FOREIGN KEY (exercise_code, other_parameter_code, other_option_code) REFERENCES exercise_parameter_options(exercise_code, parameter_code, option_code),
    CHECK (parameter_code <> other_parameter_code)
);
CREATE TABLE exercise_parameter_visibility (
    exercise_code VARCHAR NOT NULL,
    parameter_code VARCHAR NOT NULL,
    controller_code VARCHAR NOT NULL,
    controller_option_code VARCHAR NOT NULL,
    PRIMARY KEY (exercise_code, parameter_code, controller_code, controller_option_code),
    FOREIGN KEY (exercise_code, parameter_code) REFERENCES exercise_parameter_bindings(exercise_code, parameter_code),
    FOREIGN KEY (exercise_code, controller_code, controller_option_code) REFERENCES exercise_parameter_options(exercise_code, parameter_code, option_code),
    CHECK (parameter_code <> controller_code)
);
CREATE TABLE exercise_presets (
    exercise_code VARCHAR NOT NULL REFERENCES exercise_definitions(exercise_code),
    code VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    PRIMARY KEY (exercise_code, code),
    UNIQUE (exercise_code, ordinal)
);
CREATE TABLE exercise_preset_values (
    exercise_code VARCHAR NOT NULL,
    preset_code VARCHAR NOT NULL,
    parameter_code VARCHAR NOT NULL,
    option_code VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    PRIMARY KEY (exercise_code, preset_code, parameter_code, option_code),
    UNIQUE (exercise_code, preset_code, parameter_code, ordinal),
    FOREIGN KEY (exercise_code, preset_code) REFERENCES exercise_presets(exercise_code, code),
    FOREIGN KEY (exercise_code, parameter_code, option_code) REFERENCES exercise_parameter_options(exercise_code, parameter_code, option_code)
);

CREATE TABLE proficiency_frameworks (
    code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    edition VARCHAR NOT NULL,
    PRIMARY KEY (code)
);

CREATE TABLE proficiency_levels (
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    ordinal UINTEGER NOT NULL,
    PRIMARY KEY (framework_code, level_code),
    UNIQUE (framework_code, ordinal),
    CHECK (ordinal > 0),
    FOREIGN KEY (framework_code) REFERENCES proficiency_frameworks(code)
);

CREATE TABLE lexical_proficiency_assignments (
    entry_id UINTEGER NOT NULL,
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    PRIMARY KEY (entry_id, framework_code),
    FOREIGN KEY (entry_id) REFERENCES lexical_entries(id),
    FOREIGN KEY (framework_code, level_code) REFERENCES proficiency_levels(framework_code, level_code)
);

CREATE TABLE lexical_form_proficiency_assignments (
    entry_id UINTEGER NOT NULL,
    form_order INTEGER NOT NULL,
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    PRIMARY KEY (entry_id, form_order, framework_code),
    FOREIGN KEY (entry_id, form_order) REFERENCES lexical_forms(entry_id, form_order),
    FOREIGN KEY (framework_code, level_code) REFERENCES proficiency_levels(framework_code, level_code)
);

CREATE TABLE graphic_proficiency_assignments (
    unit_id VARCHAR NOT NULL,
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    PRIMARY KEY (unit_id, framework_code),
    FOREIGN KEY (unit_id) REFERENCES graphic_units(id),
    FOREIGN KEY (framework_code, level_code) REFERENCES proficiency_levels(framework_code, level_code)
);

CREATE TABLE grammar_proficiency_assignments (
    pattern_id INTEGER NOT NULL,
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    PRIMARY KEY (pattern_id, framework_code),
    FOREIGN KEY (pattern_id) REFERENCES grammar_patterns(id),
    FOREIGN KEY (framework_code, level_code) REFERENCES proficiency_levels(framework_code, level_code)
);

CREATE TABLE linguistic_property_types (
    code VARCHAR NOT NULL,
    domain_code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (code)
);

CREATE TABLE language_property_assertions (
    property_code VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL,
    state VARCHAR NOT NULL,
    PRIMARY KEY (property_code, source_id),
    CHECK (state IN ('present', 'absent', 'unknown')),
    FOREIGN KEY (property_code) REFERENCES linguistic_property_types(code),
    FOREIGN KEY (source_id) REFERENCES data_sources(source_id)
);

CREATE TABLE dictionary_capability_types (
    code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (code)
);

CREATE TABLE dictionary_capabilities (
    capability_code VARCHAR NOT NULL,
    coverage VARCHAR NOT NULL,
    PRIMARY KEY (capability_code),
    CHECK (coverage IN ('available', 'partial', 'absent', 'unknown')),
    FOREIGN KEY (capability_code) REFERENCES dictionary_capability_types(code)
);

CREATE TABLE lexical_entry_types (
    code VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    PRIMARY KEY (code)
);

CREATE TABLE lexical_entry_type_assignments (
    entry_id UINTEGER NOT NULL,
    type_code VARCHAR NOT NULL,
    PRIMARY KEY (entry_id, type_code),
    FOREIGN KEY (entry_id) REFERENCES lexical_entries(id),
    FOREIGN KEY (type_code) REFERENCES lexical_entry_types(code)
);

CREATE INDEX idx_lexical_proficiency_level ON lexical_proficiency_assignments(framework_code, level_code, entry_id);

CREATE VIEW lexical_entry_proficiency_projection AS
SELECT e.*, CAST(h2.level_code AS UTINYINT) AS hsk2_level,
       CAST(CASE WHEN h3.level_code = '7-9' THEN '7' ELSE h3.level_code END AS UTINYINT) AS hsk3_level
FROM lexical_entries e
LEFT JOIN lexical_proficiency_assignments h2 ON h2.entry_id = e.id AND h2.framework_code = 'hsk2'
LEFT JOIN lexical_proficiency_assignments h3 ON h3.entry_id = e.id AND h3.framework_code = 'hsk3';

CREATE VIEW lexical_form_proficiency_projection AS
SELECT f.*, CAST(h2.level_code AS UTINYINT) AS hsk2_level,
       CAST(CASE WHEN h3.level_code = '7-9' THEN '7' ELSE h3.level_code END AS UTINYINT) AS hsk3_level
FROM lexical_forms f
LEFT JOIN lexical_form_proficiency_assignments h2 ON h2.entry_id = f.entry_id AND h2.form_order = f.form_order AND h2.framework_code = 'hsk2'
LEFT JOIN lexical_form_proficiency_assignments h3 ON h3.entry_id = f.entry_id AND h3.form_order = f.form_order AND h3.framework_code = 'hsk3';
