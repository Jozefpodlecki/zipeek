use super::{DatabaseError, FtsProvider, query::execute_json};
use serde::Deserialize;
use zipeek_db::contracts::NativeFtsExtension;
#[cfg(all(feature = "refinement", debug_assertions))]
use zipeek_db::native::DatabaseSession;
use zipeek_db::native::*;

const FTS_SCHEMA: &str = "SELECT count(*) AS count FROM duckdb_schemas() WHERE database_name = current_database() AND schema_name = 'fts_main_word_search_documents'";

pub fn load(
    connection: &Connection,
    provider: &FtsProvider,
) -> Result<NativeFtsExtension, DatabaseError> {
    #[derive(Deserialize)]
    struct LoadedExtension {
        loaded: bool,
        extension_version: Option<String>,
    }
    let failure = DatabaseError::ExtensionUnavailable;
    for sql in [
        "SET autoinstall_known_extensions = false",
        "SET autoload_known_extensions = false",
    ] {
        connection
            .execute(sql, Parameters::None)
            .map_err(|error| failure(error.to_string()))?;
    }
    let (sql, location) = match provider {
        FtsProvider::BuiltIn => ("LOAD fts".to_owned(), "built-in:fts".to_owned()),
        FtsProvider::SignedExtension {
            resource,
            development_fallback,
        } => {
            let path = resource.as_ref().filter(|path| path.is_file())
                .or_else(|| development_fallback.as_ref().filter(|path| path.is_file()))
                .ok_or_else(|| failure("Packaged FTS extension is missing. Reinstall Zipeek or run cargo make prepare-native-duckdb in development.".into()))?;
            let location = path.to_string_lossy().into_owned();
            (format!("LOAD '{}'", location.replace('\'', "''")), location)
        }
    };
    connection
        .execute(&sql, Parameters::None)
        .map_err(|error| failure(format!("Load FTS extension: {error}")))?;
    let mut rows = execute_json(
        connection,
        "SELECT loaded, extension_version FROM duckdb_extensions() WHERE extension_name = 'fts'",
        &[],
    )
    .map_err(failure)?;
    if rows.len() != 1 {
        return Err(failure("DuckDB did not report one FTS extension".into()));
    }
    let extension: LoadedExtension =
        serde_json::from_value(rows.remove(0)).map_err(|error| failure(error.to_string()))?;
    if !extension.loaded {
        return Err(failure("DuckDB did not report FTS as loaded".into()));
    }
    Ok(NativeFtsExtension {
        path: location,
        version: extension.extension_version,
    })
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

#[cfg(all(feature = "refinement", debug_assertions))]
pub fn rebuild(connection: &Connection) -> Result<(), String> {
    DatabaseSession::new(connection).with_transaction(|transaction| {
        transaction.execute("PRAGMA create_fts_index('word_search_documents', 'word_id', 'english_text', stemmer = 'english', stopwords = 'none', overwrite = 1)").map_err(|error| DatabaseError::Operation(error.to_string()))?;
        validate(connection)?;
        transaction.execute("DELETE FROM lexical_search_updates").map_err(|error| DatabaseError::Operation(error.to_string()))?;
        Ok::<_, DatabaseError>(())
    }).map_err(|error| error.to_string())
}
