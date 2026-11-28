pub(super) const TABLE_NAME: &str = "recognition_evidence";

pub(super) const CREATE_TABLE: &str = r#"
    CREATE TABLE IF NOT EXISTS recognition_evidence (
        attempt_id VARCHAR PRIMARY KEY,
        evidence_json VARCHAR NOT NULL
    )
"#;

pub(super) const TABLE_EXISTS: &str = r#"
    SELECT table_name
    FROM information_schema.tables
    WHERE table_schema = 'main'
      AND table_name = 'recognition_evidence'
"#;

pub(super) const READ_ROWS: &str = r#"
    SELECT attempt_id, evidence_json
    FROM recognition_evidence
    ORDER BY attempt_id
    LIMIT 2000001
"#;

pub(super) const INSERT_EVIDENCE: &str = r#"
    INSERT INTO recognition_evidence (attempt_id, evidence_json)
    VALUES (?, ?)
    ON CONFLICT DO NOTHING
"#;

pub(super) const VERIFY_EVIDENCE: &str = r#"
    SELECT attempt_id, evidence_json
    FROM recognition_evidence
    WHERE attempt_id = ?
"#;
