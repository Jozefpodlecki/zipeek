use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::json;
use zipeek_core::WordId;

use super::LexicalEntries;
use crate::{SelectQuery, SqlStatement};

#[derive(Deserialize)]
pub struct VocabularyCount {
    pub count: usize,
}

#[derive(Deserialize)]
pub struct VocabularyIdentity {
    pub id: i64,
}

impl LexicalEntries {
    pub fn matching_count(query: SelectQuery) -> SqlStatement {
        query.select("count(DISTINCT w.id) AS count")
    }

    pub fn selected_identities(mut query: SelectQuery, ids: &BTreeSet<WordId>) -> SqlStatement {
        query.filter(Self::BROWSE_ID.in_values(ids.iter().map(|id| json!(id.as_i32()))));
        query.select("DISTINCT w.id AS id")
    }

    pub fn selected_words(ids: &BTreeSet<WordId>) -> SqlStatement {
        let mut query = SelectQuery::from_table(Self::BROWSE);
        query.filter(Self::BROWSE_ID.in_values(ids.iter().map(|id| json!(id.as_i32()))));
        query.order_by(Self::BROWSE_ID.asc());
        query.select("w.*")
    }
}
