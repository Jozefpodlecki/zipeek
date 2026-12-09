//! Fixed learning INSERT layouts for the browser Arrow transport.
#[cfg(feature = "wasm")]
mod ipc;
#[cfg(feature = "wasm")]
pub use ipc::{EncodeError, encode};

use serde_json::Value;

use super::{schema, simulation::BatchInsert};

pub const MAX_IPC_BYTES: usize = 4 * 1024 * 1024;
const TARGET_BYTES: usize = MAX_IPC_BYTES - 64 * 1024;
const MAX_ROWS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layout {
    Event,
    Attempt,
    Observation,
    Game,
    Set,
}

impl Layout {
    const fn template(self) -> &'static str {
        match self {
            Self::Event => schema::INSERT_EVENT,
            Self::Attempt => schema::INSERT_ATTEMPT,
            Self::Observation => schema::INSERT_OBSERVATION,
            Self::Game => schema::INSERT_GAME,
            Self::Set => schema::INSERT_SET,
        }
    }

    pub const fn types(self) -> &'static [&'static str] {
        // DATE columns are staged as ISO text, then cast by the target INSERT.
        match self {
            Self::Event => &[
                "VARCHAR", "VARCHAR", "BIGINT", "BIGINT", "VARCHAR", "VARCHAR", "VARCHAR",
                "VARCHAR", "VARCHAR", "VARCHAR",
            ],
            Self::Attempt => &[
                "VARCHAR", "VARCHAR", "INTEGER", "VARCHAR", "BIGINT", "VARCHAR", "BOOLEAN",
                "BOOLEAN", "BOOLEAN", "VARCHAR", "VARCHAR",
            ],
            Self::Observation => &[
                "VARCHAR", "VARCHAR", "VARCHAR", "VARCHAR", "VARCHAR", "VARCHAR", "VARCHAR",
                "BIGINT", "VARCHAR", "BOOLEAN", "INTEGER", "BOOLEAN", "BOOLEAN", "VARCHAR",
            ],
            Self::Game => &[
                "VARCHAR", "VARCHAR", "INTEGER", "INTEGER", "BOOLEAN", "VARCHAR",
            ],
            Self::Set => &[
                "VARCHAR", "VARCHAR", "VARCHAR", "VARCHAR", "INTEGER", "VARCHAR",
            ],
        }
    }

    pub fn of(insert: &BatchInsert) -> Option<Self> {
        let (prefix, values) = insert.sql.split_once("VALUES")?;
        for layout in [
            Self::Event,
            Self::Attempt,
            Self::Observation,
            Self::Game,
            Self::Set,
        ] {
            let (head, tuple) = layout.template().split_once("VALUES")?;
            let width = layout.types().len();
            if prefix != head
                || insert.parameters.is_empty()
                || insert.parameters.len() % width != 0
            {
                continue;
            }
            let rows = insert.parameters.len() / width;
            if matches_tuples(values.trim(), tuple.trim(), rows)
                && insert.parameters.chunks_exact(width).all(|row| {
                    row.iter()
                        .zip(layout.types())
                        .all(|(value, kind)| valid(value, kind))
                })
            {
                return Some(layout);
            }
        }
        None
    }

    /// Keep small ordinary writes on the inexpensive prepared path.
    pub fn should_transfer(self, inserts: &[BatchInsert]) -> bool {
        let rows = inserts
            .iter()
            .map(|insert| insert.parameters.len() / self.types().len())
            .sum::<usize>();
        rows >= 16 || inserts.iter().map(estimated_bytes).sum::<usize>() >= 64 * 1024
    }

    pub fn create_stage(self) -> String {
        let fields = self
            .types()
            .iter()
            .enumerate()
            .map(|(index, kind)| format!("c{index} {kind}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("CREATE TEMP TABLE zipeek_arrow_stage ({fields})")
    }

    pub fn merge_stage(self) -> String {
        let (prefix, _) = self
            .template()
            .split_once("VALUES")
            .expect("fixed learning INSERT");
        let date_index = match self {
            Self::Event => Some(4),
            Self::Attempt => Some(5),
            Self::Observation => Some(8),
            _ => None,
        };
        let fields = (0..self.types().len())
            .map(|index| {
                if Some(index) == date_index {
                    format!("CAST(c{index} AS DATE)")
                } else {
                    format!("c{index}")
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        format!("{prefix}SELECT {fields} FROM zipeek_arrow_stage")
    }
}

fn matches_tuples(mut values: &str, tuple: &str, rows: usize) -> bool {
    for index in 0..rows {
        if index != 0 {
            let Some(rest) = values.strip_prefix(", ") else {
                return false;
            };
            values = rest;
        }
        let Some(rest) = values.strip_prefix(tuple) else {
            return false;
        };
        values = rest;
    }
    values.is_empty()
}

fn valid(value: &Value, kind: &str) -> bool {
    value.is_null()
        || match kind {
            "VARCHAR" => value.is_string(),
            "BOOLEAN" => value.is_boolean(),
            "INTEGER" => value.as_i64().is_some_and(|v| i32::try_from(v).is_ok()),
            "BIGINT" => value.as_i64().is_some(),
            _ => false,
        }
}

fn estimated_bytes(insert: &BatchInsert) -> usize {
    insert
        .parameters
        .iter()
        .map(|v| v.as_str().map_or(16, |s| s.len().saturating_add(8)))
        .sum()
}

/// Consecutive compatible original INSERTs form one transfer. The encoded IPC size
/// is checked separately before any SQL mutation; the estimate is not a hard limit.
pub fn group_end(inserts: &[BatchInsert], layout: Layout) -> usize {
    let mut end = 0;
    let mut bytes = 0usize;
    let mut rows = 0usize;
    for insert in inserts {
        if Layout::of(insert) != Some(layout) {
            break;
        }
        let size = estimated_bytes(insert);
        let count = insert.parameters.len() / layout.types().len();
        if end > 0
            && (bytes.saturating_add(size) > TARGET_BYTES || rows.saturating_add(count) > MAX_ROWS)
        {
            break;
        }
        bytes = bytes.saturating_add(size);
        rows = rows.saturating_add(count);
        end += 1;
    }
    end
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn event(text: &str) -> BatchInsert {
        BatchInsert {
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
                json!(text),
                json!("{}"),
                json!("event"),
            ],
        }
    }

    #[test]
    fn trusts_only_fixed_insert_shapes_and_preserves_i64() {
        let mut insert = event("猫\n\"");
        assert_eq!(Layout::of(&insert), Some(Layout::Event));
        assert_eq!(insert.parameters[3].as_i64(), Some(9_007_199_254_740_993));
        insert.sql.push_str("; DELETE FROM learning_events");
        assert_eq!(Layout::of(&insert), None);
    }

    #[test]
    fn layouts_match_every_fixed_template() {
        for layout in [
            Layout::Event,
            Layout::Attempt,
            Layout::Observation,
            Layout::Game,
            Layout::Set,
        ] {
            let insert = BatchInsert {
                sql: layout.template().into(),
                operation: "test",
                parameters: vec![Value::Null; layout.types().len()],
            };
            assert_eq!(Layout::of(&insert), Some(layout));
            assert_eq!(layout.template().matches('?').count(), layout.types().len());
            assert!(!layout.merge_stage().contains('?'));
            assert!(!layout.should_transfer(&[insert]));
        }
        assert!(Layout::Event.merge_stage().contains("CAST(c4 AS DATE)"));
    }

    #[test]
    fn groups_small_rows_and_bounds_large_groups() {
        let small = [event("a"), event("b")];
        assert_eq!(group_end(&small, Layout::Event), 2);
        let large = "猫".repeat(699_000);
        let large = [event(&large), event(&large)];
        assert_eq!(group_end(&large, Layout::Event), 1);
        assert!(Layout::Event.should_transfer(&large[..1]));
    }
}
