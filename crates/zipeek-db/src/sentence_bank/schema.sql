CREATE TABLE IF NOT EXISTS sentences (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[0-9a-f]{32}')),
    revision UBIGINT NOT NULL CHECK (revision > 0),
    hanzi VARCHAR NOT NULL CHECK (length(hanzi) BETWEEN 1 AND 500),
    normalized_hanzi VARCHAR NOT NULL UNIQUE,
    intended_meaning VARCHAR,
    origin VARCHAR NOT NULL CHECK (origin IN ('manual', 'generated', 'translation')),
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    updated_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);

CREATE TABLE IF NOT EXISTS sentence_sets (
    id VARCHAR PRIMARY KEY CHECK (regexp_full_match(id, '[0-9a-f]{32}')),
    revision UBIGINT NOT NULL CHECK (revision > 0),
    name VARCHAR NOT NULL UNIQUE CHECK (length(name) BETWEEN 1 AND 64),
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    updated_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);

CREATE TABLE IF NOT EXISTS sentence_set_members (
    set_id VARCHAR NOT NULL,
    sentence_id VARCHAR NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    PRIMARY KEY (set_id, sentence_id),
    UNIQUE (set_id, position)
);

CREATE TABLE IF NOT EXISTS sentence_analyses (
    sentence_id VARCHAR PRIMARY KEY,
    sentence_revision UBIGINT NOT NULL CHECK (sentence_revision > 0),
    schema_version INTEGER NOT NULL CHECK (schema_version = 1),
    acceptability VARCHAR NOT NULL CHECK (acceptability IN ('natural', 'acceptable')),
    explanation VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    translation VARCHAR NOT NULL,
    difficulty VARCHAR NOT NULL CHECK (difficulty IN ('beginner', 'elementary', 'intermediate', 'advanced')),
    estimated_hsk INTEGER CHECK (estimated_hsk BETWEEN 1 AND 9),
    rationale VARCHAR NOT NULL,
    alternatives_json VARCHAR NOT NULL,
    features_json VARCHAR NOT NULL,
    nuance_json VARCHAR NOT NULL,
    notes_json VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS sentence_vocabulary (
    sentence_id VARCHAR NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    hanzi VARCHAR NOT NULL,
    pinyin VARCHAR NOT NULL,
    meaning VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, position),
    UNIQUE (sentence_id, hanzi)
);

CREATE TABLE IF NOT EXISTS sentence_grammar (
    sentence_id VARCHAR NOT NULL,
    position INTEGER NOT NULL CHECK (position >= 0),
    pattern VARCHAR NOT NULL,
    explanation VARCHAR NOT NULL,
    example_fragment VARCHAR NOT NULL,
    PRIMARY KEY (sentence_id, position)
);
