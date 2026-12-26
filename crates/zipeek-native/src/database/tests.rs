mod database_tests {
    use std::fs;
    use zipeek_db::dictionary::search_sql;
    use zipeek_db::resource_settings::DatabaseResourceSettings;

    use super::super::{connections::open_dictionary_connection, fts};
    use std::path::PathBuf;

    use super::super::*;
    use serde_json::Value;
    use std::env::temp_dir;
    use std::fs::remove_file;
    use std::process::id;
    use std::time::SystemTime;
    use std::time::UNIX_EPOCH;
    use zipeek_db::native::learning::NativeLearningRepository;
    use zipeek_db::native::*;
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
        let connection = memory_connection(None).unwrap();
        let value = "a'b; -- ?";
        let rows = execute_json(
            &connection,
            "SELECT ? AS value",
            &[Value::String(value.into())],
        )
        .unwrap();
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
            let dictionary =
                attach_dictionary(memory_connection(None).unwrap(), &path, true).unwrap();
            dictionary
                .execute("CREATE TABLE access_probe(value INTEGER)", Parameters::None)
                .unwrap();
            dictionary
                .execute("INSERT INTO access_probe VALUES (42)", Parameters::None)
                .unwrap();
            assert!(execute_json(&dictionary, "DELETE FROM access_probe", &[]).is_err());
            dictionary.execute("CHECKPOINT", Parameters::None).unwrap();
        }
        {
            let dictionary =
                attach_dictionary(memory_connection(None).unwrap(), &path, false).unwrap();
            let rows = execute_json(&dictionary, "SELECT value FROM access_probe", &[]).unwrap();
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
            let personal = open_personal_connection(
                &path,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .unwrap();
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
            let personal = open_personal_connection(
                &path,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .unwrap();
            assert_eq!(
                execute_json(&personal, "SELECT value FROM checkpoint_probe", &[]).unwrap(),
                vec![serde_json::json!({"value":"saved"})]
            );
        }
        remove_file(path).unwrap();
    }

    #[test]
    fn dictionary_query_connection_cannot_access_personal_history() {
        let dictionary = memory_connection(None).expect("dictionary connection");
        let personal = memory_connection(None).expect("personal connection");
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
            let personal = open_personal_connection(
                &path,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .expect("create personal database");
            personal
                .execute(
                    "INSERT INTO personal.practice_sessions VALUES ('test-session', 'persisted')",
                    Parameters::None,
                )
                .expect("store test session");
        }
        {
            let personal = open_personal_connection(
                &path,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .expect("reopen personal database");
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
            let connection = open_personal_connection(
                &path,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .unwrap();
            for sql in [
                "INSERT INTO learning_events VALUES ('collection', 'study_set', NULL, 1, DATE '2026-01-01', 'test', NULL, '{}', '{}', 'collection')",
                "INSERT INTO learning_study_sets VALUES ('collection', 'set-1', 'Test', 'hanzi', 1, '[]')",
                "INSERT INTO learning_events VALUES ('activity', 'practice', NULL, 2, DATE '2026-01-01', 'test', NULL, '{}', '{}', 'activity')",
            ] {
                connection.execute(sql, Parameters::None).unwrap();
            }
            fs::write(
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
            let backup = open_personal_connection(
                &snapshot,
                None,
                DatabaseResourceSettings::defaults(false).personal,
            )
            .unwrap();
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
    #[ignore = "requires the pinned signed FTS resource; run cargo make prepare-native-duckdb first"]
    fn packaged_fts_works_after_dictionary_reopen_with_external_access_disabled() {
        let extension = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../zipeek-app")
            .join("binaries/extensions/fts.duckdb_extension");
        assert!(
            extension.is_file(),
            "Prepare the native FTS resource before this test"
        );
        let path = temp_dir().join(format!(
            "zipeek-fts-{}-{}.duckdb",
            id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        {
            let (dictionary, _) = open_dictionary_connection(
                &path,
                true,
                &crate::database::FtsProvider::SignedExtension {
                    resource: Some(extension.clone()),
                    development_fallback: None,
                },
                None,
                DatabaseResourceSettings::defaults(false),
            )
            .unwrap();
            for sql in [
                "CREATE TABLE word_search_documents (word_id INTEGER PRIMARY KEY, english_text VARCHAR NOT NULL)",
                "CREATE TABLE lexical_search_updates (word_id INTEGER PRIMARY KEY)",
                "CREATE TABLE lexical_entries (id INTEGER PRIMARY KEY)",
                "CREATE TABLE word_search_keys (word_id INTEGER, form_order INTEGER, simplified VARCHAR, traditional VARCHAR, pinyin_plain VARCHAR, pinyin_numeric VARCHAR, pinyin_sequence VARCHAR)",
                "CREATE TABLE lexical_senses (id INTEGER PRIMARY KEY, entry_id INTEGER)",
                "CREATE TABLE lexical_glosses (sense_id INTEGER, gloss VARCHAR)",
                "CREATE TABLE word_english_glosses (word_id INTEGER, normalized_gloss VARCHAR)",
                "INSERT INTO lexical_entries VALUES (1), (2), (3), (4)",
                "INSERT INTO word_search_documents VALUES (1, 'language learning'), (2, 'blood pressure'), (3, 'unrelated'), (4, 'different')",
                "INSERT INTO word_search_keys VALUES (1, 0, '语言', '語言', 'yuyan', 'yu3yan2', 'yu3 yan2'), (2, 0, 'language', 'language', 'other', 'other', 'other'), (3, 0, '其他', '其他', 'language', 'language', 'language'), (3, 1, '另一', '另一', 'language', 'language', 'language')",
                "INSERT INTO lexical_senses VALUES (1, 1), (4, 4)",
                "INSERT INTO lexical_glosses VALUES (1, 'language'), (4, 'language'), (4, 'language skills')",
                "INSERT INTO word_english_glosses VALUES (1, 'language'), (4, 'language'), (4, 'language skills')",
                "PRAGMA create_fts_index('word_search_documents', 'word_id', 'english_text', stemmer = 'english', stopwords = 'none')",
                "CHECKPOINT",
            ] {
                dictionary.execute(sql, Parameters::None).unwrap();
            }
        }
        {
            let (dictionary, extension_info) = open_dictionary_connection(
                &path,
                false,
                &crate::database::FtsProvider::SignedExtension {
                    resource: Some(extension.clone()),
                    development_fallback: None,
                },
                None,
                DatabaseResourceSettings::defaults(false),
            )
            .unwrap();
            assert_eq!(
                extension_info.path,
                extension.to_string_lossy().into_owned()
            );
            let statistics = execute_json(&dictionary, "SELECT database_name FROM pragma_database_size() WHERE database_name = current_database()", &[]).unwrap();
            assert_eq!(
                statistics,
                vec![serde_json::json!({"database_name": "dictionary"})]
            );
            fts::validate(&dictionary).unwrap();
            let rows = execute_json(&dictionary, "SELECT fts_main_word_search_documents.match_bm25(1, 'language') IS NOT NULL AS matched", &[]).unwrap();
            assert_eq!(rows[0]["matched"].as_bool(), Some(true));
            let term = Value::String("language".to_owned());
            let parameters = [term.clone(), term.clone()];
            let direct =
                execute_json(&dictionary, search_sql::ENGLISH_RELEVANCE, &parameters).unwrap();
            assert_eq!(direct.len(), 1);
            assert_eq!(direct[0]["id"].as_u64(), Some(1));
            assert!(direct[0]["score"].as_f64().is_some());
            let full_text = execute_json(
                &dictionary,
                &search_sql::english_full_text(),
                &[term.clone(), term.clone(), Value::from(60)],
            )
            .unwrap();
            assert_eq!(full_text, vec![serde_json::json!({"id": 1})]);
            for (include_glosses, include_written_forms, expected) in [
                (false, false, vec![1]),
                (true, false, vec![1, 4]),
                (true, true, vec![1, 2, 3, 4]),
            ] {
                let mut parameters = vec![term.clone(), term.clone()];
                if include_glosses {
                    parameters.push(term.clone());
                }
                if include_written_forms {
                    parameters.extend([
                        term.clone(),
                        term.clone(),
                        Value::from(""),
                        Value::from(""),
                    ]);
                }
                let join = search_sql::candidate_join(include_glosses, include_written_forms);
                let statement = format!(
                    "SELECT w.id, relevance.score FROM lexical_entries AS w {join} ORDER BY w.id"
                );
                let rows = execute_json(&dictionary, &statement, &parameters).unwrap();
                let ids: Vec<_> = rows.iter().map(|row| row["id"].as_u64().unwrap()).collect();
                assert_eq!(ids, expected);
                assert_eq!(rows[0]["score"], direct[0]["score"]);
                assert!(rows.iter().skip(1).all(|row| row["score"].is_null()));
            }
            let settings = execute_json(&dictionary, "SELECT current_setting('enable_external_access') AS external_access, current_setting('autoinstall_known_extensions') AS autoinstall, current_setting('autoload_known_extensions') AS autoload", &[]).unwrap();
            for key in ["external_access", "autoinstall", "autoload"] {
                assert_eq!(settings[0][key].as_bool(), Some(false));
            }
            let locked = execute_json(
                &dictionary,
                "SELECT current_setting('lock_configuration') AS locked",
                &[],
            )
            .unwrap();
            assert_eq!(locked[0]["locked"].as_bool(), Some(true));
            let dirty = execute_json(
                &dictionary,
                "SELECT count(*) AS dirty FROM lexical_search_updates",
                &[],
            )
            .unwrap();
            assert_eq!(dirty[0]["dirty"].as_u64(), Some(0));
            assert!(
                dictionary
                    .execute("SET enable_external_access = true", Parameters::None)
                    .is_err()
            );
        }
        #[cfg(all(feature = "refinement", debug_assertions))]
        {
            let (dictionary, _) = open_dictionary_connection(
                &path,
                true,
                &crate::database::FtsProvider::SignedExtension {
                    resource: Some(extension.clone()),
                    development_fallback: None,
                },
                None,
                DatabaseResourceSettings::defaults(false),
            )
            .unwrap();
            dictionary.execute("UPDATE word_search_documents SET english_text = 'mandarin vocabulary' WHERE word_id = 1", Parameters::None).unwrap();
            dictionary
                .execute(
                    "INSERT INTO lexical_search_updates VALUES (1)",
                    Parameters::None,
                )
                .unwrap();
            let old_term = Value::String("language".to_owned());
            assert!(
                execute_json(
                    &dictionary,
                    search_sql::ENGLISH_RELEVANCE,
                    &[old_term.clone(), old_term]
                )
                .unwrap()
                .is_empty()
            );
            let new_term = Value::String("mandarin".to_owned());
            let dirty_matches = execute_json(
                &dictionary,
                search_sql::ENGLISH_RELEVANCE,
                &[new_term.clone(), new_term],
            )
            .unwrap();
            assert_eq!(dirty_matches.len(), 1);
            assert_eq!(dirty_matches[0]["id"].as_u64(), Some(1));
            assert_eq!(dirty_matches[0]["score"].as_f64(), Some(1.0));
            fts::rebuild(&dictionary).unwrap();
            let rows = execute_json(&dictionary, "SELECT fts_main_word_search_documents.match_bm25(1, 'mandarin') IS NOT NULL AS matched, (SELECT count(*) FROM lexical_search_updates) AS dirty", &[]).unwrap();
            assert_eq!(rows[0]["matched"].as_bool(), Some(true));
            assert_eq!(rows[0]["dirty"].as_u64(), Some(0));
        }
        remove_file(path).unwrap();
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
        let connection = memory_connection(None).unwrap();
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
            serde_json::to_value(DatabaseError::ExtensionUnavailable(
                "missing signed FTS".into()
            ))
            .unwrap(),
            serde_json::json!({"kind":"extension_unavailable","details":"missing signed FTS"}),
        );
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
