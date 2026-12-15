CREATE TABLE lexical_entries (
    id UINTEGER PRIMARY KEY,
    simplified VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    pinyin_numeric VARCHAR NOT NULL,
    hsk2_level UTINYINT CHECK (hsk2_level BETWEEN 1 AND 6),
    hsk3_level UTINYINT CHECK (hsk3_level BETWEEN 1 AND 7),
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

CREATE INDEX idx_words_hsk3 ON lexical_entries (hsk3_level);
CREATE INDEX idx_words_hsk2 ON lexical_entries (hsk2_level);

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
    PRIMARY KEY (word_id, form_order)
);

CREATE TABLE lexical_search_updates (
    word_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id)
);

CREATE INDEX idx_word_search_keys_simplified ON word_search_keys (simplified);
CREATE INDEX idx_word_search_keys_traditional ON word_search_keys (traditional);
CREATE INDEX idx_word_search_keys_pinyin_plain ON word_search_keys (pinyin_plain);
CREATE INDEX idx_word_search_keys_pinyin_numeric ON word_search_keys (pinyin_numeric);

CREATE TABLE characters (
    character VARCHAR PRIMARY KEY,
    unicode_scalar INTEGER NOT NULL UNIQUE CHECK (unicode_scalar > 0)
);

CREATE TABLE data_sources (
    source_id VARCHAR PRIMARY KEY,
    source_name VARCHAR NOT NULL,
    source_version VARCHAR NOT NULL,
    source_sha256 VARCHAR NOT NULL CHECK (length(source_sha256) = 64),
    license_id VARCHAR NOT NULL,
    provenance_uri VARCHAR NOT NULL
);

CREATE TABLE radicals (
    radical_number INTEGER PRIMARY KEY CHECK (radical_number BETWEEN 1 AND 214),
    radical_glyph VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE radical_forms (
    radical_number INTEGER NOT NULL REFERENCES radicals(radical_number),
    source_radical_key VARCHAR NOT NULL CHECK (length(trim(source_radical_key)) > 0),
    radical_symbol VARCHAR,
    unified_ideograph VARCHAR NOT NULL CHECK (length(trim(unified_ideograph)) > 0),
    form_kind VARCHAR NOT NULL CHECK (form_kind IN ('canonical', 'variant')),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (radical_number, source_radical_key, source_id)
);

CREATE TABLE character_radicals (
    character VARCHAR NOT NULL REFERENCES characters(character),
    radical_number INTEGER NOT NULL REFERENCES radicals(radical_number),
    source_radical_key VARCHAR NOT NULL,
    residual_strokes INTEGER,
    relation_kind VARCHAR NOT NULL CHECK (relation_kind IN ('dictionary_radical', 'other_radical')),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (character, radical_number, source_radical_key, relation_kind, source_id)
);

CREATE INDEX idx_character_radicals_number ON character_radicals (radical_number, residual_strokes);

CREATE TABLE character_stroke_counts (
    character VARCHAR NOT NULL REFERENCES characters(character),
    stroke_count INTEGER NOT NULL CHECK (stroke_count > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (character, source_id)
);

CREATE TABLE character_decompositions (
    token VARCHAR PRIMARY KEY CHECK (length(token) = 1 OR length(token) = 5),
    composition_kind VARCHAR NOT NULL CHECK (length(composition_kind) > 0),
    component_count INTEGER NOT NULL CHECK (component_count BETWEEN 0 AND 32),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

CREATE TABLE character_components (
    token VARCHAR NOT NULL REFERENCES character_decompositions(token),
    component_order INTEGER NOT NULL CHECK (component_order BETWEEN 1 AND 32),
    component_token VARCHAR NOT NULL CHECK (length(component_token) = 1 OR length(component_token) = 5),
    PRIMARY KEY (token, component_order)
);

CREATE INDEX idx_character_components_token ON character_components (component_token);

CREATE TABLE hanzi_build_layouts (
    character VARCHAR PRIMARY KEY REFERENCES character_decompositions(token) CHECK (length(character) = 1),
    slots_json VARCHAR NOT NULL CHECK (length(slots_json) > 0)
);

CREATE TABLE character_stroke_references (
    character VARCHAR PRIMARY KEY CHECK (length(character) = 1),
    stroke_count INTEGER NOT NULL CHECK (stroke_count > 0),
    strokes_json VARCHAR NOT NULL,
    medians_json VARCHAR NOT NULL,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id)
);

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
    character VARCHAR NOT NULL REFERENCES characters(character),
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
    label VARCHAR NOT NULL CHECK (length(label) > 0),
    pinyin VARCHAR,
    explanation VARCHAR NOT NULL CHECK (length(explanation) > 0),
    provenance VARCHAR NOT NULL,
    short_label VARCHAR,
    pattern VARCHAR,
    "function" VARCHAR,
    CHECK ((short_label IS NULL AND pattern IS NULL AND "function" IS NULL) OR
           (short_label IS NOT NULL AND pattern IS NOT NULL AND "function" IS NOT NULL AND
            length(trim(short_label)) > 0 AND length(trim(pattern)) > 0 AND
            "function" IN ('ability', 'addition', 'assistance', 'causation', 'cause', 'change', 'comparison', 'completion', 'condition', 'continuing_state', 'contrast', 'degree', 'direction', 'disposal', 'duration', 'emphasis', 'existence', 'experience', 'frequency', 'identity', 'intention', 'interrogative', 'location', 'modification', 'negation', 'nominalization', 'obligation', 'ongoing_action', 'passive', 'permission', 'possession', 'purpose', 'quantity', 'repetition', 'request', 'result', 'sentence_structure', 'sequence', 'simultaneity')))
);

CREATE TABLE grammar_pattern_categories (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    category_id INTEGER NOT NULL REFERENCES grammar_categories(id),
    PRIMARY KEY (pattern_id, category_id)
);

CREATE TABLE grammar_pattern_relations (
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    related_pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    relation VARCHAR NOT NULL CHECK (relation IN ('related', 'prerequisite')),
    CHECK (pattern_id <> related_pattern_id),
    PRIMARY KEY (pattern_id, related_pattern_id, relation)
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
    hsk2_level UTINYINT CHECK (hsk2_level BETWEEN 1 AND 6),
    hsk3_level UTINYINT CHECK (hsk3_level BETWEEN 1 AND 7),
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
    character VARCHAR REFERENCES characters(character),
    entry_id UINTEGER REFERENCES lexical_entries(id),
    sense_id UINTEGER,
    pattern_id INTEGER REFERENCES grammar_patterns(id),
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
    FOREIGN KEY (framework_id, version) REFERENCES difficulty_frameworks(framework_id, version),
    FOREIGN KEY (framework_id, version, level) REFERENCES difficulty_levels(framework_id, version, level),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    CHECK ((entity_type = 'hanzi' AND character IS NOT NULL AND entry_id IS NULL AND sense_id IS NULL AND pattern_id IS NULL AND target_key = character) OR
           (entity_type = 'vocabulary' AND character IS NULL AND entry_id IS NOT NULL AND pattern_id IS NULL AND target_key = CAST(entry_id AS VARCHAR) || ':' || CAST(coalesce(sense_id, 0) AS VARCHAR)) OR
           (entity_type = 'grammar' AND character IS NULL AND entry_id IS NULL AND sense_id IS NULL AND pattern_id IS NOT NULL AND target_key = CAST(pattern_id AS VARCHAR))),
    CHECK ((model_provider IS NULL AND model_name IS NULL) OR
           (origin = 'ai_assisted' AND model_provider IS NOT NULL AND model_name IS NOT NULL AND length(trim(model_provider)) > 0 AND length(trim(model_name)) > 0)),
    CHECK ((assessed_weight = 100 AND score_hundredths IS NOT NULL AND level IS NOT NULL AND level = CAST(floor((score_hundredths + 50) / 100.0) AS INTEGER)) OR
           (assessed_weight < 100 AND score_hundredths IS NULL AND level IS NULL))
);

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
    character VARCHAR NOT NULL REFERENCES characters(character),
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

CREATE TABLE material_sets (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(id) <= 96),
    kind VARCHAR NOT NULL CHECK (kind IN ('vocabulary', 'grammar', 'character', 'radical', 'pinyin')),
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
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    explanation VARCHAR NOT NULL,
    hanzi VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    translation VARCHAR NOT NULL
);

