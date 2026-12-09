use serde_json::Value;
use std::{fs::File, io::BufWriter};
use zipeek_db::native::{Connection, Parameters, QueryParameter, QueryTimer};
use zipeek_db::query_export::{MAX_NATIVE_QUERY_EXPORT_BYTES, QueryExportWriter, QueryFileRequest};

fn owned_parameters(values: &[Value]) -> Result<Vec<Box<dyn QueryParameter>>, String> {
    values
        .iter()
        .map(|value| {
            let parameter: Box<dyn QueryParameter> = match value {
                Value::Null => Box::new(None::<String>),
                Value::Bool(value) => Box::new(*value),
                Value::String(value) => Box::new(value.clone()),
                Value::Number(value) => {
                    if let Some(integer) = value.as_i64() {
                        Box::new(integer)
                    } else if let Some(integer) = value.as_u64() {
                        Box::new(integer)
                    } else {
                        Box::new(
                            value
                                .as_f64()
                                .ok_or("Invalid numeric dictionary parameter")?,
                        )
                    }
                }
                _ => return Err("Dictionary parameter must be a scalar".into()),
            };
            Ok(parameter)
        })
        .collect()
}

fn semicolons_are_literal(sql: &str) -> bool {
    if !sql.contains(';') {
        return true;
    }
    let mut quote = None;
    let mut chars = sql.chars().peekable();
    while let Some(ch) = chars.next() {
        if let Some(delimiter) = quote {
            if ch == '\\' {
                return false;
            }
            if ch == delimiter {
                if chars.peek() == Some(&delimiter) {
                    chars.next();
                } else {
                    quote = None;
                }
            } else if ch == ';' && delimiter != '\'' {
                return false;
            }
        } else {
            match ch {
                '\'' | '"' => quote = Some(ch),
                ';' | '$' | '\\' => return false,
                '-' if chars.peek() == Some(&'-') => return false,
                '/' if chars.peek() == Some(&'*') => return false,
                _ => {}
            }
        }
    }
    quote.is_none()
}

pub fn read_only_query(sql: &str) -> Result<(), String> {
    let sql = sql.trim();
    let lower = sql.to_ascii_lowercase();
    if !(lower.starts_with("select ")
        || lower.starts_with("select\n")
        || lower.starts_with("with ")
        || lower.starts_with("with\n"))
        || !semicolons_are_literal(sql)
        || lower.contains("read_csv")
        || lower.contains("read_parquet")
        || lower.contains("read_text")
        || lower.contains("read_json")
        || lower.contains("httpfs")
        || lower.contains("pragma_") && !lower.contains("pragma_database_size()")
    {
        return Err("Only read-only dictionary SELECT queries are accepted".into());
    }
    Ok(())
}

pub fn execute_json(
    connection: &Connection,
    sql: &str,
    parameters: &[Value],
) -> Result<Vec<Value>, String> {
    read_only_query(sql)?;
    let operation = if sql.contains("match_bm25") {
        "native.dictionary.fts"
    } else if sql.contains("word_search_keys") {
        "native.dictionary.search"
    } else if sql.contains("material_member_lookup") {
        "native.material.lookup"
    } else {
        "native.query"
    };
    let mut timer = QueryTimer::new(operation, sql);
    let owned = owned_parameters(parameters)?;
    let borrowed: Vec<_> = owned.iter().map(|value| value.as_ref()).collect();
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({sql}) AS row_value");
    let mut result = connection
        .query(&query, Parameters::Positional(&borrowed))
        .map_err(|error| error.to_string())?;
    let mut rows = Vec::new();
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let vector = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let reader = vector.reader().map_err(|error| error.to_string())?;
        for item in reader.iter() {
            let json = item.ok_or("Null dictionary JSON row")?;
            rows.push(serde_json::from_str(json).map_err(|error| error.to_string())?);
            if rows.len() > 25_000 {
                return Err("Dictionary result exceeded 25,000 rows".into());
            }
        }
    }
    timer.complete(rows.len());
    Ok(rows)
}

pub fn export_query_file(
    connection: &Connection,
    request: QueryFileRequest,
    file: File,
) -> Result<(), String> {
    let statement = request.statement().map_err(|error| error.to_string())?;
    read_only_query(statement)?;
    let query = format!("SELECT to_json(row_value)::VARCHAR FROM ({statement}) AS row_value");
    let mut result = connection
        .query(&query, Parameters::None)
        .map_err(|error| error.to_string())?;
    let mut writer = QueryExportWriter::new(
        BufWriter::new(file),
        request.format,
        request.columns,
        MAX_NATIVE_QUERY_EXPORT_BYTES,
    )
    .map_err(|error| error.to_string())?;
    while let Some(chunk) = result.next_chunk().map_err(|error| error.to_string())? {
        let vector = chunk
            .get_vector_at::<String>(0)
            .map_err(|error| error.to_string())?;
        let reader = vector.reader().map_err(|error| error.to_string())?;
        for item in reader.iter() {
            let json = item.ok_or("Null dictionary JSON row")?;
            let row = serde_json::from_str(json).map_err(|error| error.to_string())?;
            writer.write_row(&row).map_err(|error| error.to_string())?;
        }
    }
    let writer = writer.finish().map_err(|error| error.to_string())?;
    writer
        .get_ref()
        .sync_all()
        .map_err(|error| error.to_string())
}
