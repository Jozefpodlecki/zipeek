use serde::Deserialize;
use std::{rc::Rc, string::FromUtf8Error};

use serde_json::{Map, Value};

use zipeek_services::dictionary::{Database, DbError};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TablePageSize {
    #[default]
    Ten,
    TwentyFive,
    Fifty,
    Hundred,
}

impl TablePageSize {
    pub const ALL: [Self; 4] = [Self::Ten, Self::TwentyFive, Self::Fifty, Self::Hundred];

    pub const fn rows(self) -> usize {
        match self {
            Self::Ten => 10,
            Self::TwentyFive => 25,
            Self::Fifty => 50,
            Self::Hundred => 100,
        }
    }
}
pub const MAX_ROWS: usize = 100;
use zipeek_db::query_export::{
    ExportRequest, ExportSource, MAX_QUERY_EXPORT_BYTES, QueryExportError, QueryExportWriter,
    QueryFileRequest, validated_select,
};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct StorageStatistics {
    pub database_size: String,
    pub block_size: String,
    pub total_blocks: String,
    pub used_blocks: String,
    pub free_blocks: String,
    pub wal_size: String,
}

const STORAGE_STATISTICS_QUERY: &str = r#"
SELECT
    cast(database_size AS VARCHAR) AS database_size,
    cast(block_size AS VARCHAR) AS block_size,
    cast(total_blocks AS VARCHAR) AS total_blocks,
    cast(used_blocks AS VARCHAR) AS used_blocks,
    cast(free_blocks AS VARCHAR) AS free_blocks,
    cast(wal_size AS VARCHAR) AS wal_size
FROM pragma_database_size()
WHERE database_name = current_database()
"#;

