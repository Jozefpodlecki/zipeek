use crate::database::DbError;
use zipeek_db::native::{Connection, Parameters};

use zipeek_db::dictionary::DICTIONARY_SCHEMA_VERSION;
pub use zipeek_db::dictionary::SCHEMA_SQL;

pub fn create_schema(connection: &Connection) -> Result<(), DbError> {
    for query in SCHEMA_SQL
        .split(';')
        .map(str::trim)
        .filter(|query| !query.is_empty())
    {
        connection
            .execute(query, Parameters::None)
            .map_err(|source| DbError::Query { query, source })?;
    }
    let insert = format!("INSERT INTO dictionary_schema VALUES ({DICTIONARY_SCHEMA_VERSION})");
    connection
        .execute(&insert, Parameters::None)
        .map_err(|source| DbError::Operation {
            operation: "writing dictionary schema version",
            source,
        })?;
    Ok(())
}
