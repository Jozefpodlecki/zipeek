//! Bounded prepared-parameter transport for browser learning inserts.
//! Large strings are reconstructed inside the same transaction, never truncated.

use serde_json::{Value, json};

use super::{schema, simulation::BatchInsert};

pub const MAX_PARAMETER_JSON_BYTES: usize = 256 * 1024;
// Even six-byte JSON escaping of every input byte fits the statement budget.
const FRAGMENT_BYTES: usize = 32 * 1024;
const INLINE_STRING_JSON_BYTES: usize = 16 * 1024;
const CREATE: &str = "CREATE TEMP TABLE zipeek_payload_fragments (slot INTEGER, part INTEGER, fragment VARCHAR NOT NULL)";
const DROP: &str = "DROP TABLE zipeek_payload_fragments";

fn statement(sql: String, operation: &'static str, parameters: Vec<Value>) -> BatchInsert {
    BatchInsert {
        sql,
        operation,
        parameters,
    }
}

pub fn json_value_bytes(value: &Value) -> usize {
    match value {
        Value::String(text) => {
            2 + text
                .as_bytes()
                .iter()
                .map(|byte| match *byte {
                    b'"' | b'\\' | b'\n' | b'\r' | b'\t' | 8 | 12 => 2,
                    0..=31 => 6,
                    _ => 1,
                })
                .sum::<usize>()
        }
        Value::Null => 4,
        Value::Bool(true) => 4,
        Value::Bool(false) => 5,
        _ => value.to_string().len(),
    }
}

fn json_bytes(parameters: &[Value]) -> usize {
    2 + parameters.iter().map(json_value_bytes).sum::<usize>() + parameters.len().saturating_sub(1)
}

fn fragments(mut text: &str) -> impl Iterator<Item = &str> {
    std::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let mut end = text.len().min(FRAGMENT_BYTES);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let (fragment, rest) = text.split_at(end);
        text = rest;
        Some(fragment)
    })
}

/// Only trusted, fixed learning INSERT templates may be rewritten. Other SQL is rejected.
/// The caller must execute every step inside its existing transaction.
pub fn bounded_insert(insert: BatchInsert) -> Result<Vec<BatchInsert>, String> {
    if json_bytes(&insert.parameters) <= MAX_PARAMETER_JSON_BYTES {
        return Ok(vec![insert]);
    }
    let (prefix, values) = insert
        .sql
        .split_once("VALUES")
        .ok_or("Missing learning insert values")?;
    let template = [
        schema::INSERT_EVENT,
        schema::INSERT_ATTEMPT,
        schema::INSERT_OBSERVATION,
        schema::INSERT_GAME,
        schema::INSERT_SET,
    ]
    .into_iter()
    .filter_map(|sql| sql.split_once("VALUES"))
    .find(|(head, _)| *head == prefix)
    .ok_or("Unsupported oversized learning insert")?;
    let width = template.1.matches('?').count();
    if width == 0 || insert.parameters.len() != width || values.trim() != template.1.trim() {
        return Err("Oversized learning insert must contain exactly one trusted row".into());
    }
    let mut steps = vec![statement(
        CREATE.into(),
        "Creating payload staging table",
        vec![],
    )];
    let mut expressions = Vec::with_capacity(width);
    let mut remaining = Vec::new();
    for (slot, value) in insert.parameters.into_iter().enumerate() {
        match value {
            Value::String(text)
                if text.len().saturating_mul(6).saturating_add(2) > INLINE_STRING_JSON_BYTES =>
            {
                // Keep chunks small and preserve UTF-8 boundaries. The ordinal is explicit,
                // since SQL aggregation order is otherwise unspecified.
                let mut group = Vec::new();
                for (part, fragment) in fragments(&text).enumerate() {
                    let row = [json!(slot), json!(part), json!(fragment)];
                    if !group.is_empty()
                        && json_bytes(&group) + json_bytes(&row) > MAX_PARAMETER_JSON_BYTES
                    {
                        push_fragments(&mut steps, std::mem::take(&mut group));
                    }
                    group.extend(row);
                }
                if !group.is_empty() {
                    push_fragments(&mut steps, group);
                }
                expressions.push(format!("(SELECT string_agg(fragment, '' ORDER BY part) FROM zipeek_payload_fragments WHERE slot = {slot})"));
            }
            value => {
                expressions.push("?".into());
                remaining.push(value);
            }
        }
    }
    steps.push(statement(
        format!("{prefix}VALUES ({})", expressions.join(", ")),
        insert.operation,
        remaining,
    ));
    steps.push(statement(
        DROP.into(),
        "Dropping payload staging table",
        vec![],
    ));
    if steps
        .iter()
        .any(|step| json_bytes(&step.parameters) > MAX_PARAMETER_JSON_BYTES)
    {
        return Err("Learning payload exceeds bounded transport".into());
    }
    Ok(steps)
}

