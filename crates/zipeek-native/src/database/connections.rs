use super::fts;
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
use zipeek_db::contracts::{NativeFtsExtension, validate_learning_snapshot_size};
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

pub(super) fn dictionary_candidate(resource: Option<&Path>, staged: &Path) -> PathBuf {
    var_os("ZIPEEK_NATIVE_DICTIONARY")
        .map(PathBuf::from)
        .or_else(|| {
            resource
                .filter(|path| path.is_file())
                .map(Path::to_path_buf)
        })
        .unwrap_or_else(|| staged.to_path_buf())
}

pub fn dictionary_path(resource: Option<&Path>, staged: &Path) -> Result<PathBuf, String> {
    let path = path::absolute(dictionary_candidate(resource, staged))
        .map_err(|error| error.to_string())?;
    if !path.is_file() {
        return Err(format!(
            "Native dictionary missing: {}. Run cargo make desktop-resources after installing the dictionary",
            path.display()
        ));
    }
    Ok(path)
}

pub struct NativeConnections {
    pub dictionary: Connection,
    pub personal: Option<Connection>,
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

pub fn memory_connection() -> Result<Connection, String> {
    let environment = Environment::new().map_err(|error| error.to_string())?;
    let database = environment
        .open(StorageLocation::InMemory)
        .map_err(|error| error.to_string())?;
    let connection = database.connect().map_err(|error| error.to_string())?;
    resources::configure(&connection)?;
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
    extension: Option<&Path>,
) -> Result<(Connection, NativeFtsExtension), super::DatabaseError> {
    let connection = memory_connection()?;
    let extension = fts::load(&connection, extension)?;
    let connection =
        attach_dictionary(connection, path, writable).map_err(super::DatabaseError::Operation)?;
    connection
        .execute("SET lock_configuration = true", Parameters::None)
        .map_err(|error| super::DatabaseError::Operation(error.to_string()))?;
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

pub fn open_personal_connection(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        create_dir_all(parent).map_err(|error| {
            format!(
                "Create personal database directory {}: {error}",
                parent.display()
            )
        })?;
    }
    let connection = memory_connection()?;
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
