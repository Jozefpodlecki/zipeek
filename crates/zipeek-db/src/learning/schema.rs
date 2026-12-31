pub const INITIALIZE: &str = concat!(
    r#"
CREATE TABLE IF NOT EXISTS word_set_repository (
    active BOOLEAN PRIMARY KEY CHECK (active)
);

CREATE TABLE IF NOT EXISTS word_sets (
    id VARCHAR PRIMARY KEY,
    name VARCHAR NOT NULL UNIQUE,
    position INTEGER NOT NULL UNIQUE CHECK (position >= 0)
);

CREATE TABLE IF NOT EXISTS word_set_members (
    set_id VARCHAR NOT NULL,
    word_id INTEGER NOT NULL CHECK (word_id > 0),
    PRIMARY KEY (set_id, word_id)
);

CREATE TABLE IF NOT EXISTS learning_retention_state (
    active BOOLEAN PRIMARY KEY CHECK (active),
    last_run_ms BIGINT NOT NULL CHECK (last_run_ms >= 0)
);

CREATE TABLE IF NOT EXISTS learning_events (
    event_id VARCHAR PRIMARY KEY,
    kind VARCHAR NOT NULL,
    started_at_ms BIGINT,
    completed_at_ms BIGINT NOT NULL,
    local_day DATE NOT NULL,
    source VARCHAR NOT NULL,
    context VARCHAR,
    evidence_json VARCHAR NOT NULL,
    summary_json VARCHAR NOT NULL CHECK (length(summary_json) <= 4096),
    practice_session_id VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS learning_attempts (
    attempt_id VARCHAR PRIMARY KEY,
    event_id VARCHAR NOT NULL,
    sequence INTEGER NOT NULL,
    exercise_id VARCHAR NOT NULL,
    occurred_at_ms BIGINT NOT NULL,
    local_day DATE NOT NULL,
    assessed BOOLEAN NOT NULL,
    correct BOOLEAN,
    assisted BOOLEAN NOT NULL,
    result_json VARCHAR NOT NULL,
    time_json VARCHAR NOT NULL,
    UNIQUE (event_id, sequence)
);

CREATE TABLE IF NOT EXISTS learning_observations (
    observation_id VARCHAR PRIMARY KEY,
    attempt_id VARCHAR NOT NULL,
    event_id VARCHAR NOT NULL,
    domain VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    label VARCHAR NOT NULL,
    capability VARCHAR NOT NULL,
    occurred_at_ms BIGINT NOT NULL,
    local_day DATE NOT NULL,
    correct BOOLEAN NOT NULL,
    mistakes INTEGER NOT NULL,
    assisted BOOLEAN NOT NULL,
    recognition_validated BOOLEAN NOT NULL,
    details_json VARCHAR NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_learning_observations_item ON learning_observations(item_id);
CREATE INDEX IF NOT EXISTS idx_learning_observations_event ON learning_observations(event_id);
CREATE INDEX IF NOT EXISTS idx_learning_observations_attempt ON learning_observations(attempt_id);
CREATE INDEX IF NOT EXISTS idx_learning_attempts_event ON learning_attempts(event_id);
CREATE INDEX IF NOT EXISTS idx_learning_events_session ON learning_events(practice_session_id);

CREATE TABLE IF NOT EXISTS learning_games (
    event_id VARCHAR PRIMARY KEY,
    game_type VARCHAR NOT NULL,
    rounds INTEGER NOT NULL,
    correct_rounds INTEGER NOT NULL,
    completed BOOLEAN NOT NULL,
    result_json VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS learning_study_sets (
    event_id VARCHAR PRIMARY KEY,
    set_id VARCHAR NOT NULL,
    title VARCHAR NOT NULL,
    set_kind VARCHAR NOT NULL,
    item_count INTEGER NOT NULL,
    items_json VARCHAR NOT NULL
);

CREATE TABLE IF NOT EXISTS learning_recognition (
    domain VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    stage INTEGER NOT NULL,
    acquired BOOLEAN NOT NULL,
    needs_review BOOLEAN NOT NULL,
    last_qualified_day VARCHAR,
    current_correct INTEGER NOT NULL,
    projection_version INTEGER NOT NULL,
    projected_at_ms BIGINT NOT NULL,
    timezone_offset_minutes INTEGER NOT NULL,
    PRIMARY KEY (domain, item_id)
);

CREATE TABLE IF NOT EXISTS learning_material_progress_state (
    active BOOLEAN PRIMARY KEY CHECK (active),
    revision UINTEGER NOT NULL
);
INSERT INTO learning_material_progress_state VALUES (true, 0)
ON CONFLICT (active) DO NOTHING;

CREATE TABLE IF NOT EXISTS learning_material_progress_dirty (
    domain VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    PRIMARY KEY (domain, item_id)
);

CREATE TABLE IF NOT EXISTS learning_material_progress (
    set_id VARCHAR PRIMARY KEY,
    total_items UINTEGER NOT NULL CHECK (total_items > 0),
    learned_items UINTEGER NOT NULL,
    membership_fingerprint VARCHAR NOT NULL CHECK (length(membership_fingerprint) = 64),
    projection_version UINTEGER NOT NULL,
    projected_at_ms BIGINT NOT NULL,
    CHECK (learned_items <= total_items)
);

CREATE TABLE IF NOT EXISTS learning_analysis_sources (
    domain VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    fingerprint VARCHAR NOT NULL,
    observation_count INTEGER NOT NULL CHECK (observation_count >= 0),
    PRIMARY KEY (domain, item_id)
);

CREATE TABLE IF NOT EXISTS learning_analysis_checkpoints (
    domain VARCHAR NOT NULL,
    item_id VARCHAR NOT NULL,
    fingerprint VARCHAR NOT NULL,
    observation_count INTEGER NOT NULL CHECK (observation_count > 0),
    accepted_attempts INTEGER NOT NULL CHECK (accepted_attempts >= 0),
    supporting_attempts INTEGER NOT NULL CHECK (supporting_attempts >= 0),
    needs_review BOOLEAN NOT NULL,
    projection_version INTEGER NOT NULL,
    CHECK (accepted_attempts + supporting_attempts = observation_count),
    PRIMARY KEY (domain, item_id)
);
"#,
    include_str!("../sentence_bank/schema.sql"),
    "CREATE TABLE IF NOT EXISTS material_acquisitions (set_id VARCHAR PRIMARY KEY CHECK (regexp_full_match(set_id, '[a-z][a-z0-9]*(-[a-z0-9]+)*') AND length(set_id) <= 96));"
);

pub const INSERT_EVENT: &str = r#"
INSERT INTO learning_events (
    event_id,
    kind,
    started_at_ms,
    completed_at_ms,
    local_day,
    source,
    context,
    evidence_json,
    summary_json,
    practice_session_id
)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

pub const INSERT_ATTEMPT: &str = r#"
INSERT INTO learning_attempts (
    attempt_id,
    event_id,
    sequence,
    exercise_id,
    occurred_at_ms,
    local_day,
    assessed,
    correct,
    assisted,
    result_json,
    time_json
)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

pub const INSERT_OBSERVATION: &str = r#"
INSERT INTO learning_observations (
    observation_id,
    attempt_id,
    event_id,
    domain,
    item_id,
    label,
    capability,
    occurred_at_ms,
    local_day,
    correct,
    mistakes,
    assisted,
    recognition_validated,
    details_json
)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
"#;

pub const INSERT_GAME: &str = r#"
INSERT INTO learning_games (
    event_id,
    game_type,
    rounds,
    correct_rounds,
    completed,
    result_json
)
VALUES (?, ?, ?, ?, ?, ?)
"#;

pub const INSERT_SET: &str = r#"
INSERT INTO learning_study_sets (
    event_id,
    set_id,
    title,
    set_kind,
    item_count,
    items_json
)
VALUES (?, ?, ?, ?, ?, ?)
"#;

pub const READ_EVENT: &str = r#"
SELECT evidence_json AS evidence
FROM learning_events
WHERE event_id = ?
"#;

pub const ERASE: &str = r#"
DELETE FROM learning_retention_state;
DELETE FROM learning_material_progress;
DELETE FROM learning_material_progress_dirty;
UPDATE learning_material_progress_state SET revision = revision + 1 WHERE active;
DELETE FROM learning_analysis_checkpoints;
DELETE FROM learning_analysis_sources;
DELETE FROM learning_recognition;
DELETE FROM learning_observations;
DELETE FROM learning_attempts;
DELETE FROM learning_games;
DELETE FROM learning_study_sets;
DELETE FROM learning_events;
"#;

pub const ERASE_PROGRESS: &str = r#"
DELETE FROM learning_material_progress;
DELETE FROM learning_material_progress_dirty;
UPDATE learning_material_progress_state SET revision = revision + 1 WHERE active;
DELETE FROM learning_analysis_checkpoints;
DELETE FROM learning_analysis_sources;
DELETE FROM learning_recognition;
DELETE FROM learning_observations;
DELETE FROM learning_attempts;
DELETE FROM learning_games;
DELETE FROM learning_events WHERE kind <> 'study_set';
"#;

pub const ITEM_RECOGNITION_EVIDENCE: &str = r#"
SELECT
    o.observation_id,
    e.practice_session_id AS event_id,
    a.exercise_id,
    a.time_json,
    o.details_json,
    o.assisted,
    CAST(json_extract(e.evidence_json, '$.recognition_policy') AS VARCHAR) AS policy_json
FROM learning_observations AS o
JOIN learning_attempts AS a
    ON a.attempt_id = o.attempt_id
JOIN learning_events AS e ON e.event_id = o.event_id
WHERE o.domain = ?
  AND o.item_id = ?
  AND o.capability IN ('hanzi_recognition', 'vocabulary_meaning_matching')
ORDER BY o.occurred_at_ms, o.observation_id
LIMIT 100001
"#;

pub const SAVE_RECOGNITION: &str = r#"
INSERT INTO learning_recognition (
    domain,
    item_id,
    stage,
    acquired,
    needs_review,
    last_qualified_day,
    current_correct,
    projection_version,
    projected_at_ms,
    timezone_offset_minutes
)
VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
ON CONFLICT (domain, item_id) DO UPDATE SET
    stage = excluded.stage,
    acquired = excluded.acquired,
    needs_review = excluded.needs_review,
    last_qualified_day = excluded.last_qualified_day,
    current_correct = excluded.current_correct,
    projection_version = excluded.projection_version,
    projected_at_ms = excluded.projected_at_ms,
    timezone_offset_minutes = excluded.timezone_offset_minutes
"#;
