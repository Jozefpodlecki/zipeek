use serde_json::Value;
use zipeek_pedagogy::learning::RecordingError;
use super::{Connection,Parameters,QueryParameter};
use crate::learning::{recording_plan,schema,projection,queries::LearningQuery};

#[derive(Debug,thiserror::Error)]
pub enum LearningStorageError {
    #[error(transparent)] Validation(#[from] RecordingError),
    #[error("Learning database operation failed: {0}")] Database(String),
    #[error("Learning projection failed: {0}")] Projection(String),
}

pub struct NativeLearningRepository<'a> {connection:&'a Connection}

fn database_error(error:impl std::fmt::Display)->LearningStorageError {LearningStorageError::Database(error.to_string())}

fn owned_parameters(values:&[Value])->Result<Vec<Box<dyn QueryParameter>>,LearningStorageError> {
    values.iter().map(|value|Ok(match value {
        Value::Null=>Box::new(None::<String>) as Box<dyn QueryParameter>,
        Value::Bool(value)=>Box::new(*value),Value::String(value)=>Box::new(value.clone()),
        Value::Number(value) if value.as_i64().is_some()=>Box::new(value.as_i64().ok_or_else(||database_error("Invalid integer"))?),
        Value::Number(value)=>Box::new(value.as_f64().ok_or_else(||database_error("Invalid number"))?),
        _=>return Err(database_error("Unsupported database parameter")),
    })).collect()
}

impl<'a> NativeLearningRepository<'a> {
    pub fn new(connection:&'a Connection)->Self {Self {connection}}

    pub fn initialize(&self)->Result<(),LearningStorageError> {
        for sql in schema::INITIALIZE.split(';').filter(|sql|!sql.trim().is_empty()) {self.execute(sql,&[])?;}
        Ok(())
    }

    fn execute(&self,sql:&str,values:&[Value])->Result<(),LearningStorageError> {
        let owned=owned_parameters(values)?;
        let borrowed=owned.iter().map(|value|value.as_ref()).collect::<Vec<_>>();
        self.connection.execute(sql,Parameters::Positional(&borrowed)).map_err(database_error)?;
        Ok(())
    }

    fn read(&self,sql:&str,values:&[Value])->Result<Vec<Value>,LearningStorageError> {
        let owned=owned_parameters(values)?;
        let borrowed=owned.iter().map(|value|value.as_ref()).collect::<Vec<_>>();
        let json_sql=format!("SELECT to_json(row_value)::VARCHAR FROM ({sql}) row_value");
        let mut result=self.connection.query(json_sql.as_str(),Parameters::Positional(&borrowed)).map_err(database_error)?;
        let mut rows=Vec::new();
        while let Some(chunk)=result.next_chunk().map_err(database_error)? {
            for value in chunk.get_vector_at::<String>(0).map_err(database_error)?.reader().map_err(database_error)?.iter() {
                let json=value.ok_or_else(||database_error("Null learning database row"))?;
                rows.push(serde_json::from_str(json).map_err(database_error)?);
            }
        }
        Ok(rows)
    }

    pub fn query(&self,query:LearningQuery)->Result<Vec<Value>,LearningStorageError> {
        let plan=query.plan().map_err(database_error)?;
        self.read(&plan.sql,&plan.parameters)
    }

    fn transaction(&self,operation:impl FnOnce()->Result<(),LearningStorageError>)->Result<(),LearningStorageError> {
        self.execute("BEGIN TRANSACTION",&[])?;
        match operation().and_then(|()|self.execute("COMMIT",&[])) {
            Ok(())=>Ok(()),
            Err(error)=>{
                self.execute("ROLLBACK",&[]).map_err(|rollback|database_error(format!("{error}; rollback failed: {rollback}")))?;
                Err(error)
            }
        }
    }

    pub fn record(&self,id:&str,evidence:&str)->Result<(),LearningStorageError> {
        let plan=recording_plan(id,evidence)?;
        let event=zipeek_pedagogy::learning::LearningEvent::decode(evidence)?;
        self.transaction(||{
            let existing=self.read(schema::READ_EVENT,&[Value::String(id.into())])?;
            if let Some(row)=existing.first() {
                return if row["evidence"]==evidence {Ok(())}else{Err(RecordingError::Conflict(id.into()).into())};
            }
            for statement in plan {self.execute(statement.sql,&statement.parameters)?;}
            for item in projection::affected_items(&event) {
                let rows=self.read(schema::ITEM_RECOGNITION_EVIDENCE,&[Value::String(item.domain().into()),Value::String(item.key())])?
                    .into_iter().map(serde_json::from_value).collect::<Result<Vec<_>,_>>().map_err(database_error)?;
                let values=projection::project_rows(&item,rows,event.completed_at.utc_ms).map_err(LearningStorageError::Projection)?;
                self.execute(schema::SAVE_RECOGNITION,&values)?;
            }
            Ok(())
        })?;
        let rows=self.read(schema::READ_EVENT,&[Value::String(id.into())])?;
        if rows.len()!=1 || rows[0]["evidence"]!=evidence {return Err(database_error("Learning-event read-back differs from submitted evidence"));}
        Ok(())
    }

    pub fn word_sets(&self) -> Result<Option<Vec<crate::word_sets::UserWordSet>>, LearningStorageError> {
        use crate::word_sets::{self, READ_STATE, READ_SETS, READ_MEMBERS};
        fn decode<T: serde::de::DeserializeOwned>(rows: Vec<Value>) -> Result<Vec<T>, LearningStorageError> {
            rows.into_iter().map(|row| serde_json::from_value(row).map_err(database_error)).collect()
        }
        word_sets::assemble(
            decode(self.read(READ_STATE, &[])?)?,
            decode(self.read(READ_SETS, &[])?)?,
            decode(self.read(READ_MEMBERS, &[])?)?,
        ).map_err(database_error)
    }

    pub fn replace_word_sets(&self, change: crate::word_sets::ReplaceWordSets) -> Result<(), LearningStorageError> {
        let statements = change.statements().map_err(database_error)?;
        self.transaction(|| {
            change.check_current(&self.word_sets()?).map_err(database_error)?;
            for statement in statements { self.execute(statement.sql, &statement.parameters)?; }
            if self.word_sets()? != change.replacement { return Err(database_error("Word Set transaction read-back mismatch")); }
            Ok(())
        })?;
        if self.word_sets()? != change.replacement { return Err(database_error("Word Set commit read-back mismatch")); }
        Ok(())
    }

    pub fn erase(&self)->Result<(),LearningStorageError> {
        self.erase_statements(schema::ERASE)
    }

    pub fn erase_progress(&self) -> Result<(), LearningStorageError> {
        self.erase_statements(schema::ERASE_PROGRESS)
    }

    fn erase_statements(&self, statements: &str) -> Result<(), LearningStorageError> {
        self.transaction(|| {
            for sql in statements.split(';').filter(|sql| !sql.trim().is_empty()) {
                self.execute(sql, &[])?;
            }
            Ok(())
        })
    }
}
