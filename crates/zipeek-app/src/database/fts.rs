use super::{DatabaseError, query::execute_json};
use std::path::{Path, PathBuf};
use zipeek_db::native::{Connection, Parameters};

const FTS_SCHEMA: &str = "SELECT count(*) AS count FROM duckdb_schemas() WHERE database_name = current_database() AND schema_name = 'fts_main_word_search_documents'";

pub fn load(connection: &Connection, resource: Option<&Path>) -> Result<(), DatabaseError> {
    let failure = DatabaseError::ExtensionUnavailable;
    let staged =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("binaries/extensions/fts.duckdb_extension");
    let path = resource
        .filter(|path| path.is_file())
        .map(Path::to_path_buf)
        .or_else(|| (cfg!(debug_assertions) && staged.is_file()).then_some(staged));
    for sql in [
        "SET autoinstall_known_extensions = false",
        "SET autoload_known_extensions = false",
    ] {
        connection
            .execute(sql, Parameters::None)
            .map_err(|error| failure(error.to_string()))?;
    }
    let sql = match path {
        Some(path) => format!("LOAD '{}'", path.to_string_lossy().replace('\'', "''")),
        None => return Err(failure("Packaged FTS extension is missing. Reinstall Zipeek or run cargo make prepare-native-duckdb in development.".into())),
    };
    connection
        .execute(&sql, Parameters::None)
        .map_err(|error| failure(format!("Load signed FTS extension: {error}")))?;
    let rows = execute_json(
        connection,
        "SELECT loaded FROM duckdb_extensions() WHERE extension_name = 'fts'",
        &[],
    )
    .map_err(failure)?;
    if rows.first().and_then(|row| row["loaded"].as_bool()) != Some(true) {
        return Err(failure("DuckDB did not report FTS as loaded".into()));
    }
    Ok(())
}

pub fn validate(connection: &Connection) -> Result<(), DatabaseError> {
    let failure = DatabaseError::SearchUnavailable;
    let rows = execute_json(connection, FTS_SCHEMA, &[]).map_err(failure)?;
    if rows.first().and_then(|row| row["count"].as_u64()) != Some(1) {
        return Err(failure("Dictionary FTS index is missing".into()));
    }
    let rows = execute_json(connection, "SELECT fts_main_word_search_documents.match_bm25(word_id, 'language') AS score FROM (SELECT word_id FROM word_search_documents LIMIT 1) AS probe", &[]).map_err(failure)?;
    if rows.len() != 1 {
        return Err(failure(
            "Dictionary search document probe returned no row".into(),
        ));
    }
    Ok(())
}

#[cfg(debug_assertions)]
pub fn rebuild(connection: &Connection) -> Result<(), String> {
    use zipeek_db::native::DatabaseSession;
    DatabaseSession::new(connection).with_transaction(|transaction| {
        transaction.execute("PRAGMA create_fts_index('word_search_documents', 'word_id', 'english_text', stemmer = 'english', stopwords = 'none', overwrite = 1)").map_err(|error| DatabaseError::Operation(error.to_string()))?;
        validate(connection)?;
        transaction.execute("DELETE FROM lexical_search_updates").map_err(|error| DatabaseError::Operation(error.to_string()))?;
        Ok::<_, DatabaseError>(())
    }).map_err(|error| error.to_string())
}
