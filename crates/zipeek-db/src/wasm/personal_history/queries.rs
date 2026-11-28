pub(super) const HISTORY_TABLE_EXISTS: &str = r#"
    SELECT table_name
    FROM information_schema.tables
    WHERE table_schema = 'main'
      AND table_name = 'practice_sessions'
"#;

pub(super) const READ_HISTORY_ROWS: &str = r#"
    SELECT session_id, evidence_json AS evidence
    FROM practice_sessions
    LIMIT 100001
"#;

pub(super) const COUNT_HISTORY_ROWS: &str = r#"
    SELECT CAST(COUNT(*) AS VARCHAR) AS session_count
    FROM practice_sessions
"#;

pub(super) const CREATE_PRACTICE_SESSIONS: &str = r#"
    CREATE TABLE IF NOT EXISTS practice_sessions (
        session_id VARCHAR PRIMARY KEY,
        evidence_json VARCHAR NOT NULL
    )
"#;

pub(super) const INSERT_PRACTICE_SESSION: &str = r#"
    INSERT INTO practice_sessions (session_id, evidence_json)
    VALUES (?, ?)
    ON CONFLICT DO NOTHING
"#;

pub(super) const VERIFY_PRACTICE_SESSION: &str = r#"
    SELECT evidence_json AS evidence
    FROM practice_sessions
    WHERE session_id = ?
"#;

pub(super) const CHECKPOINT_DATABASE: &str = "CHECKPOINT";
pub(super) const DROP_PRACTICE_SESSIONS: &str = "DROP TABLE IF EXISTS practice_sessions";
pub(super) const DROP_RECOGNITION_EVIDENCE: &str = "DROP TABLE IF EXISTS recognition_evidence";
pub(super) const DROP_PERSISTENCE_SIMULATOR: &str = "DROP TABLE IF EXISTS persistence_simulator";