fn push_fragments(steps: &mut Vec<BatchInsert>, parameters: Vec<Value>) {
    let placeholders = std::iter::repeat_n("(?, ?, ?)", parameters.len() / 3)
        .collect::<Vec<_>>()
        .join(", ");
    steps.push(statement(
        format!("INSERT INTO zipeek_payload_fragments VALUES {placeholders}"),
        "Staging learning payload fragments",
        parameters,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_free_string_size_matches_serde_json() {
        let all_controls = (0..=31)
            .map(|n| char::from_u32(n).unwrap())
            .collect::<String>();
        for text in [all_controls.as_str(), "猫😀\"\\\n", "", "\u{2028}\u{2029}"] {
            let value = json!(text);
            assert_eq!(
                json_value_bytes(&value),
                serde_json::to_vec(&value).unwrap().len()
            );
        }
    }

    #[test]
    fn oversized_utf8_and_escaping_round_trip_without_truncation() {
        let evidence = "猫\n\"\\\u{0001}".repeat(220_000);
        let mut parameters = vec![Value::Null; 10];
        parameters[7] = json!(evidence);
        let steps =
            bounded_insert(statement(schema::INSERT_EVENT.into(), "test", parameters)).unwrap();
        assert_eq!(steps.first().unwrap().sql, CREATE);
        assert_eq!(steps.last().unwrap().sql, DROP);
        let reconstructed: String = steps
            .iter()
            .filter(|step| step.operation == "Staging learning payload fragments")
            .flat_map(|step| step.parameters.chunks_exact(3))
            .filter(|row| row[0] == json!(7))
            .map(|row| row[2].as_str().unwrap())
            .collect();
        assert_eq!(reconstructed, evidence);
        assert!(
            steps
                .iter()
                .all(|step| json_bytes(&step.parameters) <= MAX_PARAMETER_JSON_BYTES)
        );
    }

    #[test]
    fn exact_budget_boundary_and_overflow() {
        let mut parameters = vec![Value::Null; 10];
        parameters[7] = json!("");
        let framing = json_bytes(&parameters);
        parameters[7] = json!("x".repeat(MAX_PARAMETER_JSON_BYTES - framing));
        assert_eq!(json_bytes(&parameters), MAX_PARAMETER_JSON_BYTES);
        assert_eq!(
            bounded_insert(statement(
                schema::INSERT_EVENT.into(),
                "test",
                parameters.clone()
            ))
            .unwrap()
            .len(),
            1
        );
        parameters[7] = json!("x".repeat(MAX_PARAMETER_JSON_BYTES - framing + 1));
        assert!(
            bounded_insert(statement(schema::INSERT_EVENT.into(), "test", parameters))
                .unwrap()
                .len()
                > 1
        );
    }

    #[test]
    fn small_insert_keeps_original_statement() {
        let parameters = vec![Value::Null; 10];
        let steps = bounded_insert(statement(
            schema::INSERT_EVENT.into(),
            "test",
            parameters.clone(),
        ))
        .unwrap();
        assert_eq!(steps.len(), 1);
        assert_eq!(steps[0].sql, schema::INSERT_EVENT);
        assert_eq!(steps[0].parameters, parameters);
    }
}
