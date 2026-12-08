CREATE TABLE IF NOT EXISTS lexical_revisions (
    entry_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id),
    revision UBIGINT NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS lexical_refinement_jobs (
    target VARCHAR PRIMARY KEY,
    entry_id UINTEGER REFERENCES lexical_entries(id),
    snapshot_id UINTEGER,
    record_id UINTEGER,
    state VARCHAR NOT NULL,
    priority INTEGER NOT NULL DEFAULT 0,
    attempts UINTEGER NOT NULL DEFAULT 0,
    retry_limit UINTEGER NOT NULL DEFAULT 3,
    revision UBIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    updated_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    started_at TIMESTAMP,
    finished_at TIMESTAMP,
    retry_at TIMESTAMP,
    error VARCHAR
);
CREATE INDEX IF NOT EXISTS idx_refinement_queue ON lexical_refinement_jobs (state, priority, retry_at);
CREATE TABLE IF NOT EXISTS lexical_refinement_attempts (
    target VARCHAR NOT NULL,
    attempt UINTEGER NOT NULL,
    state VARCHAR NOT NULL,
    started_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    finished_at TIMESTAMP,
    latency_ms UBIGINT,
    provider VARCHAR,
    model VARCHAR,
    reasoning VARCHAR,
    contract VARCHAR,
    error VARCHAR,
    PRIMARY KEY (target, attempt)
);
CREATE SEQUENCE IF NOT EXISTS lexical_change_ids START 1;
CREATE TABLE IF NOT EXISTS lexical_refinement_changes (
    id UBIGINT PRIMARY KEY DEFAULT nextval('lexical_change_ids'),
    target VARCHAR NOT NULL,
    attempt UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    previous_revision UBIGINT NOT NULL,
    new_revision UBIGINT NOT NULL,
    previous_values JSON NOT NULL,
    changes JSON NOT NULL,
    evidence JSON NOT NULL,
    attribution JSON NOT NULL,
    validation VARCHAR NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    reverted_by UBIGINT
);
CREATE SEQUENCE IF NOT EXISTS lexical_event_ids START 1;
CREATE TABLE IF NOT EXISTS lexical_refinement_events (
    id UBIGINT PRIMARY KEY DEFAULT nextval('lexical_event_ids'),
    target VARCHAR NOT NULL,
    attempt UINTEGER NOT NULL,
    stage VARCHAR NOT NULL,
    payload VARCHAR NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);
