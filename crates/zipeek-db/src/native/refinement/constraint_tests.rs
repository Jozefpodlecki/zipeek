use crate::native::*;

#[test]
fn identity_check_causes_unrelated_mutable_header_update_to_rewrite_referenced_key() {
    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    for sql in [
        "CREATE TABLE checked_parent (id VARCHAR PRIMARY KEY, entry INTEGER, current BOOLEAN, review VARCHAR, CHECK (id = CAST(entry AS VARCHAR)))",
        "CREATE TABLE checked_child (id VARCHAR REFERENCES checked_parent(id))",
        "INSERT INTO checked_parent VALUES ('1', 1, true, 'pending')",
        "INSERT INTO checked_child VALUES ('1')",
    ] {
        connection.execute(sql, Parameters::None).unwrap();
    }
    for sql in ["UPDATE checked_parent SET current=false", "UPDATE checked_parent SET review='reviewed'"] {
        assert!(connection.execute(sql, Parameters::None).unwrap_err().to_string().contains("foreign key"));
    }
}

#[test]
fn mutable_outcome_leaf_preserves_identity_foreign_keys_and_atomicity() {
    let database = GeneratorDatabase::open().unwrap();
    let connection = database.connection();
    for sql in [
        "CREATE TABLE kinds (id INTEGER PRIMARY KEY)",
        "INSERT INTO kinds VALUES (1), (2)",
        "CREATE TABLE identities (id INTEGER PRIMARY KEY)",
        "INSERT INTO identities VALUES (1)",
        "CREATE TABLE results (id INTEGER PRIMARY KEY REFERENCES identities(id), kind INTEGER REFERENCES kinds(id))",
        "INSERT INTO results VALUES (1, 1)",
        "CREATE TABLE links (id INTEGER REFERENCES identities(id))",
        "INSERT INTO links VALUES (1)",
        "BEGIN TRANSACTION",
        "DELETE FROM links WHERE id = 1",
        "UPDATE results SET kind = 2 WHERE id = 1",
        "COMMIT",
    ] {
        connection.execute(sql, Parameters::None).unwrap();
    }
    let session = DatabaseSession::new(connection);
    let rows: Vec<serde_json::Value> = session.read_rows("SELECT kind, (SELECT count(*) FROM identities) AS identities FROM results", QueryParameters::EMPTY, None).unwrap();
    assert_eq!(rows[0]["kind"], 2);
    assert_eq!(rows[0]["identities"], 1);
    assert!(connection.execute("INSERT INTO links VALUES (99)", Parameters::None).is_err());
}

#[test]
fn indexed_foreign_key_update_rewrites_parent_and_does_not_observe_child_deletion() {
    for composite in [false, true] {
        let database = GeneratorDatabase::open().unwrap();
        let connection = database.connection();
        let key = if composite { "id, version" } else { "id" };
        for sql in [
            "CREATE TABLE kinds (id INTEGER PRIMARY KEY)".to_owned(),
            "INSERT INTO kinds VALUES (1), (2)".to_owned(),
            format!("CREATE TABLE parent (id INTEGER, version INTEGER, kind INTEGER REFERENCES kinds(id), current BOOLEAN, note VARCHAR, PRIMARY KEY ({key}))"),
            format!("CREATE TABLE child (id INTEGER, version INTEGER, FOREIGN KEY ({key}) REFERENCES parent ({key}))"),
            "INSERT INTO parent VALUES (1, 1, 1, true, 'original')".to_owned(),
            "INSERT INTO child VALUES (1, 1)".to_owned(),
        ] {
            connection.execute(&sql, Parameters::None).unwrap();
        }
        connection.execute("UPDATE parent SET current = false, note = 'changed' WHERE id = 1", Parameters::None).unwrap();
        connection.execute("BEGIN TRANSACTION", Parameters::None).unwrap();
        connection.execute("DELETE FROM child", Parameters::None).unwrap();
        let error = connection.execute("UPDATE parent SET kind = 2 WHERE id = 1", Parameters::None).unwrap_err();
        assert!(error.to_string().contains("foreign key"));
        connection.execute("ROLLBACK", Parameters::None).unwrap();
        let session = DatabaseSession::new(connection);
        let rows: Vec<serde_json::Value> = session.read_rows("SELECT kind, (SELECT count(*) FROM child) AS children FROM parent", QueryParameters::EMPTY, None).unwrap();
        assert_eq!(rows[0]["kind"], 1);
        assert_eq!(rows[0]["children"], 1);
        // The same mutation is valid once no committed child refers to the parent.
        connection.execute("DELETE FROM child", Parameters::None).unwrap();
        connection.execute("UPDATE parent SET kind = 2 WHERE id = 1", Parameters::None).unwrap();
    }
}
