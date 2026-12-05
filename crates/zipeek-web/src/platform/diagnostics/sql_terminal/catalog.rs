use crate::platform::diagnostics::CatalogTable;
use crate::platform::diagnostics::TableStructureDetails;
use crate::platform::diagnostics::TablePreview;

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
    Structure(TableStructureDetails),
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
