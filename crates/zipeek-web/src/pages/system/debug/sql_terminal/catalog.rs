use crate::services::database::{CatalogTable, TableColumn, TablePreview};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum InspectorMode {
    Data,
    Structure,
    Sql,
}

#[derive(Clone, PartialEq)]
pub(super) enum InspectorResult {
    Loading,
    Preview(TablePreview),
    Structure(Vec<TableColumn>),
    Failed(String),
}

pub(super) fn matching_tables(tables: &[CatalogTable], search: &str) -> Vec<CatalogTable> {
    let needle = search.trim().to_ascii_lowercase();
    tables
        .iter()
        .filter(|table| table.name.to_ascii_lowercase().contains(&needle))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_search_is_case_insensitive() {
        let tables = vec![
            CatalogTable {
                name: "character_radicals".into(),
                kind: "BASE TABLE".into(),
            },
            CatalogTable {
                name: "words".into(),
                kind: "BASE TABLE".into(),
            },
        ];
        assert_eq!(matching_tables(&tables, "RADICAL").len(), 1);
        assert_eq!(matching_tables(&tables, "").len(), 2);
        assert!(matching_tables(&tables, "absent").is_empty());
    }
}
