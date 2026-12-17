CREATE SEQUENCE IF NOT EXISTS sentence_ids START 1;
CREATE SEQUENCE IF NOT EXISTS sentence_set_ids START 1;

CREATE TABLE IF NOT EXISTS sentences (
    id BIGINT PRIMARY KEY CHECK (id > 0),
    revision UBIGINT NOT NULL CHECK (revision > 0),
    language_code VARCHAR NOT NULL CHECK (regexp_full_match(language_code, '[a-z]{3}')),
    intended_meaning VARCHAR,
    origin VARCHAR NOT NULL CHECK (origin IN ('manual', 'generated', 'translation')),
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    updated_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);

CREATE TABLE IF NOT EXISTS sentence_forms (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    language_code VARCHAR NOT NULL CHECK (regexp_full_match(language_code, '[a-z]{3}')),
    orthography_code VARCHAR NOT NULL CHECK (length(trim(orthography_code)) > 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    normalized_text VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, position),
    UNIQUE (language_code, orthography_code, normalized_text)
);

CREATE TABLE IF NOT EXISTS sentence_sets (
    id BIGINT PRIMARY KEY CHECK (id > 0),
    revision UBIGINT NOT NULL CHECK (revision > 0),
    name VARCHAR NOT NULL UNIQUE CHECK (length(name) BETWEEN 1 AND 64),
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    updated_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);

CREATE TABLE IF NOT EXISTS sentence_set_members (
    set_id BIGINT NOT NULL CHECK (set_id > 0),
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    PRIMARY KEY (set_id, sentence_id),
    UNIQUE (set_id, position)
);

CREATE TABLE IF NOT EXISTS sentence_analyses (
    sentence_id BIGINT PRIMARY KEY CHECK (sentence_id > 0),
    sentence_revision UBIGINT NOT NULL CHECK (sentence_revision > 0),
    acceptability VARCHAR CHECK (acceptability IN ('natural', 'acceptable')),
    explanation VARCHAR NOT NULL,
    explanation_language_code VARCHAR NOT NULL,
    methodology VARCHAR,
    provider VARCHAR,
    model VARCHAR,
    rationale VARCHAR NOT NULL,
    CHECK ((provider IS NULL) = (model IS NULL))
);

CREATE TABLE IF NOT EXISTS sentence_pronunciations (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    form_position INTEGER NOT NULL CHECK (form_position >= 0),
    notation_code VARCHAR NOT NULL,
    variety_code VARCHAR,
    transcription VARCHAR NOT NULL CHECK (length(trim(transcription)) > 0),
    PRIMARY KEY (sentence_id, position)
);

CREATE TABLE IF NOT EXISTS sentence_translations (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    language_code VARCHAR NOT NULL,
    kind VARCHAR NOT NULL CHECK (kind IN ('natural', 'literal', 'intended')),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    PRIMARY KEY (sentence_id, position)
);

CREATE TABLE IF NOT EXISTS sentence_proficiency (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    framework_code VARCHAR NOT NULL,
    level_code VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, position),
    UNIQUE (sentence_id, framework_code)
);

CREATE TABLE IF NOT EXISTS sentence_vocabulary (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    form_position INTEGER NOT NULL CHECK (form_position >= 0),
    start_offset UINTEGER NOT NULL,
    end_offset UINTEGER NOT NULL CHECK (end_offset > start_offset),
    surface_text VARCHAR NOT NULL,
    transcription VARCHAR,
    notation_code VARCHAR,
    variety_code VARCHAR,
    meaning VARCHAR,
    meaning_language_code VARCHAR,
    lexical_entry_id UINTEGER,
    sense_id UINTEGER,
    dictionary_sha256 VARCHAR,
    PRIMARY KEY (sentence_id, position),
    UNIQUE (sentence_id, form_position, start_offset, end_offset),
    CHECK ((transcription IS NULL) = (notation_code IS NULL)),
    CHECK (variety_code IS NULL OR transcription IS NOT NULL),
    CHECK ((meaning IS NULL) = (meaning_language_code IS NULL)),
    CHECK ((lexical_entry_id IS NULL) = (dictionary_sha256 IS NULL)),
    CHECK (sense_id IS NULL OR lexical_entry_id IS NOT NULL)
);

CREATE TABLE IF NOT EXISTS sentence_grammar (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    position INTEGER NOT NULL CHECK (position >= 0),
    form_position INTEGER NOT NULL CHECK (form_position >= 0),
    start_offset UINTEGER NOT NULL,
    end_offset UINTEGER NOT NULL CHECK (end_offset > start_offset),
    pattern VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL,
    explanation_language_code VARCHAR NOT NULL,
    example_fragment VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, position)
);

CREATE TABLE IF NOT EXISTS sentence_annotations (
    sentence_id BIGINT NOT NULL CHECK (sentence_id > 0),
    kind VARCHAR NOT NULL CHECK (kind IN ('alternative', 'feature', 'nuance', 'note')),
    position INTEGER NOT NULL CHECK (position >= 0),
    text VARCHAR NOT NULL CHECK (length(trim(text)) > 0),
    PRIMARY KEY (sentence_id, kind, position)
);
