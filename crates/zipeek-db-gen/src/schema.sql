CREATE TABLE words (
    id              INTEGER PRIMARY KEY,
    simplified      VARCHAR NOT NULL,
    traditional     VARCHAR,
    pinyin          VARCHAR NOT NULL,
    pinyin_numeric  VARCHAR,
    english         VARCHAR,
    part_of_speech  VARCHAR,
    hsk2_level      INTEGER,
    hsk3_level      INTEGER,
    frequency       INTEGER,
    CONSTRAINT uq_word UNIQUE (simplified, pinyin)
);

CREATE INDEX idx_words_hsk3 ON words (hsk3_level);
CREATE INDEX idx_words_hsk2 ON words (hsk2_level);

CREATE TABLE word_search_documents (
    word_id INTEGER PRIMARY KEY REFERENCES words(id),
    english_text VARCHAR NOT NULL
);

CREATE TABLE word_search_keys (
    word_id INTEGER PRIMARY KEY REFERENCES words(id),
    simplified VARCHAR NOT NULL,
    traditional VARCHAR NOT NULL,
    pinyin_plain VARCHAR NOT NULL,
    pinyin_numeric VARCHAR NOT NULL
);

CREATE INDEX idx_word_search_keys_simplified ON word_search_keys (simplified);
CREATE INDEX idx_word_search_keys_traditional ON word_search_keys (traditional);
CREATE INDEX idx_word_search_keys_pinyin_plain ON word_search_keys (pinyin_plain);
CREATE INDEX idx_word_search_keys_pinyin_numeric ON word_search_keys (pinyin_numeric);


CREATE TABLE dictionary_versions (
    snapshot_fingerprint VARCHAR PRIMARY KEY,
    provenance VARCHAR NOT NULL,
    word_count INTEGER NOT NULL CHECK (word_count >= 0),
    sense_count INTEGER NOT NULL CHECK (sense_count >= 0)
);

CREATE TABLE vocabulary_identities (
    word_id INTEGER NOT NULL REFERENCES words(id),
    reading_key VARCHAR NOT NULL,
    candidate_key VARCHAR NOT NULL,
    identity_status VARCHAR NOT NULL CHECK (identity_status IN ('unresolved', 'verified')),
    PRIMARY KEY (word_id),
    UNIQUE (candidate_key)
);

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

CREATE TABLE proverbs (
    proverb_id BIGINT PRIMARY KEY CHECK (proverb_id > 0),
    traditional VARCHAR NOT NULL CHECK (length(trim(traditional)) > 0),
    english_translation VARCHAR NOT NULL CHECK (length(trim(english_translation)) > 0),
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (traditional, english_translation)
);

CREATE TABLE expressions (
    expression_id BIGINT PRIMARY KEY,
    simplified VARCHAR NOT NULL,
    traditional VARCHAR,
    pinyin VARCHAR,
    expression_kind VARCHAR NOT NULL CHECK (expression_kind IN ('chengyu', 'yanyu', 'xiehouyu', 'other')),
    literal_gloss VARCHAR,
    figurative_gloss VARCHAR,
    usage_note VARCHAR,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    linked_word_id INTEGER REFERENCES words(id)
);

CREATE TABLE expression_examples (
    expression_id BIGINT NOT NULL REFERENCES expressions(expression_id),
    example_order INTEGER NOT NULL CHECK (example_order > 0),
    chinese_text VARCHAR NOT NULL,
    english_translation VARCHAR,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    PRIMARY KEY (expression_id, example_order)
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
    word_id INTEGER NOT NULL REFERENCES words(id),
    character_position INTEGER NOT NULL CHECK (character_position > 0),
    character VARCHAR NOT NULL REFERENCES characters(character),
    PRIMARY KEY (word_id, character_position)
);

CREATE TABLE word_relations (
    relation_id BIGINT PRIMARY KEY,
    source_spelling VARCHAR NOT NULL,
    relation_type VARCHAR NOT NULL,
    target_spelling VARCHAR NOT NULL,
    source_word_id INTEGER REFERENCES words(id),
    target_word_id INTEGER REFERENCES words(id),
    source_resolution VARCHAR NOT NULL CHECK (source_resolution IN ('resolved', 'missing', 'ambiguous')),
    target_resolution VARCHAR NOT NULL CHECK (target_resolution IN ('resolved', 'missing', 'ambiguous'))
);

CREATE TABLE word_hsk_membership (
    word_id INTEGER NOT NULL REFERENCES words(id),
    system VARCHAR NOT NULL CHECK (system IN ('hsk2', 'hsk3')),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 7),
    PRIMARY KEY (word_id, system)
);

CREATE TABLE word_pos_membership (
    word_id INTEGER NOT NULL REFERENCES words(id),
    pos VARCHAR NOT NULL,
    PRIMARY KEY (word_id, pos)
);

CREATE TABLE word_senses (
    word_id INTEGER NOT NULL REFERENCES words(id),
    sense_order INTEGER NOT NULL CHECK (sense_order > 0),
    gloss VARCHAR NOT NULL CHECK (length(trim(gloss)) > 0),
    source VARCHAR NOT NULL CHECK (source IN ('hsk-primary', 'cc-cedict-fallback', 'cc-cedict')),
    source_ref INTEGER NOT NULL CHECK (source_ref > 0),
    source_gloss_order INTEGER NOT NULL CHECK (source_gloss_order > 0),
    PRIMARY KEY (word_id, sense_order)
);

