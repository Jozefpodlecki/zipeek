use std::{collections::BTreeSet, rc::Rc};
use zipeek_db::practice::*;

use super::*;

#[derive(Clone, Default)]
pub struct ExerciseCatalogueRepository {
    records: Rc<Vec<ExerciseDefinitionRecord>>,
}

impl ExerciseCatalogueRepository {
    pub async fn load(database: &Database) -> Result<Self, DbError> {
        let rows = database.query(&exercise_catalogue_sql(), vec![]).await?;
        let records =
            decode_exercise_catalogue(rows).map_err(|error| DbError::Decode(error.to_string()))?;
        let mut codes = BTreeSet::new();
        for record in &records {
            if !codes.insert(record.exercise_code.as_str()) {
                return Err(DbError::Decode(format!(
                    "Duplicate exercise definition: {}",
                    record.exercise_code
                )));
            }
        }
        Ok(Self {
            records: Rc::new(records),
        })
    }

    pub fn definitions(&self) -> &[ExerciseDefinitionRecord] {
        self.records.as_slice()
    }

    pub fn find(&self, code: &str) -> Option<&ExerciseDefinitionRecord> {
        self.records
            .iter()
            .find(|record| record.exercise_code == code)
    }

    pub fn require(&self, code: &str) -> Result<&ExerciseDefinitionRecord, DbError> {
        self.find(code)
            .ok_or_else(|| DbError::MissingExerciseDefinition(code.to_owned()))
    }
}
