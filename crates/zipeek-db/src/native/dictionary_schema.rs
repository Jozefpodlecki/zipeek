use std::fmt;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::dictionary::{DICTIONARY_SCHEMA_VERSION, DictionarySchema, DictionarySchemaError};
use super::{Connection, DatabaseSession, QueryParameters, RowError};

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SchemaMismatch {
    pub kind: String,
    pub table_name: String,
    pub column_name: Option<String>,
    pub expected: String,
    pub actual: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SchemaVersionReport {
    pub row_count: u64,
    pub matching_rows: u64,
    pub minimum_version: Option<String>,
    pub maximum_version: Option<String>,
}

impl SchemaVersionReport {
    pub fn compatible(&self) -> bool {
        self.row_count == 1 && self.matching_rows == 1
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DictionarySchemaReport {
    pub structure: Vec<SchemaMismatch>,
    pub version: Option<SchemaVersionReport>,
}

impl DictionarySchemaReport {
    pub fn mismatches(&self) -> u32 {
        // The catalogue query is bounded by the finite required inventory.
        // A missing version table/column is already a structural mismatch.
        self.structure.len() as u32 + u32::from(self.version.as_ref().is_some_and(|version| !version.compatible()))
    }

    pub fn validate(&self) -> Result<(), DictionarySchemaError> {
        DictionarySchema::validate(self.mismatches())?;
        if self.version.is_none() {
            return Err(DictionarySchemaError::MissingResult);
        }
        Ok(())
    }
}

impl fmt::Display for DictionarySchemaReport {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "Expected dictionary schema version {DICTIONARY_SCHEMA_VERSION}; {} mismatches", self.mismatches())?;
        match &self.version {
            Some(version) => writeln!(formatter, "Version rows: {}; matching rows: {}; minimum: {}; maximum: {}",
                version.row_count, version.matching_rows,
                version.minimum_version.as_deref().unwrap_or("NULL"),
                version.maximum_version.as_deref().unwrap_or("NULL"))?,
            None => writeln!(formatter, "Version unavailable: incompatible dictionary_schema table or column")?,
        }
        for mismatch in &self.structure {
            write!(formatter, "{} {}", mismatch.kind, mismatch.table_name)?;
            if let Some(column) = &mismatch.column_name {
                write!(formatter, ".{column}")?;
            }
            writeln!(formatter, ": expected {}; actual {}", mismatch.expected,
                mismatch.actual.as_deref().unwrap_or("missing"))?;
        }
        Ok(())
    }
}

#[derive(Debug, Error)]
pub enum SchemaInspectionError {
    #[error(transparent)]
    Row(#[from] RowError),
    #[error(transparent)]
    Contract(#[from] DictionarySchemaError),
}

/// Inspect the currently selected dictionary catalogue, without mutation or FTS.
pub fn inspect_dictionary_schema(connection: &Connection) -> Result<DictionarySchemaReport, SchemaInspectionError> {
    let session = DatabaseSession::new(connection);
    let mut structure: Vec<SchemaMismatch> = session.read_rows(
        &DictionarySchema::structure_details_query(), QueryParameters::EMPTY, Some(512))?;
    if !structure.iter().any(|mismatch| mismatch.table_name == "dictionary_language") {
        let language: Vec<SchemaMismatch> = session.read_rows(
            DictionarySchema::language_details_query(), QueryParameters::EMPTY, Some(1))?;
        structure.extend(language);
    }
    if !structure.iter().any(|mismatch| mismatch.kind != "data") {
        let targets: Vec<SchemaMismatch> = session.read_rows(
            DictionarySchema::learning_target_details_query(), QueryParameters::EMPTY, Some(1))?;
        structure.extend(targets);
        let graphics: Vec<SchemaMismatch> = session.read_rows(
            DictionarySchema::graphic_structure_details_query(), QueryParameters::EMPTY, Some(1))?;
        structure.extend(graphics);
    }
    structure.sort_by(|left, right| (&left.kind, &left.table_name, &left.column_name)
        .cmp(&(&right.kind, &right.table_name, &right.column_name)));
    let version = if structure.iter().any(|mismatch| mismatch.table_name == "dictionary_schema") {
        None
    } else {
        let rows: Vec<SchemaVersionReport> = session.read_rows(
            &DictionarySchema::version_details_query(), QueryParameters::EMPTY, Some(1))?;
        let [version] = rows.as_slice() else {
            return Err(DictionarySchemaError::MissingResult.into());
        };
        Some(version.clone())
    };
    Ok(DictionarySchemaReport { structure, version })
}