CREATE TABLE material_vocabulary_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL DEFAULT 'vocabulary' CHECK (kind = 'vocabulary'),
    position UINTEGER NOT NULL CHECK (position > 0),
    entry_id UINTEGER NOT NULL REFERENCES lexical_entries(id),
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, entry_id),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind)
);

CREATE TABLE material_grammar_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL DEFAULT 'grammar' CHECK (kind = 'grammar'),
    position UINTEGER NOT NULL CHECK (position > 0),
    pattern_id INTEGER NOT NULL REFERENCES grammar_patterns(id),
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, pattern_id),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind)
);

CREATE TABLE material_character_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL DEFAULT 'character' CHECK (kind = 'character'),
    position UINTEGER NOT NULL CHECK (position > 0),
    character VARCHAR NOT NULL REFERENCES characters(character),
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, character),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind)
);

CREATE TABLE material_radical_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL DEFAULT 'radical' CHECK (kind = 'radical'),
    position UINTEGER NOT NULL CHECK (position > 0),
    radical_number INTEGER NOT NULL REFERENCES radicals(radical_number),
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, radical_number),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind)
);

CREATE TABLE material_pinyin_members (
    set_id VARCHAR NOT NULL,
    kind VARCHAR NOT NULL DEFAULT 'pinyin' CHECK (kind = 'pinyin'),
    position UINTEGER NOT NULL CHECK (position > 0),
    item_id VARCHAR NOT NULL REFERENCES pinyin_items(id),
    PRIMARY KEY (set_id, position),
    UNIQUE (set_id, item_id),
    FOREIGN KEY (set_id, kind) REFERENCES material_sets(id, kind)
);

CREATE TABLE material_member_lookup (
    domain VARCHAR NOT NULL CHECK (domain IN ('vocabulary', 'hanzi', 'grammar', 'radical', 'pinyin')),
    item_id VARCHAR NOT NULL,
    set_id VARCHAR NOT NULL REFERENCES material_sets(id),
    PRIMARY KEY (domain, item_id, set_id)
);

CREATE TABLE material_progress_manifest (
    set_id VARCHAR PRIMARY KEY REFERENCES material_sets(id),
    total_items UINTEGER NOT NULL CHECK (total_items > 0),
    membership_fingerprint VARCHAR NOT NULL CHECK (length(membership_fingerprint) = 64)
);

CREATE INDEX idx_material_member_item ON material_member_lookup(item_id);
CREATE INDEX idx_material_vocabulary_set ON material_vocabulary_members(set_id);

CREATE TABLE ambient_characters (
    position UINTEGER PRIMARY KEY CHECK (position BETWEEN 1 AND 256),
    character VARCHAR NOT NULL UNIQUE REFERENCES characters(character)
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
    outcome_id UTINYINT NOT NULL REFERENCES visual_assessment_outcomes(id),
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
