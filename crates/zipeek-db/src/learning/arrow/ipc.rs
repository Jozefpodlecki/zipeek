use std::sync::Arc;

use arrow_array::{
    ArrayRef, RecordBatch,
    builder::{BooleanBuilder, Int32Builder, Int64Builder, StringBuilder},
};
use arrow_ipc::writer::StreamWriter;
use arrow_schema::{ArrowError, DataType, Field, Schema};
use thiserror::Error;

use super::{Layout, MAX_IPC_BYTES};
use crate::learning::simulation::BatchInsert;

#[derive(Debug, Error)]
pub enum EncodeError {
    #[error("Invalid learning Arrow layout or column value")]
    Layout,
    #[error("Arrow IPC exceeds the transfer budget: {0} bytes")]
    Budget(usize),
    #[error("Arrow IPC construction failed: {0}")]
    Codec(#[from] ArrowError),
}

pub fn encode(layout: Layout, inserts: &[BatchInsert]) -> Result<Vec<u8>, EncodeError> {
    let width = layout.types().len();
    if inserts.is_empty()
        || inserts
            .iter()
            .any(|insert| Layout::of(insert) != Some(layout))
    {
        return Err(EncodeError::Layout);
    }
    let rows = inserts
        .iter()
        .map(|insert| insert.parameters.len() / width)
        .sum();
    let text_bytes = inserts
        .iter()
        .flat_map(|insert| &insert.parameters)
        .filter_map(serde_json::Value::as_str)
        .map(str::len)
        .sum::<usize>();
    if text_bytes > MAX_IPC_BYTES {
        return Err(EncodeError::Budget(text_bytes));
    }
    let mut arrays = Vec::<ArrayRef>::with_capacity(width);
    let mut fields = Vec::with_capacity(width);
    for (index, kind) in layout.types().iter().enumerate() {
        let values = inserts.iter().flat_map(|insert| {
            insert
                .parameters
                .chunks_exact(width)
                .map(move |row| &row[index])
        });
        let (data_type, array): (DataType, ArrayRef) = match *kind {
            "VARCHAR" => {
                let column_bytes = inserts
                    .iter()
                    .flat_map(|insert| insert.parameters.chunks_exact(width))
                    .filter_map(|row| row[index].as_str())
                    .map(str::len)
                    .sum();
                let mut builder = StringBuilder::with_capacity(rows, column_bytes);
                for value in values {
                    builder.append_option(value.as_str());
                }
                (DataType::Utf8, Arc::new(builder.finish()))
            }
            "BOOLEAN" => {
                let mut builder = BooleanBuilder::with_capacity(rows);
                for value in values {
                    builder.append_option(value.as_bool());
                }
                (DataType::Boolean, Arc::new(builder.finish()))
            }
            "INTEGER" => {
                let mut builder = Int32Builder::with_capacity(rows);
                for value in values {
                    let integer = value
                        .as_i64()
                        .map(i32::try_from)
                        .transpose()
                        .map_err(|_| EncodeError::Layout)?;
                    builder.append_option(integer);
                }
                (DataType::Int32, Arc::new(builder.finish()))
            }
            "BIGINT" => {
                let mut builder = Int64Builder::with_capacity(rows);
                for value in values {
                    builder.append_option(value.as_i64());
                }
                (DataType::Int64, Arc::new(builder.finish()))
            }
            _ => return Err(EncodeError::Layout),
        };
        fields.push(Field::new(format!("c{index}"), data_type, true));
        arrays.push(array);
    }
    let schema = Arc::new(Schema::new(fields));
    let batch = RecordBatch::try_new(schema.clone(), arrays)?;
    let mut ipc = Vec::with_capacity(text_bytes.saturating_add(64 * 1024).min(MAX_IPC_BYTES));
    {
        let mut writer = StreamWriter::try_new(&mut ipc, schema.as_ref())?;
        writer.write(&batch)?;
        writer.finish()?;
    }
    if ipc.len() > MAX_IPC_BYTES {
        return Err(EncodeError::Budget(ipc.len()));
    }
    Ok(ipc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::learning::schema;
    use arrow_array::{Array, Int64Array, StringArray};
    use arrow_ipc::reader::StreamReader;
    use serde_json::{Value, json};

    #[test]
    fn full_evidence_and_exact_signed_values_round_trip() {
        let evidence = "猫\"\\\n".repeat(349_525) + "xx";
        assert_eq!(evidence.len(), 2 * 1024 * 1024);
        let insert = BatchInsert {
            sql: schema::INSERT_EVENT.into(),
            operation: "test",
            parameters: vec![
                json!("event"),
                json!("practice"),
                Value::Null,
                json!(9_007_199_254_740_993i64),
                json!("2026-12-06"),
                json!("simulator"),
                Value::Null,
                json!(evidence),
                json!("{}"),
                json!("event"),
            ],
        };
        let bytes = encode(Layout::Event, &[insert]).unwrap();
        let mut reader = StreamReader::try_new(bytes.as_slice(), None).unwrap();
        let batch = reader.next().unwrap().unwrap();
        assert!(batch.column(2).is_null(0));
        assert_eq!(
            batch
                .column(3)
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap()
                .value(0),
            9_007_199_254_740_993
        );
        assert_eq!(
            batch
                .column(7)
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap()
                .value(0),
            evidence
        );
        assert!(reader.next().is_none());
    }
}
