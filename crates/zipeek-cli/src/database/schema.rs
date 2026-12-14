use std::{env, path::{self, Path, PathBuf}};

use crate::error::Result;
use zipeek_db::{
    dictionary::DICTIONARY_SCHEMA_VERSION,
    native::{DatabaseSession, GeneratorDatabase, inspect_dictionary_schema},
};

pub fn check(root: &Path, dictionary: Option<PathBuf>, json: bool) -> Result<()> {
    let dictionary = match dictionary.or_else(|| env::var_os("ZIPEEK_NATIVE_DICTIONARY").map(PathBuf::from)) {
        Some(path) => path,
        None => super::installed_native_dictionary(root)?.path,
    };
    let dictionary = path::absolute(dictionary)?;
    if !dictionary.is_file() {
        return Err(format!("Dictionary does not exist: {}", dictionary.display()).into());
    }
    let escaped = dictionary.to_str().ok_or("Dictionary path must be valid UTF-8")?.replace('\'', "''");
    let database = GeneratorDatabase::open()?;
    let session = DatabaseSession::from_database(&database);
    session.execute("SET autoinstall_known_extensions = false")?;
    session.execute("SET autoload_known_extensions = false")?;
    session.execute(&format!("ATTACH '{escaped}' AS dictionary (READ_ONLY)"))?;
    session.execute("USE dictionary")?;
    session.execute("SET enable_external_access = false")?;
    let report = inspect_dictionary_schema(database.connection())?;
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({
            "dictionary": dictionary,
            "expected_version": DICTIONARY_SCHEMA_VERSION,
            "compatible": report.validate().is_ok(),
            "mismatches": report.mismatches(),
            "structure": report.structure,
            "version": report.version,
        }))?);
    } else {
        println!("Dictionary: {}\n{report}", dictionary.display());
    }
    report.validate()?;
    Ok(())
}
