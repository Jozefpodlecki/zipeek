#[cfg(test)]
use serde_json::{Map, Value};
#[cfg(test)]
use zipeek_db::query_export::as_csv_with_columns;

pub(super) use crate::services::database::bounded_select;
pub(super) use crate::services::database::MAX_ROWS;

#[cfg(test)]
pub(super) fn as_csv(rows: &[Map<String, Value>]) -> String {
    let Some(first) = rows.first() else {
        return String::new();
    };
    let columns: Vec<String> = first.keys().cloned().collect();
    as_csv_with_columns(rows, &columns)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_bounded_dictionary_reads() {
        assert!(
            bounded_select("SELECT id, simplified FROM lexical_entries LIMIT 5")
                .unwrap()
                .contains("LIMIT 100")
        );
        assert!(bounded_select("SELECT table_name FROM information_schema.tables").is_ok());
        assert!(bounded_select("SELECT * FROM character_readings LIMIT 5;").is_ok());
        assert!(bounded_select("SELECT 1").is_ok());
        let relations = bounded_select(
            "SELECT kind, COUNT(*) AS total FROM lexical_relations GROUP BY 1 ORDER BY total DESC;",
        )
        .unwrap();
        assert!(relations.contains("FROM lexical_relations"));
        assert!(!relations.contains("DESC;"));
    }

    #[test]
    fn rejects_mutations_and_multiple_statements() {
        for input in [
            "DELETE FROM lexical_entries",
            "SELECT * FROM lexical_entries; DROP TABLE lexical_entries",
            "SELECT * FROM lexical_relations;;",
            "SELECT * FROM read_csv('a')",
            "SELECT * FROM lexical_entries -- hi",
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
