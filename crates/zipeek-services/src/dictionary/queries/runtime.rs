use crate::{ServiceError, database::DatabaseService};
use serde::{Deserialize, de::DeserializeOwned};
use std::rc::Rc;
use web_sys::Document;
use zipeek_db::{
    contracts::DictionaryRequestIdentity,
    dictionary::{DictionarySchema, DictionarySchemaError},
    wasm::{BaseBundle, DuckDb, PersonalLearningHistory},
    word_sets::{ReplaceWordSets, UserWordSet, member_checks},
};

use super::DbError;
use zipeek_db::practice::{ExerciseDefinitionRecord, decode_exercise_catalogue, exercise_catalogue_sql};

pub use zipeek_db::contracts::DatabaseInfo;

#[derive(Clone)]
pub struct Database {
    session: Rc<()>,
    exercise_catalogue: Rc<Vec<ExerciseDefinitionRecord>>,
    handle: DatabaseHandle,
    scope: Option<DictionaryRequestIdentity>,
    pub info: DatabaseInfo,
}

#[derive(Clone, PartialEq)]
enum DatabaseHandle {
    Browser(DuckDb),
    Native(DatabaseService),
}

impl Database {
    pub async fn open(document: &Document, native: &DatabaseService) -> Result<Self, DbError> {
        if native.runtime().uses_native_database() {
            let native = native.clone();
            let info = native.open().await?;
            let mut database = Self {
                session: Rc::new(()),
                exercise_catalogue: Rc::new(Vec::new()),
                handle: DatabaseHandle::Native(native),
                scope: None,
                info,
            };
            database.validate_word_projection().await?;
            database.load_exercise_catalogue().await?;
            return Ok(database);
        }
        let bundle = BaseBundle::browser_default(document)?;
        let handle = DuckDb::from_bundle(bundle, document).await?;
        let db_info = handle.info()?;
        let mut database = Self {
            session: Rc::new(()),
            exercise_catalogue: Rc::new(Vec::new()),
            handle: DatabaseHandle::Browser(handle),
            scope: None,
            info: DatabaseInfo {
                engine: db_info.engine,
                native_engine: db_info.native_engine,
                storage_compatibility: db_info.storage_compatibility,
                row_count: db_info.row_count,
                download: Some(db_info.download),
                native_fts: None,
            },
        };
        database.validate_contract().await?;
        database.validate_search().await?;
        database.load_exercise_catalogue().await?;
        log::info!(
            "Dictionary ready: {} rows, WASM engine {}",
            database.info.row_count,
            database.info.engine
        );
        Ok(database)
    }

    async fn load_exercise_catalogue(&mut self) -> Result<(), DbError> {
        let rows = self.query(&exercise_catalogue_sql(), vec![]).await?;
        let records = decode_exercise_catalogue(rows)
            .map_err(|error| DbError::Decode(error.to_string()))?;
        self.exercise_catalogue = Rc::new(records);
        Ok(())
    }

    pub fn exercise_definitions(&self) -> &[ExerciseDefinitionRecord] {
        self.exercise_catalogue.as_slice()
    }

    pub fn exercise_definition(&self, code: &str) -> Option<&ExerciseDefinitionRecord> {
        self.exercise_catalogue.iter().find(|record| record.exercise_code == code)
    }

    async fn validate_contract(&self) -> Result<(), DbError> {
        #[derive(Deserialize)]
        struct SchemaCheck {
            mismatches: u32,
        }

        for query in [
            DictionarySchema::structure_query(),
            DictionarySchema::version_query(),
            DictionarySchema::language_query(),
            DictionarySchema::learning_target_query(),
            DictionarySchema::graphic_structure_query(),
        ] {
            let rows: Vec<SchemaCheck> = self.query(&query, vec![]).await?;
            let [check] = rows.as_slice() else {
                return Err(DictionarySchemaError::MissingResult.into());
            };
            DictionarySchema::validate(check.mismatches)?;
        }
        self.validate_word_projection().await
    }

    async fn validate_word_projection(&self) -> Result<(), DbError> {
        self.words(
            "SELECT * FROM lexical_entries ORDER BY id ASC LIMIT 1",
            vec![],
        )
        .await?;
        Ok(())
    }

    async fn validate_search(&self) -> Result<(), DbError> {
        #[derive(Deserialize)]
        struct SearchProbe {
            score: Option<f64>,
        }
        let rows: Vec<SearchProbe> = self.query(
            "SELECT fts_main_word_search_documents.match_bm25(word_id, 'language') AS score FROM (SELECT word_id FROM word_search_documents LIMIT 1) AS probe",
            vec![],
        ).await.map_err(|error| DbError::SearchUnavailable(error.to_string()))?;
        let [row] = rows.as_slice() else {
            return Err(DbError::SearchUnavailable(
                "Dictionary search document probe returned no row".into(),
            ));
        };
        if row.score.is_some_and(|score| !score.is_finite()) {
            return Err(DbError::SearchUnavailable(
                "Dictionary search returned an invalid score".into(),
            ));
        }
        Ok(())
    }

    pub async fn validate_word_set_members(&self, sets: &[UserWordSet]) -> Result<(), DbError> {
        for check in member_checks(sets).map_err(DbError::InvalidRequest)? {
            let statement = check.statement();
            let rows = self.query(statement.sql, statement.parameters).await?;
            check.verify(rows)?;
        }
        Ok(())
    }

    pub async fn replace_word_sets(
        &self,
        personal: &DatabaseService,
        change: ReplaceWordSets,
    ) -> Result<(), DbError> {
        match &self.handle {
            DatabaseHandle::Browser(dictionary) => {
                let personal = personal.personal_database().map_err(ServiceError::from)?;
                PersonalLearningHistory::new(personal)
                    .replace_word_sets(dictionary, change)
                    .await?;
            }
            DatabaseHandle::Native(native) => native.replace_native_word_sets(change).await?,
        }
        Ok(())
    }

    /// A request-local clone; all queries in this repository workflow inherit the same identity.
    pub fn with_search_scope(&self, scope: DictionaryRequestIdentity) -> Self {
        let mut database = self.clone();
        database.scope = Some(scope);
        database
    }

    pub async fn cancel_dictionary_query(&self, scope: DictionaryRequestIdentity) -> Result<(), DbError> {
        if let DatabaseHandle::Native(native) = &self.handle {
            native.cancel_dictionary_query(scope).await?;
        }
        Ok(())
    }

    pub async fn query<T: DeserializeOwned>(
        &self,
        sql: &str,
        parameters: Vec<serde_json::Value>,
    ) -> Result<T, DbError> {
        match &self.handle {
            DatabaseHandle::Browser(handle) => {
                handle.query(sql, parameters).await.map_err(DbError::from)
            }
            DatabaseHandle::Native(native) => {
                native.query_with_scope(sql, parameters, self.scope.clone()).await.map_err(DbError::from)
            }
        }
    }
}

impl PartialEq for Database {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.session, &other.session)
    }
}