#[derive(Debug, thiserror::Error)]
pub enum DiagnosticsError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error(transparent)]
    Export(#[from] QueryExportError),
    #[error("Query export is not UTF-8: {0}")]
    Utf8(#[from] FromUtf8Error),
    #[error("Cannot decode dictionary diagnostics: {0}")]
    Decode(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CatalogTable {
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    pub name: String,
    pub data_type: String,
    pub nullable: bool,
    pub ordinal: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableStructureDetails {
    pub columns: Vec<TableColumn>,
    pub total_rows: u64,
    pub ddl: Option<String>,
    pub constraints: Vec<String>,
    pub indexes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TablePreview {
    pub total_rows: u64,
    pub columns: Vec<String>,
    pub rows: Vec<Map<String, Value>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableSort {
    pub column: String,
    pub descending: bool,
}

fn safe_table_name(name: &str) -> Result<&str, DiagnosticsError> {
    if name.is_empty()
        || name.len() > 128
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
    {
        return Err(DiagnosticsError::Decode("Invalid table identifier".into()));
    }
    Ok(name)
}

fn field<'a>(row: &'a Map<String, Value>, key: &str) -> Result<&'a str, DiagnosticsError> {
    row.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| DiagnosticsError::Decode(format!("Missing catalogue field: {key}")))
}

fn table_order_clause(
    columns: &[TableColumn],
    sort: Option<&TableSort>,
) -> Result<String, DiagnosticsError> {
    let Some(sort) = sort else {
        return Ok(String::new());
    };
    if !columns.iter().any(|column| column.name == sort.column) {
        return Err(DiagnosticsError::Decode("Unknown sort column".into()));
    }
    let escaped = sort.column.replace('"', "\"\"");
    let direction = if sort.descending { "DESC" } else { "ASC" };
    Ok(format!(" ORDER BY \"{escaped}\" {direction}"))
}

#[derive(Clone, PartialEq)]
pub struct DatabaseDebugService(Rc<Database>);

impl DatabaseDebugService {
    pub fn new(database: Database) -> Self {
        Self(Rc::new(database))
    }

    async fn query_rows(&self, sql: &str) -> Result<Vec<Map<String, Value>>, DiagnosticsError> {
        Ok(self.0.query(sql, vec![]).await?)
    }

    pub async fn select(&self, sql: &str) -> Result<Vec<Map<String, Value>>, DiagnosticsError> {
        let bounded =
            bounded_select(sql).map_err(|message| DiagnosticsError::Decode(message.into()))?;
        self.query_rows(&bounded).await
    }

    pub async fn export_file(
        &self,
        request: &QueryFileRequest,
    ) -> Result<ExportRequest, DiagnosticsError> {
        let statement = request.statement()?;
        let mut writer = QueryExportWriter::new(
            Vec::new(),
            request.format,
            request.columns.clone(),
            MAX_QUERY_EXPORT_BYTES as u64,
        )?;
        if request.source == ExportSource::TablePreview {
            const BATCH_ROWS: usize = 2048;
            let mut offset = 0usize;
            loop {
                let sql = format!(
                    "SELECT * FROM ({statement}) AS export_result ORDER BY ALL LIMIT {BATCH_ROWS} OFFSET {offset}"
                );
                let rows = self.query_rows(&sql).await?;
                for row in &rows {
                    writer.write_row(row)?;
                }
                if rows.len() < BATCH_ROWS {
                    break;
                }
                offset += rows.len();
            }
        } else {
            let rows = self
                .query_rows(&format!(
                    "SELECT * FROM ({statement}) AS export_result LIMIT 500001"
                ))
                .await?;
            if rows.len() > 500000 {
                return Err(DiagnosticsError::Decode(
                    "Browser query export exceeds 500,000 rows; use desktop or narrow the query"
                        .into(),
                ));
            }
            for row in &rows {
                writer.write_row(row)?;
            }
        }
        let bytes = writer.finish()?;
        let contents = String::from_utf8(bytes)?;
        let export = ExportRequest {
            source: request.source,
            filename_stem: request.filename_stem.clone(),
            format: request.format,
            contents,
        };
        export.validate()?;
        Ok(export)
    }

    pub async fn list_tables(&self) -> Result<Vec<CatalogTable>, DiagnosticsError> {
        let rows = self
            .query_rows(
                "SELECT table_name, table_type FROM information_schema.tables \
             WHERE table_schema = 'main' AND table_type IN ('BASE TABLE', 'VIEW') \
             ORDER BY table_name",
            )
            .await?;
        rows.iter()
            .map(|row| {
                Ok(CatalogTable {
                    name: field(row, "table_name")?.to_owned(),
                    kind: field(row, "table_type")?.to_owned(),
                })
            })
            .collect()
    }

    pub async fn table_columns(&self, table: &str) -> Result<Vec<TableColumn>, DiagnosticsError> {
        let table = safe_table_name(table)?;
        let catalog = self.list_tables().await?;
        if !catalog.iter().any(|item| item.name == table) {
            return Err(DiagnosticsError::Decode("Unknown dictionary table".into()));
        }
        let sql = format!(
            "SELECT column_name, data_type, is_nullable, ordinal_position \
             FROM information_schema.columns WHERE table_schema = 'main' \
             AND table_name = '{table}' ORDER BY ordinal_position"
        );
        let rows = self.query_rows(&sql).await?;
        rows.iter()
            .map(|row| {
                Ok(TableColumn {
                    name: field(row, "column_name")?.to_owned(),
                    data_type: field(row, "data_type")?.to_owned(),
                    nullable: field(row, "is_nullable")? == "YES",
                    ordinal: row
                        .get("ordinal_position")
                        .and_then(Value::as_u64)
                        .and_then(|value| usize::try_from(value).ok())
                        .filter(|value| *value > 0)
                        .ok_or_else(|| {
                            DiagnosticsError::Decode("Invalid column ordinal".to_owned())
                        })?,
                })
            })
            .collect()
    }

    pub async fn table_structure(
        &self,
        table: &str,
    ) -> Result<TableStructureDetails, DiagnosticsError> {
        let table = safe_table_name(table)?;
        let columns = self.table_columns(table).await?;
        let total_rows = self.table_row_count(table).await?;
        let ddl_rows = self.query_rows(&format!(
            "SELECT sql FROM duckdb_tables() WHERE database_name = current_database() AND schema_name = 'main' AND table_name = '{table}' \
             UNION ALL SELECT sql FROM duckdb_views() WHERE database_name = current_database() AND schema_name = 'main' AND view_name = '{table}'"
        )).await?;
        let ddl = match ddl_rows.as_slice() {
            [] => None,
            [row] => match row.get("sql") {
                Some(Value::String(sql)) => Some(sql.clone()),
                Some(Value::Null) => None,
                _ => return Err(DiagnosticsError::Decode("Invalid catalogue DDL".to_owned())),
            },
            _ => {
                return Err(DiagnosticsError::Decode(
                    "Ambiguous catalogue DDL".to_owned(),
                ));
            }
        };
        let constraint_rows = self.query_rows(&format!(
            "SELECT constraint_text FROM duckdb_constraints() WHERE database_name = current_database() AND schema_name = 'main' \
             AND table_name = '{table}' ORDER BY constraint_type, constraint_text"
        )).await?;
        let constraints = constraint_rows
            .iter()
            .map(|row| field(row, "constraint_text").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        let index_rows = self.query_rows(&format!(
            "SELECT sql FROM duckdb_indexes() WHERE database_name = current_database() AND schema_name = 'main' \
             AND table_name = '{table}' ORDER BY index_name"
        )).await?;
        let indexes = index_rows
            .iter()
            .map(|row| field(row, "sql").map(str::to_owned))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(TableStructureDetails {
            columns,
            total_rows,
            ddl,
            constraints,
            indexes,
        })
    }

    async fn table_row_count(&self, table: &str) -> Result<u64, DiagnosticsError> {
        let table = safe_table_name(table)?;
        let count_sql = format!("SELECT COUNT(*) AS total_rows FROM \"{table}\"");
        let count_rows = self.query_rows(&count_sql).await?;
        count_rows
            .first()
            .and_then(|row| row.get("total_rows"))
            .and_then(Value::as_u64)
            .ok_or_else(|| DiagnosticsError::Decode("Missing table row count".into()))
    }

    pub async fn preview_table(
        &self,
        table: &str,
        page: usize,
        page_size: TablePageSize,
        sort: Option<&TableSort>,
    ) -> Result<TablePreview, DiagnosticsError> {
        let table = safe_table_name(table)?;
        let columns = self.table_columns(table).await?;
        let order_clause = table_order_clause(&columns, sort)?;
        let page_size = page_size.rows();
        let offset = page
            .checked_mul(page_size)
            .ok_or_else(|| DiagnosticsError::Decode("Invalid page".into()))?;
        let sql = format!(
            "SELECT * FROM \"{table}\"{order_clause} LIMIT {} OFFSET {offset}",
            page_size,
        );
        let total_rows = self.table_row_count(table).await?;
        let rows = self.query_rows(&sql).await?;
        Ok(TablePreview {
            total_rows,
            columns: columns.into_iter().map(|column| column.name).collect(),
            rows,
        })
    }

    pub async fn storage_statistics(&self) -> Result<StorageStatistics, DiagnosticsError> {
        let mut rows: Vec<StorageStatistics> =
            self.0.query(STORAGE_STATISTICS_QUERY, vec![]).await?;
        if rows.len() != 1 {
            return Err(DiagnosticsError::Decode(format!(
                "Expected one DuckDB storage statistics row, received {}",
                rows.len()
            )));
        }
        Ok(rows.remove(0))
    }

    pub async fn actual_storage_tags(&self) -> Result<String, DiagnosticsError> {
        #[derive(Deserialize)]
        struct TagRow {
            storage_tags: String,
        }
        let rows: Vec<TagRow> = self.0.query(
            "SELECT CAST(tags AS VARCHAR) AS storage_tags FROM duckdb_databases() WHERE database_name = current_database()",
            vec![],
        ).await?;
        rows.into_iter()
            .next()
            .map(|row| row.storage_tags)
            .ok_or_else(|| {
                DiagnosticsError::Decode(
                    "DuckDB did not report the loaded database storage tags".into(),
                )
            })
    }
}

pub fn bounded_select(sql: &str) -> Result<String, &'static str> {
    let statement = validated_select(sql)?;
    Ok(format!(
        "SELECT * FROM ({statement}) AS debug_preview LIMIT {MAX_ROWS}"
    ))
}
