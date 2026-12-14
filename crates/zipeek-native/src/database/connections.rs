use super::{DatabaseError, DictionarySource, FtsProvider, fts, wal};
use super::profiling;
use super::query::execute_json;
use super::resources;
use serde::Deserialize;
use std::fs;
use std::path;
use std::{
    env::var_os,
    fs::{create_dir_all, metadata},
    path::{Path, PathBuf},
};
use zipeek_db::resource_settings::{DatabaseResourceSettings, ResourceBudget};
use zipeek_db::contracts::{DatabaseInfo, NativeFtsExtension, validate_learning_snapshot_size};
use zipeek_db::dictionary::DictionarySchema;
use zipeek_db::learning::schema;
use zipeek_db::native::learning::NativeLearningRepository;
use zipeek_db::native::{Connection, Environment, Parameters, StorageLocation};

pub fn extract_storage_version(tags: &str) -> Option<&str> {
    let offset = tags.find("storage_version")?;
    let remainder = &tags[offset + "storage_version".len()..];
    let start = remainder.find('v')?;
    let version = &remainder[start..];
    let len = version
        .bytes()
        .take_while(|byte| byte.is_ascii_digit() || matches!(byte, b'v' | b'.' | b'+'))
        .count();
    (len > 1).then_some(&version[..len])
}

pub(super) fn dictionary_candidate(source: &DictionarySource) -> PathBuf {
    match source {
        DictionarySource::AppPrivate(path) => path.clone(),
        DictionarySource::Desktop { resource, staged } => var_os("ZIPEEK_NATIVE_DICTIONARY")
            .map(PathBuf::from)
            .or_else(|| resource.as_ref().filter(|path| path.is_file()).cloned())
            .unwrap_or_else(|| staged.clone()),
    }
}

pub fn dictionary_path(source: &DictionarySource) -> Result<PathBuf, String> {
    let path = path::absolute(dictionary_candidate(source)).map_err(|error| error.to_string())?;
    if !path.is_file() {
        return Err(format!("Native dictionary missing: {}", path.display()));
    }
    Ok(path)
}

pub struct NativeConnections {
    pub dictionary: Connection,
    pub personal: Option<Connection>,
    extension: NativeFtsExtension,
}

#[derive(Deserialize)]
struct DictionaryMetadata {
    engine: String,
    row_count: u32,
}

#[derive(Deserialize)]
struct StorageTags {
    tags: String,
}

impl NativeConnections {
    pub(super) fn new(
        dictionary: Connection,
        personal: Option<Connection>,
        extension: NativeFtsExtension,
    ) -> Self {
        Self {
            dictionary,
            personal,
            extension,
        }
    }

    pub(super) fn info(&self) -> Result<DatabaseInfo, DatabaseError> {
        let mut rows = execute_json(
            &self.dictionary,
            "SELECT version() AS engine, CAST(count(*) AS INTEGER) AS row_count FROM lexical_entries",
            &[],
        )?;
        let metadata: DictionaryMetadata =
            serde_json::from_value(rows.pop().ok_or("Dictionary metadata is missing")?)
                .map_err(|error| error.to_string())?;
        let mut version_rows = execute_json(
            &self.dictionary,
            "SELECT CAST(tags AS VARCHAR) AS tags FROM duckdb_databases() WHERE database_name = current_database()",
            &[],
        )?;
        let tags: StorageTags = serde_json::from_value(
            version_rows.pop().ok_or("Dictionary storage tags are missing")?,
        )
        .map_err(|error| error.to_string())?;
        let storage_version = extract_storage_version(&tags.tags)
            .ok_or("DuckDB did not report an actual dictionary storage version")?;
        Ok(DatabaseInfo {
            native_engine: metadata.engine.clone(),
            engine: metadata.engine,
            storage_compatibility: storage_version.to_owned(),
            row_count: metadata.row_count,
            download: None,
            native_fts: Some(self.extension.clone()),
        })
    }
}

pub fn export_learning_snapshot(connection: &Connection, path: &Path) -> Result<Vec<u8>, String> {
    connection
        .execute("CHECKPOINT personal", Parameters::None)
        .map_err(|error| error.to_string())?;
    let size = metadata(path).map_err(|error| error.to_string())?.len();
    validate_learning_snapshot_size(size)?;
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    if bytes.len() as u64 != size {
        return Err("Personal database changed during snapshot".into());
    }
    Ok(bytes)
}

pub fn personal_connection(connections: Option<&NativeConnections>) -> Result<&Connection, String> {
    connections
        .ok_or("Open native database before accessing history")?
        .personal
        .as_ref()
        .ok_or_else(|| "Native personal storage is unavailable".to_owned())
}

