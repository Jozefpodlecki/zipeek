use std::rc::Rc;

use serde_json::{Map, Value};

use super::{Database, DbError, StorageStatistics};

pub(crate) const TABLE_PAGE_SIZE: usize = 50;
pub(crate) const MAX_ROWS: usize = 100;
use zipeek_db::query_export::{validated_select, ExportRequest, QueryFileRequest, QueryExportWriter, MAX_QUERY_EXPORT_BYTES};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CatalogTable {
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TableColumn {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub ordinal: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TablePreview {
    pub total_rows: u64,
    pub columns: Vec<String>,
    pub rows: Vec<Map<String, Value>>,
    pub has_more: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TableSort {
    pub column: String,
    pub descending: bool,
}

fn safe_table_name(name: &str) -> Result<&str, DbError> {
    if name.is_empty()
        || name.len() > 128
        || !name.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(DbError::Decode("Invalid table identifier".into()));
    }
    Ok(name)
}

fn field<'a>(row: &'a Map<String, Value>, key: &str) -> Result<&'a str, DbError> {
    row.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| DbError::Decode(format!("Missing catalogue field: {key}")))
}

fn table_order_clause(columns: &[TableColumn], sort: Option<&TableSort>) -> Result<String, DbError> {
    let Some(sort) = sort else {
        return Ok(String::new());
    };
    if !columns.iter().any(|column| column.name == sort.column) {
        return Err(DbError::Decode("Unknown sort column".into()));
    }
    let escaped = sort.column.replace('"', "\"\"");
    let direction = if sort.descending { "DESC" } else { "ASC" };
    Ok(format!(" ORDER BY \"{escaped}\" {direction}"))
}

#[derive(Clone, PartialEq)]
pub(crate) struct DatabaseDebugService(Rc<Database>);

impl DatabaseDebugService {
    pub(crate) fn new(database: Database) -> Self {
        Self(Rc::new(database))
    }

    pub(crate) async fn select(&self, sql: &str) -> Result<Vec<Map<String, Value>>, DbError> {
        let bounded = bounded_select(sql).map_err(|message| DbError::Decode(message.into()))?;
        self.0.debug_select(&bounded).await
    }

    pub(crate) async fn export_file(&self, request: &QueryFileRequest) -> Result<ExportRequest, DbError> {
        let statement = request.statement().map_err(|error| DbError::Decode(error.to_string()))?;
        let mut writer = QueryExportWriter::new(Vec::new(), request.format, request.columns.clone(), MAX_QUERY_EXPORT_BYTES as u64)
            .map_err(|error| DbError::Decode(error.to_string()))?;
        if request.source == zipeek_db::query_export::ExportSource::TablePreview {
            const BATCH_ROWS: usize = 2048;
            let mut offset = 0usize;
            loop {
                let sql = format!("SELECT * FROM ({statement}) AS export_result ORDER BY ALL LIMIT {BATCH_ROWS} OFFSET {offset}");
                let rows = self.0.debug_select(&sql).await?;
                for row in &rows {
                    writer.write_row(row).map_err(|error| DbError::Decode(error.to_string()))?;
                }
                if rows.len() < BATCH_ROWS { break; }
                offset += rows.len();
            }
        } else {
            let rows = self.0.debug_select(&format!("SELECT * FROM ({statement}) AS export_result LIMIT 500001")).await?;
            if rows.len() > 500000 {
                return Err(DbError::Decode("Browser query export exceeds 500,000 rows; use desktop or narrow the query".into()));
            }
            for row in &rows {
                writer.write_row(row).map_err(|error| DbError::Decode(error.to_string()))?;
            }
        }
        let bytes = writer.finish().map_err(|error| DbError::Decode(error.to_string()))?;
        let contents = String::from_utf8(bytes).map_err(|error| DbError::Decode(error.to_string()))?;
        let export = ExportRequest { source: request.source, filename_stem: request.filename_stem.clone(), format: request.format, contents };
        export.validate().map_err(|error| DbError::Decode(error.to_string()))?;
        Ok(export)
    }

