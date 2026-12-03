use std::rc::Rc;

use futures::lock::Mutex;
use web_sys::Document;

use super::super::{Arrow, BaseBundle, DbError};
use super::super::duckdb_api::{AccessMode, DuckDbModule};
use super::super::error::js_error;
use super::super::session::DbSession;
use super::{PERSONAL_DATABASE_PATH, PersonalDatabaseError, PersonalDatabaseSession};

#[derive(Clone)]
pub struct PersonalDatabase {
    document: Document,
    initialized: Rc<Mutex<Option<InitializedDatabase>>>,
}

struct InitializedDatabase {
    module: DuckDbModule,
    bundle: BaseBundle,
    _arrow: Arrow,
}

impl PartialEq for PersonalDatabase {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.initialized, &other.initialized)
    }
}

impl PersonalDatabase {
    pub fn new(document: Document) -> Self {
        Self {
            document,
            initialized: Rc::new(Mutex::new(None)),
        }
    }

    pub fn document(&self) -> &Document {
        &self.document
    }

    pub async fn initialize(&self) -> Result<(), PersonalDatabaseError> {
        let mut initialized = self.initialized.lock().await;
        if initialized.is_none() {
            *initialized = Some(InitializedDatabase::load(&self.document).await
                .map_err(|error| PersonalDatabaseError::Initialization(Box::new(error)))?);
        }
        Ok(())
    }

    pub(crate) async fn connect(&self) -> Result<PersonalDatabaseSession, PersonalDatabaseError> {
        self.initialize().await?;
        let initialized = self.initialized.lock().await;
        let database = initialized.as_ref().ok_or_else(|| {
            PersonalDatabaseError::Initialization(Box::new(DbError::Decode(
                "Personal database initialization unavailable".into(),
            )))
        })?;
        DbSession::open(
            &database.module,
            &database.bundle.base.main_module,
            &database.bundle.base.main_worker,
            PERSONAL_DATABASE_PATH,
            AccessMode::ReadWrite,
            None,
        )
        .await
        .map(PersonalDatabaseSession::new)
        .map_err(|error| PersonalDatabaseError::Connection(Box::new(error)))
    }
}

impl InitializedDatabase {
    async fn load(document: &Document) -> Result<Self, DbError> {
        let bundle = BaseBundle::browser_default(document)?;
        let arrow = Arrow::load(&bundle.module_url("arrow.mjs")?).await?;
        let module = DuckDbModule::load(&bundle.module_url("duckdb-browser.mjs")?)
            .await
            .map_err(|error| js_error("Loading personal DuckDB module", error))?;
        Ok(Self { module, bundle, _arrow: arrow })
    }
}