#[cfg(test)]
pub fn memory_connection(temporary_directory: Option<&Path>) -> Result<Connection, String> {
    configured_connection(temporary_directory, DatabaseResourceSettings::defaults(false).dictionary)
}

fn configured_connection(temporary_directory: Option<&Path>, budget: ResourceBudget) -> Result<Connection, String> {
    let environment = Environment::new().map_err(|error| error.to_string())?;
    let database = environment
        .open(StorageLocation::InMemory)
        .map_err(|error| error.to_string())?;
    let connection = database.connect().map_err(|error| error.to_string())?;
    resources::configure(&connection, temporary_directory, budget)?;
    Ok(connection)
}

#[derive(Deserialize)]
struct SchemaCheck {
    mismatches: u32,
}

pub fn validate_dictionary_schema(connection: &Connection) -> Result<(), String> {
    for sql in [
        DictionarySchema::structure_query(),
        DictionarySchema::version_query(),
    ] {
        let mut rows = execute_json(connection, &sql, &[])?;
        if rows.len() != 1 {
            return Err("Expected one dictionary schema validation result".into());
        }
        let result: SchemaCheck = serde_json::from_value(
            rows.pop()
                .ok_or("Dictionary schema validation result is missing")?,
        )
        .map_err(|error| error.to_string())?;
        DictionarySchema::validate(result.mismatches).map_err(|error| error.to_string())?;
    }
    Ok(())
}

pub fn open_dictionary_connection(
    path: &Path,
    writable: bool,
    extension: &FtsProvider,
    temporary_directory: Option<&Path>,
    settings: DatabaseResourceSettings,
) -> Result<(Connection, NativeFtsExtension), DatabaseError> {
    let connection = configured_connection(temporary_directory, settings.dictionary)?;
    let extension = fts::load(&connection, extension)?;
    let connection = attach_dictionary(connection, path, writable).map_err(|error| {
        if wal::is_mismatch(&error) {
            DatabaseError::DictionaryWalMismatch(error)
        } else {
            DatabaseError::Operation(error)
        }
    })?;
    profiling::configure_dictionary(&connection, settings.profile);
    connection
        .execute("SET lock_configuration = true", Parameters::None)
        .map_err(|error| DatabaseError::Operation(error.to_string()))?;
    Ok((connection, extension))
}

pub(super) fn attach_dictionary(
    connection: Connection,
    path: &Path,
    writable: bool,
) -> Result<Connection, String> {
    let escaped = path.to_string_lossy().replace('\'', "''");
    let access = if writable { "" } else { "(READ_ONLY)" };
    connection
        .execute(
            &format!("ATTACH '{escaped}' AS dictionary {access}"),
            Parameters::None,
        )
        .map_err(|error| format!("Attach dictionary {}: {error}", path.display()))?;
    connection
        .execute("USE dictionary", Parameters::None)
        .map_err(|error| format!("Select dictionary {}: {error}", path.display()))?;
    connection
        .execute("SET enable_external_access = false", Parameters::None)
        .map_err(|error| format!("Restrict dictionary {}: {error}", path.display()))?;
    Ok(connection)
}

pub fn open_personal_connection(path: &Path, temporary_directory: Option<&Path>, budget: ResourceBudget) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent).map_err(|error| {
            format!(
                "Create personal database directory {}: {error}",
                parent.display()
            )
        })?;
    }
    let connection = configured_connection(temporary_directory, budget)?;
    let escaped = path.to_string_lossy().replace('\'', "''");
    connection
        .execute(&format!("ATTACH '{escaped}' AS personal"), Parameters::None)
        .map_err(|error| format!("Open personal database {}: {error}", path.display()))?;
    connection
        .execute("USE personal", Parameters::None)
        .map_err(|error| format!("Select personal database {}: {error}", path.display()))?;
    for statement in schema::INITIALIZE
        .split(';')
        .filter(|sql| !sql.trim().is_empty())
    {
        connection
            .execute(statement, Parameters::None)
            .map_err(|error| format!("Initialize personal database {}: {error}", path.display()))?;
    }
    Ok(connection)
}

pub fn commit_history(connection: &Connection, id: &str, evidence: &str) -> Result<(), String> {
    NativeLearningRepository::new(connection)
        .record(id, evidence)
        .map_err(|error| error.to_string())
}

pub fn checkpoint_personal(connection: &Connection) -> Result<(), String> {
    connection
        .execute("CHECKPOINT", Parameters::None)
        .map(|_| ())
        .map_err(|error| error.to_string())
}