    pub(crate) async fn list_tables(&self) -> Result<Vec<CatalogTable>, DbError> {
        let rows = self.0.debug_select(
            "SELECT table_name, table_type FROM information_schema.tables \
             WHERE table_schema = 'main' AND table_type IN ('BASE TABLE', 'VIEW') \
             ORDER BY table_name",
        ).await?;
        rows.iter()
            .map(|row| {
                Ok(CatalogTable {
                    name: field(row, "table_name")?.to_owned(),
                    kind: field(row, "table_type")?.to_owned(),
                })
            })
            .collect()
    }

    pub(crate) async fn table_columns(&self, table: &str) -> Result<Vec<TableColumn>, DbError> {
        let table = safe_table_name(table)?;
        let catalog = self.list_tables().await?;
        if !catalog.iter().any(|item| item.name == table) {
            return Err(DbError::Decode("Unknown dictionary table".into()));
        }
        let sql = format!(
            "SELECT column_name, data_type, is_nullable, ordinal_position \
             FROM information_schema.columns WHERE table_schema = 'main' \
             AND table_name = '{table}' ORDER BY ordinal_position"
        );
        let rows = self.0.debug_select(&sql).await?;
        rows.iter()
            .map(|row| {
                Ok(TableColumn {
                    name: field(row, "column_name")?.to_owned(),
                    data_type: field(row, "data_type")?.to_owned(),
                    nullable: field(row, "is_nullable")? == "YES",
                    ordinal: row
                        .get("ordinal_position")
                        .and_then(Value::as_u64)
                        .unwrap_or(0) as usize,
                })
            })
            .collect()
    }

    pub(crate) async fn preview_table(
        &self,
        table: &str,
        page: usize,
        sort: Option<&TableSort>,
    ) -> Result<TablePreview, DbError> {
        let table = safe_table_name(table)?;
        let columns = self.table_columns(table).await?;
        let order_clause = table_order_clause(&columns, sort)?;
        let offset = page
            .checked_mul(TABLE_PAGE_SIZE)
            .ok_or_else(|| DbError::Decode("Invalid page".into()))?;
        let sql = format!(
            "SELECT * FROM \"{table}\"{order_clause} LIMIT {} OFFSET {offset}",
            TABLE_PAGE_SIZE + 1,
        );
        let count_sql = format!("SELECT COUNT(*) AS total_rows FROM \"{table}\"");
        let count_rows = self.0.debug_select(&count_sql).await?;
        let total_rows = count_rows.first()
            .and_then(|row| row.get("total_rows"))
            .and_then(Value::as_u64)
            .ok_or_else(|| DbError::Decode("Missing table row count".into()))?;
        let mut rows = self.0.debug_select(&sql).await?;
        let has_more = rows.len() > TABLE_PAGE_SIZE;
        rows.truncate(TABLE_PAGE_SIZE);
        Ok(TablePreview {
            total_rows,
            columns: columns.into_iter().map(|column| column.name).collect(),
            rows,
            has_more,
        })
    }

    pub(crate) async fn storage_statistics(&self) -> Result<StorageStatistics, DbError> {
        self.0.storage_statistics().await
    }

    pub(crate) async fn actual_storage_tags(&self) -> Result<String, DbError> {
        self.0.actual_storage_tags().await
    }
}


pub(crate) fn bounded_select(sql: &str) -> Result<String, &'static str> {
    let statement = validated_select(sql)?;
    Ok(format!("SELECT * FROM ({statement}) AS debug_preview LIMIT {MAX_ROWS}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_untrusted_table_identifiers() {
        for name in ["", "a.b", "a\"", "words;DELETE", "quoted'", "abc xyz"] {
            assert!(safe_table_name(name).is_err());
        }
        assert!(safe_table_name("character_radicals").is_ok());
    }

    #[test]
    fn sorting_requires_an_actual_catalog_column() {
        let columns = vec![TableColumn {
            name: "column_name".into(),
            data_type: "VARCHAR".into(),
            nullable: false,
            ordinal: 1,
        }];
        assert_eq!(table_order_clause(&columns, None).unwrap(), "");
        let valid = TableSort { column: "column_name".into(), descending: true };
        assert_eq!(
            table_order_clause(&columns, Some(&valid)).unwrap(),
            " ORDER BY \"column_name\" DESC",
        );
        let invalid = TableSort { column: "name; DROP TABLE lexical_entries".into(), descending: false };
        assert!(table_order_clause(&columns, Some(&invalid)).is_err());
    }
}