CREATE TABLE character_gloss_candidates (
    character VARCHAR NOT NULL REFERENCES characters(character),
    source_word_id INTEGER NOT NULL REFERENCES words(id),
    sense_order INTEGER NOT NULL,
    gloss VARCHAR NOT NULL,
    PRIMARY KEY (character, source_word_id, sense_order),
    FOREIGN KEY (source_word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);

CREATE TABLE sense_display (
    word_id INTEGER NOT NULL,
    sense_order INTEGER NOT NULL,
    definition VARCHAR CHECK (definition IS NULL OR length(trim(definition)) > 0),
    derivation VARCHAR NOT NULL CHECK (derivation IN ('source_verbatim', 'explicit_annotation_removed', 'relation_only')),
    sense_kind VARCHAR NOT NULL CHECK (sense_kind IN ('lexical', 'usage_reference', 'cross_reference')),
    CHECK (derivation = 'relation_only' AND definition IS NULL OR derivation <> 'relation_only' AND definition IS NOT NULL),
    PRIMARY KEY (word_id, sense_order),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);

CREATE TABLE sense_qualifiers (
    word_id INTEGER NOT NULL,
    sense_order INTEGER NOT NULL,
    qualifier_kind VARCHAR NOT NULL CHECK (qualifier_kind IN ('region', 'usage', 'register')),
    qualifier_code VARCHAR NOT NULL CHECK (length(trim(qualifier_code)) > 0),
    source_annotation VARCHAR NOT NULL CHECK (length(trim(source_annotation)) > 0),
    extraction_method VARCHAR NOT NULL CHECK (extraction_method = 'explicit_source_annotation'),
    PRIMARY KEY (word_id, sense_order, qualifier_kind, qualifier_code),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);

CREATE TABLE sense_relations (
    word_id INTEGER NOT NULL,
    sense_order INTEGER NOT NULL,
    relation_order INTEGER NOT NULL CHECK (relation_order > 0),
    relation_type VARCHAR NOT NULL CHECK (relation_type IN ('abbreviation_of', 'short_for', 'variant_of', 'also_written_as', 'see_also')),
    target_simplified VARCHAR NOT NULL CHECK (length(trim(target_simplified)) > 0),
    target_traditional VARCHAR,
    target_pinyin VARCHAR,
    source_annotation VARCHAR NOT NULL CHECK (length(trim(source_annotation)) > 0),
    extraction_method VARCHAR NOT NULL CHECK (extraction_method IN ('explicit_source_annotation')),
    PRIMARY KEY (word_id, sense_order, relation_order),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);

CREATE TABLE classifiers (
    classifier_id BIGINT PRIMARY KEY,
    simplified VARCHAR NOT NULL CHECK (length(trim(simplified)) > 0),
    traditional VARCHAR,
    pinyin_numeric VARCHAR NOT NULL CHECK (length(trim(pinyin_numeric)) > 0),
    linked_word_id INTEGER REFERENCES words(id),
    usage_note VARCHAR,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    UNIQUE (simplified, pinyin_numeric, source_id)
);

CREATE TABLE word_classifiers (
    relation_id BIGINT PRIMARY KEY,
    word_id INTEGER NOT NULL REFERENCES words(id),
    sense_order INTEGER,
    classifier_id BIGINT NOT NULL REFERENCES classifiers(classifier_id),
    classifier_order INTEGER NOT NULL CHECK (classifier_order > 0),
    usage_note VARCHAR,
    source_annotation VARCHAR,
    source_id VARCHAR NOT NULL REFERENCES data_sources(source_id),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order),
    UNIQUE (word_id, sense_order, classifier_id, source_id)
);

CREATE INDEX idx_word_classifiers_word ON word_classifiers (word_id, classifier_order);
CREATE INDEX idx_word_classifiers_classifier ON word_classifiers (classifier_id);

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
CREATE TABLE classification_runs (
    id BIGINT PRIMARY KEY,
    model VARCHAR NOT NULL,
    prompt_version VARCHAR NOT NULL,
    taxonomy_version INTEGER NOT NULL CHECK (taxonomy_version > 0),
    input_digest VARCHAR NOT NULL
);
CREATE TABLE sense_pos (
    word_id INTEGER NOT NULL,
    sense_order INTEGER NOT NULL,
    pos_code VARCHAR NOT NULL REFERENCES parts_of_speech(code),
    classification_run_id BIGINT NOT NULL REFERENCES classification_runs(id),
    PRIMARY KEY (word_id, sense_order, pos_code),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);
CREATE TABLE sense_categories (
    word_id INTEGER NOT NULL,
    sense_order INTEGER NOT NULL,
    category_slug VARCHAR NOT NULL REFERENCES categories(slug),
    classification_run_id BIGINT NOT NULL REFERENCES classification_runs(id),
    PRIMARY KEY (word_id, sense_order, category_slug),
    FOREIGN KEY (word_id, sense_order) REFERENCES word_senses(word_id, sense_order)
);


CREATE TABLE grammar_categories (
    id INTEGER PRIMARY KEY CHECK (id BETWEEN 1 AND 100),
    name VARCHAR NOT NULL,
    description VARCHAR NOT NULL
);
CREATE TABLE grammar_patterns (
    id INTEGER PRIMARY KEY CHECK (id BETWEEN 0 AND 831),
    label VARCHAR NOT NULL CHECK (length(label) > 0),
    pinyin VARCHAR,
    explanation VARCHAR NOT NULL CHECK (length(explanation) > 0),
    provenance VARCHAR NOT NULL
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
