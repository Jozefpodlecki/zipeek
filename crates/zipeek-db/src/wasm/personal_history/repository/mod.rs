use super::HistoryLock;
use crate::wasm::personal_storage::PersonalDatabase;

mod checkpoints;
mod commit;
mod connection;
mod inserts;
mod material_progress;
mod query;
mod recognition;
mod reset;
mod retention;
mod simulation;
mod snapshot;
mod word_sets;

#[derive(Clone)]
pub struct PersonalLearningHistory {
    database: PersonalDatabase,
    lock: HistoryLock,
}

impl PersonalLearningHistory {
    pub fn new(database: PersonalDatabase) -> Self {
        Self {
            lock: HistoryLock::new(database.clone()),
            database,
        }
    }
}
