use serde_json::json;

use super::{DbError, DuckDb};
use crate::practice::*;

impl DuckDb {
    pub async fn exercise_catalogue(&self) -> Result<Vec<ExerciseDefinitionRecord>, DbError> {
        let rows = self.query(&exercise_catalogue_sql(), vec![]).await?;
        decode_exercise_catalogue(rows).map_err(|error| DbError::Decode(error.to_string()))
    }

    pub async fn find_exercise_definition(
        &self,
        code: &str,
    ) -> Result<Option<ExerciseDefinitionRecord>, DbError> {
        let rows = self.query(&exercise_definition_sql(), vec![json!(code)]).await?;
        let mut decoded = decode_exercise_catalogue(rows).map_err(|error| DbError::Decode(error.to_string()))?;
        if decoded.len() > 1 {
            return Err(DbError::Decode("duplicate exercise definition".into()));
        }
        Ok(decoded.pop())
    }

    pub async fn exercise_definition(&self, code: &str) -> Result<ExerciseDefinitionRecord, DbError> {
        self.find_exercise_definition(code).await?
            .ok_or_else(|| DbError::MissingExerciseDefinition(code.to_owned()))
    }
}
