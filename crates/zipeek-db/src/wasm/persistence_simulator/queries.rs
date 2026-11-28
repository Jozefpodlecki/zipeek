pub(super) const CREATE_TABLE: &str = r#"
    CREATE TABLE IF NOT EXISTS persistence_simulator (
        run_id VARCHAR PRIMARY KEY,
        revision INTEGER NOT NULL,
        payload VARCHAR NOT NULL,
        updated_at TIMESTAMP DEFAULT current_timestamp
    )
"#;

pub(super) const UPSERT_CHECKPOINT: &str = r#"
    INSERT INTO persistence_simulator (run_id, revision, payload, updated_at)
    VALUES (?, ?, ?, current_timestamp)
    ON CONFLICT (run_id) DO UPDATE
    SET revision = excluded.revision,
        payload = excluded.payload,
        updated_at = current_timestamp
    WHERE persistence_simulator.revision = excluded.revision - 1
"#;

pub(super) const READ_CHECKPOINT: &str = r#"
    SELECT run_id, revision, payload
    FROM persistence_simulator
    WHERE run_id = ?
"#;

pub(super) const TABLE_EXISTS: &str = r#"
    SELECT table_name
    FROM information_schema.tables
    WHERE table_schema = 'main'
      AND table_name = 'persistence_simulator'
"#;

pub(super) const READ_LATEST: &str = r#"
    SELECT run_id, revision, payload
    FROM persistence_simulator
    ORDER BY updated_at DESC, run_id DESC
    LIMIT 1
"#;
