CREATE TABLE IF NOT EXISTS lexical_revisions (
    entry_id UINTEGER PRIMARY KEY REFERENCES lexical_entries(id),
    revision UBIGINT NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS refinement_capabilities (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE,
    name VARCHAR NOT NULL
);
CREATE TABLE IF NOT EXISTS refinement_target_types (
    id UTINYINT PRIMARY KEY,
    code VARCHAR NOT NULL UNIQUE
);
CREATE TABLE IF NOT EXISTS refinement_capability_targets (
    capability_id UTINYINT NOT NULL REFERENCES refinement_capabilities(id),
    target_type_id UTINYINT NOT NULL REFERENCES refinement_target_types(id),
    PRIMARY KEY (capability_id, target_type_id)
);
INSERT INTO refinement_capabilities (id, code, name) VALUES
    (1, 'lexical', 'Lexical refinement'),
    (2, 'difficulty', 'Difficulty enrichment'),
    (3, 'visual_representation', 'Visual representation'),
    (4, 'examples', 'Example enrichment')
ON CONFLICT DO NOTHING;
INSERT INTO refinement_target_types (id, code) VALUES
    (1, 'entry'),
    (2, 'sense'),
    (3, 'source_record')
ON CONFLICT DO NOTHING;
INSERT INTO refinement_capability_targets (capability_id, target_type_id) VALUES
    (1, 1), (1, 3), (2, 1), (2, 2), (3, 2), (4, 2)
ON CONFLICT DO NOTHING;
CREATE TABLE IF NOT EXISTS refinement_jobs (
    target VARCHAR PRIMARY KEY,
    capability_id UTINYINT NOT NULL,
    target_type_id UTINYINT NOT NULL,
    entry_id UINTEGER REFERENCES lexical_entries(id),
    sense_id UINTEGER,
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
    error VARCHAR,
    FOREIGN KEY (capability_id, target_type_id)
        REFERENCES refinement_capability_targets(capability_id, target_type_id),
    FOREIGN KEY (entry_id, sense_id) REFERENCES lexical_senses(entry_id, id),
    FOREIGN KEY (snapshot_id, record_id) REFERENCES lexical_raw_records(snapshot_id, record_id),
    CHECK (
        (target_type_id = 1 AND entry_id IS NOT NULL AND entry_id > 0
            AND sense_id IS NULL AND snapshot_id IS NULL AND record_id IS NULL)
        OR (target_type_id = 2 AND entry_id IS NOT NULL AND entry_id > 0
            AND sense_id IS NOT NULL AND sense_id > 0
            AND snapshot_id IS NULL AND record_id IS NULL)
        OR (target_type_id = 3 AND entry_id IS NULL AND sense_id IS NULL
            AND snapshot_id IS NOT NULL AND snapshot_id > 0
            AND record_id IS NOT NULL AND record_id > 0)
    )
);
CREATE INDEX IF NOT EXISTS idx_refinement_queue ON refinement_jobs (capability_id, state, priority, retry_at);
CREATE TABLE IF NOT EXISTS refinement_attempts (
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
    outcome VARCHAR CHECK (outcome IN ('modified', 'unchanged', 'deferred')),
    rationale VARCHAR,
    error VARCHAR,
    PRIMARY KEY (target, attempt)
);
CREATE SEQUENCE IF NOT EXISTS refinement_change_ids START 1;
CREATE TABLE IF NOT EXISTS refinement_changes (
    id UBIGINT PRIMARY KEY DEFAULT nextval('refinement_change_ids'),
    target VARCHAR NOT NULL,
    attempt UINTEGER NOT NULL,
    entry_id UINTEGER NOT NULL,
    previous_revision UBIGINT NOT NULL,
    new_revision UBIGINT NOT NULL,
    previous_values JSON NOT NULL,
    changes JSON NOT NULL,
    summary JSON NOT NULL,
    evidence JSON NOT NULL,
    attribution JSON NOT NULL,
    validation VARCHAR NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp,
    reverted_by UBIGINT
);
CREATE SEQUENCE IF NOT EXISTS refinement_event_ids START 1;
CREATE TABLE IF NOT EXISTS refinement_events (
    id UBIGINT PRIMARY KEY DEFAULT nextval('refinement_event_ids'),
    target VARCHAR NOT NULL,
    attempt UINTEGER NOT NULL,
    stage VARCHAR NOT NULL,
    payload VARCHAR NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT current_timestamp
);
