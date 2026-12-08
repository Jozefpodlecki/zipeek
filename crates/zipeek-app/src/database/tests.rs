mod database_tests {
    use super::super::*;
    use zipeek_db::native::{Environment, Parameters, StorageLocation};
    use zipeek_db::native::learning::NativeLearningRepository;
    use serde_json::Value;
    use std::env::temp_dir;
    use std::fs::remove_file;
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;
    #[test]
    fn parses_actual_dictionary_storage_tags() {
        assert_eq!(
            extract_storage_version("{storage_version=v2.0.0+}"),
            Some("v2.0.0+")
        );
        assert_eq!(
            extract_storage_version("{'storage_version': 'v2.0.0+'}"),
            Some("v2.0.0+")
        );
        assert_eq!(extract_storage_version("{}"), None);
    }

    #[test]
    fn parameters_are_bound_as_data_and_reject_mismatch() {
        let connection = memory_connection().unwrap();
        let value = "a'b; -- ?";
        let rows = execute_json(&connection, "SELECT ? AS value", &[Value::String(value.into())]).unwrap();
        assert_eq!(rows[0]["value"].as_str(), Some(value));
        assert!(execute_json(&connection, "SELECT ?", &[]).is_err());
        assert!(execute_json(&connection, "SELECT 1", &[Value::Null]).is_err());
    }
    #[test]
    fn json_rows_round_trip_through_native_duckdb() {
        let environment = Environment::new().unwrap();
        let database = environment.open(StorageLocation::InMemory).unwrap();
        let connection = database.connect().unwrap();
        let rows = execute_json(
            &connection,
            "SELECT ? AS simplified, 42 AS id, NULL::VARCHAR AS english",
            &[Value::String("学习".into())],
        )
        .unwrap();
        assert_eq!(
            rows,
            vec![serde_json::json!({"simplified":"学习", "id":42, "english":null})]
        );
    }

    #[test]
    fn dictionary_mutations_use_the_original_file_and_read_only_rejects_writes() {
        let path = temp_dir().join(format!(
            "zipeek-dictionary-access-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let dictionary = open_dictionary_connection(&path, true).unwrap();
            dictionary
                .execute("CREATE TABLE access_probe(value INTEGER)", Parameters::None)
                .unwrap();
            dictionary
                .execute("INSERT INTO access_probe VALUES (42)", Parameters::None)
                .unwrap();
            assert!(execute_json(&dictionary, "DELETE FROM access_probe", &[]).is_err());
            dictionary
                .execute("CHECKPOINT", Parameters::None)
                .unwrap();
        }
        {
            let dictionary = open_dictionary_connection(&path, false).unwrap();
            let rows = execute_json(&dictionary, "SELECT value FROM access_probe", &[])
                .unwrap();
            assert_eq!(rows[0]["value"].as_u64(), Some(42));
            assert!(
                dictionary
                    .execute("INSERT INTO access_probe VALUES (43)", Parameters::None)
                    .is_err()
            );
        }
        remove_file(path).unwrap();
    }

    #[test]
    fn updater_checkpoint_flushes_personal_data_without_bypassing_dictionary_query_guards() {
        let path = temp_dir().join(format!(
            "zipeek-updater-checkpoint-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        {
            let personal = open_personal_connection(&path).unwrap();
            personal
                .execute(
                    "CREATE TABLE checkpoint_probe(value VARCHAR)",
                    Parameters::None,
                )
                .unwrap();
            personal
                .execute(
                    "INSERT INTO checkpoint_probe VALUES ('saved')",
                    Parameters::None,
                )
                .unwrap();
            assert!(execute_json(&personal, "CHECKPOINT", &[]).is_err());
            checkpoint_personal(&personal).unwrap();
        }
        {
            let personal = open_personal_connection(&path).unwrap();
            assert_eq!(
                execute_json(&personal, "SELECT value FROM checkpoint_probe", &[]).unwrap(),
                vec![serde_json::json!({"value":"saved"})]
            );
        }
        remove_file(path).unwrap();
    }

    #[test]
    fn dictionary_query_connection_cannot_access_personal_history() {
        let dictionary = memory_connection().expect("dictionary connection");
        let personal = memory_connection().expect("personal connection");
        personal
            .execute(
                "CREATE TABLE practice_sessions (session_id VARCHAR, evidence_json VARCHAR)",
                Parameters::None,
            )
            .expect("personal table");
        personal
            .execute(
                "INSERT INTO practice_sessions VALUES ('private', 'evidence')",
                Parameters::None,
            )
            .expect("private entry");
        assert!(execute_json(&dictionary, "SELECT * FROM practice_sessions", &[],).is_err());
        assert!(
            execute_json(&dictionary, "SELECT * FROM personal.practice_sessions", &[],).is_err()
        );
        let rows = execute_json(&personal, "SELECT session_id FROM practice_sessions", &[])
            .expect("personal query");
        assert_eq!(rows, vec![serde_json::json!({"session_id": "private"})]);
    }

    #[test]
    fn personal_history_database_survives_close_and_reopen() {
        let filename = format!(
            "zipeek-native-test-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .expect("system time")
                .as_nanos(),
        );
        let path = temp_dir().join(filename);
        {
            let personal = open_personal_connection(&path).expect("create personal database");
            personal
                .execute(
                    "INSERT INTO personal.practice_sessions VALUES ('test-session', 'persisted')",
                    Parameters::None,
                )
                .expect("store test session");
        }
        {
            let personal = open_personal_connection(&path).expect("reopen personal database");
            let rows = execute_json(
                &personal,
                "SELECT evidence_json FROM personal.practice_sessions WHERE session_id = 'test-session'",
                &[],
            ).expect("read persisted session");
            assert_eq!(
                rows,
                vec![serde_json::json!({"evidence_json": "persisted"})]
            );
        }
        remove_file(path).expect("remove temporary personal database");
    }

    #[test]
    fn learning_snapshot_and_selective_reset_keep_study_collections() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = temp_dir().join(format!("zipeek-learning-{}-{stamp}.duckdb", id()));
        let snapshot = path.with_extension("snapshot.duckdb");
        {
            let connection = open_personal_connection(&path).unwrap();
            for sql in [
                "INSERT INTO learning_events VALUES ('collection', 'study_set', NULL, 1, DATE '2026-01-01', 'test', NULL, '{}', '{}')",
                "INSERT INTO learning_study_sets VALUES ('collection', 'set-1', 'Test', 'hanzi', 1, '[]')",
                "INSERT INTO learning_events VALUES ('activity', 'practice', NULL, 2, DATE '2026-01-01', 'test', NULL, '{}', '{}')",
            ] {
                connection.execute(sql, Parameters::None).unwrap();
            }
            std::fs::write(
                &snapshot,
                export_learning_snapshot(&connection, &path).unwrap(),
            )
            .unwrap();
            NativeLearningRepository::new(&connection)
                .erase_progress()
                .unwrap();
            assert_eq!(
                execute_json(&connection, "SELECT event_id FROM learning_events", &[]).unwrap(),
                vec![serde_json::json!({"event_id": "collection"})]
            );
            assert_eq!(
                execute_json(&connection, "SELECT set_id FROM learning_study_sets", &[]).unwrap(),
                vec![serde_json::json!({"set_id": "set-1"})]
            );
        }
        {
            let backup = open_personal_connection(&snapshot).unwrap();
            assert_eq!(
                execute_json(
                    &backup,
                    "SELECT event_id FROM learning_events ORDER BY event_id",
                    &[]
                )
                .unwrap(),
                vec![
                    serde_json::json!({"event_id": "activity"}),
                    serde_json::json!({"event_id": "collection"})
                ]
            );
        }
        remove_file(path).unwrap();
        remove_file(snapshot).unwrap();
    }

    #[test]
    fn rejects_non_select_sql() {
        assert!(read_only_query("DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT 1; DROP TABLE lexical_entries").is_err());
        assert!(read_only_query("SELECT * FROM read_csv('/secret')").is_err());
        assert!(read_only_query("SELECT * FROM lexical_entries LIMIT 10").is_ok());
        assert!(read_only_query("SELECT '; ' AS separator").is_ok());
        assert!(read_only_query("SELECT 'it''s; safe' AS value").is_ok());
        assert!(read_only_query("SELECT '; ' AS separator; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT 1 -- '; ' \n; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query("SELECT $$';'$$; DELETE FROM lexical_entries").is_err());
        assert!(read_only_query(r"SELECT E'escaped\';' AS value").is_err());
        assert!(read_only_query("SELECT 'unterminated;").is_err());
        assert!(read_only_query("SELECT ';' FROM read_csv('/secret')").is_err());
    }

    #[test]
    fn lexical_gloss_separator_survives_native_json_query() {
        let connection = memory_connection().unwrap();
        let rows = execute_json(
            &connection,
            "SELECT string_agg(gloss, '; ' ORDER BY ordinal) AS definition FROM (VALUES (1, 'first'), (2, 'second')) AS g(ordinal, gloss)",
            &[],
        ).unwrap();
        assert_eq!(
            rows,
            vec![serde_json::json!({"definition": "first; second"})]
        );
    }
}

mod ipc_error_tests {
    use super::super::DatabaseError;

    #[test]
    fn database_errors_serialize_as_structured_rejections() {
        assert_eq!(
            serde_json::to_value(DatabaseError::WorkerUnavailable).expect("serialize"),
            serde_json::json!({"kind": "worker_unavailable"}),
        );
        assert_eq!(
            serde_json::to_value(DatabaseError::Operation("invalid query".into()))
                .expect("serialize"),
            serde_json::json!({"kind": "operation", "details": "invalid query"}),
        );
    }
}
