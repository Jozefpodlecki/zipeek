use serde_json::{Map, Value};

pub(super) use crate::services::database::bounded_select;
pub(super) use crate::services::database::MAX_ROWS;

pub(super) fn as_csv(rows: &[Map<String, Value>]) -> String {
    let Some(first) = rows.first() else {
        return String::new();
    };
    let columns: Vec<String> = first.keys().cloned().collect();
    as_csv_with_columns(rows, &columns)
}

pub(super) fn as_csv_with_columns(rows: &[Map<String, Value>], columns: &[String]) -> String {
    let mut csv = columns
        .iter()
        .map(|column| csv_cell(column))
        .collect::<Vec<_>>()
        .join(",");
    csv.push_str("\r\n");
    for row in rows {
        csv.push_str(
            &columns
                .iter()
                .map(|column| {
                    let raw = match row.get(column) {
                        Some(Value::String(text)) => text.clone(),
                        Some(Value::Null) | None => String::new(),
                        Some(value) => value.to_string(),
                    };
                    csv_cell(&raw)
                })
                .collect::<Vec<_>>()
                .join(","),
        );
        csv.push_str("\r\n");
    }
    csv
}

fn csv_cell(text: &str) -> String {
    let safe = if text
        .chars()
        .next()
        .is_some_and(|first| matches!(first, '=' | '+' | '-' | '@' | '\t' | '\r'))
    {
        format!("'{text}")
    } else {
        text.to_owned()
    };
    format!("\"{}\"", safe.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_bounded_dictionary_reads() {
        assert!(
            bounded_select("SELECT id, simplified FROM words LIMIT 5")
                .unwrap()
                .contains("LIMIT 100")
        );
        assert!(bounded_select("SELECT table_name FROM information_schema.tables").is_ok());
        assert!(bounded_select("SELECT * FROM character_readings LIMIT 5;").is_ok());
        assert!(bounded_select("SELECT 1").is_ok());
        let relations = bounded_select(
            "SELECT source_resolution, target_resolution, COUNT(*) AS total FROM word_relations GROUP BY 1, 2 ORDER BY total DESC;",
        )
        .unwrap();
        assert!(relations.contains("FROM word_relations"));
        assert!(!relations.contains("DESC;"));
    }

    #[test]
    fn rejects_mutations_and_multiple_statements() {
        for input in [
            "DELETE FROM words",
            "SELECT * FROM words; DROP TABLE words",
            "SELECT * FROM word_relations;;",
            "SELECT * FROM read_csv('a')",
            "SELECT * FROM words -- hi",
            "SELECT read_text('/tmp/private')",
            "SELECT * FROM glob('/tmp/*')",
        ] {
            assert!(bounded_select(input).is_err(), "{input}");
        }
    }

    #[test]
    fn csv_preserves_explicit_column_order_for_table_previews() {
        let row = Map::from_iter([
            ("a".to_owned(), Value::String("first".into())),
            ("z".to_owned(), Value::String("last".into())),
        ]);
        let csv = as_csv_with_columns(&[row], &["z".into(), "a".into()]);
        assert_eq!(csv, "\"z\",\"a\"\r\n\"last\",\"first\"\r\n");
    }

    #[test]
    fn csv_quotes_and_neutralizes_spreadsheet_formulas() {
        let row = Map::from_iter([("cell".to_owned(), Value::String("=1+1\"".into()))]);
        assert_eq!(as_csv(&[row]), "\"cell\"\r\n\"'=1+1\"\"\"\r\n");
    }
}
