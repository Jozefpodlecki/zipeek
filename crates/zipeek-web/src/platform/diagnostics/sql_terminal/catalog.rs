use crate::platform::database::queries::CatalogTable;
use crate::platform::database::queries::TableColumn;
use crate::platform::database::queries::TablePreview;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InspectorMode {
    Data,
    Structure,
    Sql,
}

#[derive(Clone, PartialEq)]
pub enum InspectorResult {
    Loading,
    Preview(TablePreview),
    Structure(Vec<TableColumn>),
    Failed(String),
}

pub fn matching_tables(tables: &[CatalogTable], search: &str) -> Vec<CatalogTable> {
    let needle = search.trim().to_ascii_lowercase();
    tables
        .iter()
        .filter(|table| table.name.to_ascii_lowercase().contains(&needle))
        .cloned()
        .collect()
}

