use serde::Deserialize;
use serde_json::{Value, json};
use zipeek_core::Word;
use zipeek_db::dictionary::*;

use super::{Database, DbError, row::WordRow};

impl Database {
    pub async fn ranked_words(
        &self,
        sql: &str,
        parameters: Vec<Value>,
    ) -> Result<Vec<Word>, DbError> {
        #[derive(Deserialize)]
        struct Candidate {
            id: u32,
        }

        let candidates: Vec<Candidate> = self.query(sql, parameters).await?;
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        if candidates.len() > 100 {
            return Err(DbError::Decode(
                "Dictionary candidate page exceeds its limit".to_owned(),
            ));
        }
        let hydration = WordProjection::ranked(candidates.len());
        let parameters = candidates
            .iter()
            .map(|candidate| json!(candidate.id))
            .collect();
        let words = self.projected_words(&hydration, parameters).await?;
        if words.len() != candidates.len()
            || words
                .iter()
                .zip(&candidates)
                .any(|(word, candidate)| i64::from(word.id.as_i32()) != i64::from(candidate.id))
        {
            return Err(DbError::Decode(
                "Dictionary candidate hydration mismatch".to_owned(),
            ));
        }
        Ok(words)
    }

    pub async fn words(&self, sql: &str, parameters: Vec<Value>) -> Result<Vec<Word>, DbError> {
        self.words_with_meaning(sql, parameters, MeaningSelection::All)
            .await
    }

    pub async fn words_with_meaning(
        &self,
        sql: &str,
        parameters: Vec<Value>,
        selection: MeaningSelection,
    ) -> Result<Vec<Word>, DbError> {
        let projection = WordProjection::select(sql, selection);
        self.projected_words(&projection, parameters).await
    }

    async fn projected_words(
        &self,
        projection: &str,
        parameters: Vec<Value>,
    ) -> Result<Vec<Word>, DbError> {
        self.query::<Vec<WordRow>>(projection, parameters)
            .await?
            .into_iter()
            .map(TryInto::try_into)
            .collect()
    }
}
