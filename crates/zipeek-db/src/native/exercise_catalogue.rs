use super::{DatabaseSession, QueryParameters, RowError};
use crate::practice::*;

impl DatabaseSession<'_> {
    pub fn exercise_catalogue(&self) -> Result<Vec<ExerciseDefinitionRecord>, RowError> {
        Ok(decode_exercise_catalogue(self.read_rows(
            &exercise_catalogue_sql(), QueryParameters::EMPTY, None,
        )?)?)
    }

    pub fn find_exercise_definition(
        &self,
        code: &str,
    ) -> Result<Option<ExerciseDefinitionRecord>, RowError> {
        let mut rows = decode_exercise_catalogue(self.read_rows(
            &exercise_definition_sql(),
            QueryParameters::new(&[&code]), Some(1),
        )?)?;
        Ok(rows.pop())
    }

    pub fn exercise_definition(&self, code: &str) -> Result<ExerciseDefinitionRecord, RowError> {
        self.find_exercise_definition(code)?
            .ok_or_else(|| RowError::MissingExerciseDefinition(code.to_owned()))
    }
}
