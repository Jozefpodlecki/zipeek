use serde_json::Value;
use zipeek_core::Word;
use super::{Database, DbError, lexical_query::{self, MeaningSelection}, row::WordRow};

impl Database {
    pub async fn words(
        &self,
        sql: &str,
        parameters: Vec<Value>,
    ) -> Result<Vec<Word>, DbError> {
        self.words_with_meaning(sql, parameters, MeaningSelection::All).await
    }

    pub(super) async fn words_with_meaning(
        &self, sql: &str, parameters: Vec<Value>, selection: MeaningSelection,
    ) -> Result<Vec<Word>, DbError> {
        let projection = lexical_query::word_projection(sql, selection);
        self.query::<Vec<WordRow>>(&projection, parameters)
            .await?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }
}
