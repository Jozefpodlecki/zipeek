use std::collections::BTreeSet;
use serde_json::{Value, json};
use zipeek_core::WordId;

pub fn exclude(sql: &mut String, parameters: &mut Vec<Value>, exclusions: &BTreeSet<WordId>) {
    if !exclusions.is_empty() {
        sql.push_str(" AND id NOT IN (");
        sql.push_str(&vec!["?"; exclusions.len()].join(","));
        sql.push(')');
        parameters.extend(exclusions.iter().map(|id| json!(id.as_i32())));
    }
}
